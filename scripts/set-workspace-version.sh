#!/usr/bin/env bash
set -euo pipefail

# Set the version frieze releases at, in the cargo workspace at the root of
# this repository (or in the given directory), and bring that workspace's
# Cargo.lock in line with it.
#
# Usage:
#   set-workspace-version.sh <version> [<workspace directory>]
#
# The Release PR workflow (.github/workflows/release-pr.yml) runs this as
# colophon's `command` version writer, with the version the release PR's title
# names; scripts/tests/set-workspace-version.test.sh runs it against throwaway
# copies of the workspace. The version is X.Y.Z, which is what colophon's
# semver scheme produces. See RELEASING.md.
#
# The version lives in two places of the root Cargo.toml, and both must move
# together (RELEASING.md, "Version policy"):
#
#   - the `version = "..."` line of [workspace.package], which every crate
#     under crates/ inherits (`version.workspace = true`);
#   - the `version = "..."` of every internal crate entry under
#     [workspace.dependencies] (an entry whose `path` points into crates/).
#     These become the version requirements of the published manifests, so
#     they must name the version being published.
#
# Nothing else follows a release. The end-to-end fixture packages under
# crates/apps/frieze-cli/tests/fixtures/ and examples/basic are
# `publish = false` packages whose own `version` is a placeholder no code
# compares with frieze's; they depend on `frieze` through version-less path
# dependencies, which match any version. The one fixture that names a
# `frieze` version, version-skew, names `=99.99.99` precisely so that it never
# matches the running cargo-frieze, and vendored-frieze's stand-in `frieze`
# is rejected for where it lives, never for its version. The internal
# dev-dependencies of the published crates are version-less path dependencies
# too (RELEASING.md, "The publishable set").
#
# It runs where colophon's job runs it: a fresh ubuntu-latest runner with this
# repository checked out at its root and nothing installed beyond the runner
# image, with no step before it to install anything. So:
#
#   - The toolchain. rustup does not install the toolchain rust-toolchain.toml
#     names on first use, so `rustup toolchain install` (rustup 1.28 or later)
#     runs in the workspace directory first. With no toolchain named it
#     installs the one active there (the pinned one) and does nothing when it
#     is already installed. `--profile minimal` leaves out the documentation,
#     which nothing here reads and which is most of the download.
#   - Cargo.toml. The quoted values are rewritten in place with awk, rather
#     than through cargo-edit's `cargo set-version`, which the runner does not
#     carry and which would take minutes to build. The [workspace.package]
#     version is looked for within that table only, and the internal entries
#     within [workspace.dependencies] only; the script fails, writing nothing,
#     unless it finds exactly one of the former and at least one of the
#     latter. It then reads every published crate back through
#     `cargo metadata` and fails unless cargo sees the new version, and the
#     new version as the requirement on every internal crate, so a manifest
#     the rewrite did not understand stops here rather than in the release
#     PR's commit.
#   - Cargo.lock. `cargo update --workspace` rewrites the entries of the
#     workspace's own crates and leaves every other locked dependency where it
#     is. Cargo writing the lock file itself, rather than a text edit of it,
#     keeps the file exactly as cargo would have it, so a later `--locked`
#     build accepts it. It builds nothing.
#
# Setting the version the workspace already has rewrites nothing. Nothing is
# written outside the workspace's Cargo.toml and Cargo.lock, since colophon
# commits whatever the command leaves in the working tree. Needs rustup (or
# cargo), awk and jq, all on the runner image.

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT

if [ $# -lt 1 ] || [ $# -gt 2 ]; then
    echo "usage: set-workspace-version.sh <version> [<workspace directory>]" >&2
    exit 2
fi
version="$1"
workspace="${2:-$REPO_ROOT}"

if [[ ! "$version" =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]]; then
    echo "set-workspace-version: '${version}' is not a version of the form X.Y.Z" >&2
    exit 1
fi

manifest="${workspace}/Cargo.toml"
if [ ! -f "$manifest" ]; then
    echo "set-workspace-version: there is no Cargo.toml in ${workspace}" >&2
    exit 1
fi

if command -v rustup >/dev/null 2>&1; then
    (cd "$workspace" && rustup toolchain install --profile minimal)
fi

# The manifest with both kinds of version rewritten. awk exits 3 unless
# [workspace.package] holds exactly one version line, and 4 unless
# [workspace.dependencies] holds at least one internal entry with a version.
# A table header is a line starting with `[`; an array of tables (`[[...]]`)
# ends the table as well. An internal entry is a one-line inline table whose
# `path` starts with `crates/`.
rewritten="$(mktemp)"
trap 'rm -f "$rewritten"' EXIT
status=0
awk -v version="$version" '
    /^[[:space:]]*\[/ {
        header = $0
        sub(/[[:space:]]*#.*$/, "", header)
        gsub(/[[:space:]]/, "", header)
        table = header
    }
    table == "[workspace.package]" && /^[[:space:]]*version[[:space:]]*=/ {
        sub(/"[^"]*"/, "\"" version "\"")
        package_versions++
    }
    table == "[workspace.dependencies]" && /path[[:space:]]*=[[:space:]]*"crates\// \
        && /[{,][[:space:]]*version[[:space:]]*=[[:space:]]*"/ {
        sub(/version[[:space:]]*=[[:space:]]*"[^"]*"/, "version = \"" version "\"")
        internal_entries++
    }
    { print }
    END {
        if (package_versions != 1) exit 3
        if (internal_entries < 1) exit 4
    }
' "$manifest" >"$rewritten" || status=$?
case "$status" in
    0) ;;
    3)
        echo "set-workspace-version: ${manifest} does not have exactly one version line in [workspace.package]" >&2
        exit 1
        ;;
    4)
        echo "set-workspace-version: ${manifest} has no internal crate entry with a version in [workspace.dependencies]" >&2
        exit 1
        ;;
    *) exit 1 ;;
esac
if ! cmp -s "$rewritten" "$manifest"; then
    cat "$rewritten" >"$manifest"
fi

(cd "$workspace" && cargo update --workspace)

# Every published crate (a workspace member without `publish = false`: the
# crates under crates/) must now report the version, and every requirement one of
# them declares on another must be that version: a requirement of `*` is a
# version-less path dev-dependency, which `cargo publish` strips.
mismatches=$(cd "$workspace" &&
    cargo metadata --no-deps --format-version 1 |
    jq -r --arg version "$version" '
        [.packages[] | select(.publish == null)] as $published
        | ($published | map(.name)) as $names
        | if ($published | length) == 0 then "no published crate found"
          else
            ($published[] | select(.version != $version)
             | "\(.name) is at \(.version)"),
            ($published[] | .name as $crate | .dependencies[]
             | select(.name as $n | $names | index($n))
             | select(.req != "*" and .req != "^\($version)")
             | "\($crate) requires \(.name) \(.req)")
          end')
if [ -n "$mismatches" ]; then
    echo "set-workspace-version: after setting the workspace to ${version}, cargo reads:" >&2
    sed 's/^/  /' <<<"$mismatches" >&2
    exit 1
fi
echo "The workspace in ${workspace} is at version ${version}."
