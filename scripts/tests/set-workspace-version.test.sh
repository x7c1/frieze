#!/usr/bin/env bash
#
# Tests for scripts/set-workspace-version.sh — the version writer of the
# release PR's commit.
#
# Usage: bash scripts/tests/set-workspace-version.test.sh
#
# Each case runs the script against a throwaway copy of this repository's
# workspace under `mktemp -d`: the files git tracks, so the root Cargo.toml,
# Cargo.lock and rust-toolchain.toml, every member's manifest and sources, and
# the fixture packages cargo pulls into the workspace. The checkout itself is
# never written to, and the last check says so. The cases read the version
# the workspace is at from the copy, so they hold at whatever version the
# repository is.
#
# cargo runs offline, so the dependencies in Cargo.lock must already be in
# cargo's cache: run it after a build or `cargo fetch`, as CI does. The copy
# carries rust-toolchain.toml, so cargo uses the pinned toolchain. Needs bash,
# git, cargo and jq.
#
# The script exits non-zero on the first failed assertion.

set -uo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
SET="$REPO_ROOT/scripts/set-workspace-version.sh"

[ -x "$SET" ] || {
  printf 'FAIL - set-workspace-version script is not executable: %s\n' "$SET" >&2
  exit 1
}
for tool in git cargo jq; do
  command -v "$tool" >/dev/null 2>&1 || {
    printf 'FAIL - %s not found on PATH; the script under test needs it\n' "$tool" >&2
    exit 1
  }
done

# Nothing here needs the network; say so, so that cargo never reaches for it.
export CARGO_NET_OFFLINE=true

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/frieze-set-workspace-version-test.XXXXXX")"
trap 'rm -rf "$WORK_DIR"' EXIT

pass() { printf 'ok   - %s\n' "$1"; }

fail() {
  printf 'FAIL - %s\n' "$1" >&2
  [ $# -gt 1 ] && printf '%s\n' "$2" >&2
  exit 1
}

# The checkout's own manifest and lock file, to show at the end that no case
# wrote to them.
checkout_before="$(cat "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" | cksum)"

# One pristine copy of the tracked files; every case works on a copy of it.
PRISTINE="$WORK_DIR/pristine"
mkdir -p "$PRISTINE"
(cd "$REPO_ROOT" && git ls-files -z | tar --null -T - -cf -) | tar -xf - -C "$PRISTINE" ||
  fail "copying the tracked files of $REPO_ROOT"

# The published crates (members without `publish = false`) of the workspace
# in $1, one per line, and the version cargo reads for crate $2.
published_crates() {
  (cd "$1" && cargo metadata --no-deps --format-version 1 |
    jq -r '.packages[] | select(.publish == null) | .name')
}
metadata_version() {
  (cd "$1" && cargo metadata --no-deps --format-version 1 |
    jq -r --arg crate "$2" '.packages[] | select(.name == $crate) | .version')
}

# The version Cargo.lock in $1 records for crate $2.
locked_version() {
  awk -v crate="$2" '
    $0 == "name = \"" crate "\"" { found = 1; next }
    found && /^version = / { gsub(/^version = "|"$/, ""); print; exit }
  ' "$1/Cargo.lock"
}

# The internal entries of [workspace.dependencies] in manifest $1.
internal_entries() {
  awk '
    /^[[:space:]]*\[/ { in_table = ($0 ~ /^\[workspace\.dependencies\]/) }
    in_table && /path[[:space:]]*=[[:space:]]*"crates\// { print }
  ' "$1"
}

# The lines of file $2 that file $1 does not have.
added_lines() {
  diff "$1" "$2" | sed -n 's/^> //p'
}

# Fails unless the copy in $1 differs from the pristine one in nothing but
# the root Cargo.toml and Cargo.lock (and, with $2 set to `none`, in nothing).
expect_only_manifest_changed() {
  local dir="$1" allowed="${2:-}" differences
  differences="$(diff -rq "$PRISTINE" "$dir" 2>&1 |
    grep -vxF "Files $PRISTINE/Cargo.toml and $dir/Cargo.toml differ" |
    grep -vxF "Files $PRISTINE/Cargo.lock and $dir/Cargo.lock differ")"
  if [ "$allowed" = none ]; then
    differences="$(diff -rq "$PRISTINE" "$dir" 2>&1)"
  fi
  [ -z "$differences" ] || fail "files other than those allowed were changed" "$differences"
}

new_case() {
  local dir="$WORK_DIR/$1"
  cp -a "$PRISTINE" "$dir"
  printf '%s\n' "$dir"
}

current="$(metadata_version "$PRISTINE" frieze)"
[ -n "$current" ] || fail "cargo metadata reads no version for frieze in the copy"
mapfile -t published < <(published_crates "$PRISTINE")
[ "${#published[@]}" -gt 0 ] || fail "the copy has no published crate"
internal_count="$(internal_entries "$PRISTINE/Cargo.toml" | wc -l)"
[ "$internal_count" -gt 0 ] || fail "the copy's Cargo.toml has no internal entry"

# A bump: [workspace.package] and every internal entry move to the new
# version, and nothing else in Cargo.toml changes; Cargo.lock moves exactly
# the published crates' entries; cargo accepts the lock file as it is.
bump=98.7.6
[ "$bump" != "$current" ] || bump=98.7.7
dir="$(new_case bump)"
log="$WORK_DIR/bump.log"
"$SET" "$bump" "$dir" >"$log" 2>&1 || fail "bump: the script failed" "$(cat "$log")"
added="$(added_lines "$PRISTINE/Cargo.toml" "$dir/Cargo.toml")"
[ "$(grep -c . <<<"$added")" -eq "$((internal_count + 1))" ] ||
  fail "bump: Cargo.toml should change in $((internal_count + 1)) lines" "$added"
grep -qx "version = \"$bump\"" <<<"$added" ||
  fail "bump: [workspace.package] does not hold version = \"$bump\"" "$added"
while IFS= read -r entry; do
  grep -qF "version = \"$bump\"" <<<"$entry" ||
    fail "bump: an internal entry does not name $bump" "$entry"
done < <(internal_entries "$dir/Cargo.toml")
for crate in "${published[@]}"; do
  actual="$(metadata_version "$dir" "$crate")"
  [ "$actual" = "$bump" ] || fail "bump: cargo metadata reads $crate at '$actual'"
  actual="$(locked_version "$dir" "$crate")"
  [ "$actual" = "$bump" ] || fail "bump: Cargo.lock holds $crate at '$actual'"
done
added="$(added_lines "$PRISTINE/Cargo.lock" "$dir/Cargo.lock")"
[ "$(grep -c . <<<"$added")" -eq "${#published[@]}" ] && ! grep -vqx "version = \"$bump\"" <<<"$added" ||
  fail "bump: Cargo.lock should change in the ${#published[@]} published crates' versions only" "$added"
# Resolved for the host alone: a build fetches only the host's packages, so
# the cache CI leaves holds none of the Windows-only ones, and an unfiltered
# `cargo metadata` would try to download them, offline.
host="$(cd "$dir" && rustc -vV | sed -n 's/^host: //p')"
(cd "$dir" && cargo metadata --locked --filter-platform "$host" --format-version 1 >/dev/null 2>"$log") ||
  fail "bump: cargo metadata --locked refused the result" "$(cat "$log")"
expect_only_manifest_changed "$dir"
pass "bump: sets [workspace.package], the internal entries and Cargo.lock to $bump"

# The version the workspace is already at (the first release): no change.
dir="$(new_case same)"
log="$WORK_DIR/same.log"
"$SET" "$current" "$dir" >"$log" 2>&1 || fail "same: the script failed" "$(cat "$log")"
expect_only_manifest_changed "$dir" none
pass "same: setting $current, the version it is at, leaves every file as it was"

# Runs the script with argument $3 against case $1 (with $2 a command that
# alters the copy's Cargo.toml first, or empty), expecting it to fail, to say
# $4, and to leave the copy as it was before the run.
expect_refusal() {
  local name="$1" alter="$2" version="$3" said="$4" dir log="$WORK_DIR/$1.log"
  dir="$(new_case "$name")"
  [ -z "$alter" ] || "$alter" "$dir/Cargo.toml"
  cp "$dir/Cargo.toml" "$WORK_DIR/$name.toml"
  if "$SET" "$version" "$dir" >"$log" 2>&1; then
    fail "$name: the script succeeded" "$(cat "$log")"
  fi
  grep -qF -- "$said" "$log" || fail "$name: the script failed without saying: $said" "$(cat "$log")"
  cmp -s "$dir/Cargo.toml" "$WORK_DIR/$name.toml" ||
    fail "$name: Cargo.toml was changed"
  cmp -s "$dir/Cargo.lock" "$PRISTINE/Cargo.lock" ||
    fail "$name: Cargo.lock was changed"
  pass "$name: refused, leaving the workspace as it was"
}

# Drops the version line of [workspace.package] from manifest $1.
drop_package_version() {
  awk '
    /^[[:space:]]*\[/ { in_table = ($0 ~ /^\[workspace\.package\]/) }
    in_table && /^[[:space:]]*version[[:space:]]*=/ { next }
    { print }
  ' "$1" >"$1.new" && mv "$1.new" "$1"
}

expect_refusal tag-not-version '' v0.2.0 'is not a version of the form X.Y.Z'
expect_refusal two-parts '' 0.2 'is not a version of the form X.Y.Z'
expect_refusal pre-release '' 0.2.0-rc.1 'is not a version of the form X.Y.Z'
expect_refusal leading-zero '' 0.02.0 'is not a version of the form X.Y.Z'
expect_refusal empty '' '' 'is not a version of the form X.Y.Z'
expect_refusal no-version-line drop_package_version 0.2.0 'does not have exactly one version line'

checkout_after="$(cat "$REPO_ROOT/Cargo.toml" "$REPO_ROOT/Cargo.lock" | cksum)"
[ "$checkout_before" = "$checkout_after" ] ||
  fail "the checkout's Cargo.toml or Cargo.lock was changed"
pass "the checkout's Cargo.toml and Cargo.lock were left as they were"

printf 'all set-workspace-version tests passed\n'
