---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && bash scripts/tests/set-workspace-version.test.sh && for f in release-pr validate-release-pr release; do grep -q 'x7c1/colophon/.github/workflows/.*@a4d0af8d30a36d9978d393e28b540bdb3c641c6f # v0.3.0' .github/workflows/$f.yml || exit 1; done && [ \"$(grep -c \"startsWith(github.head_ref, 'release/')\" .github/workflows/ci.yml)\" -ge 2 ] && grep -q ready_for_review .github/workflows/ci.yml && grep -qF 'RELEASE_APP_CLIENT_ID' .github/workflows/release-pr.yml && grep -qi 'release PR' RELEASING.md && grep -qF 'cargo publish --workspace' RELEASING.md && grep -qF 'the crates are not yet published on crates.io' README.md"
assignee: null
branch: task/1201-1802-move-to-colophon-release-pr-flow
created_at: 2026-12-01T18:02:00Z
updated_at: 2026-12-01T19:05:00Z
---

# ci: cut releases through colophon's release PR flow

## Overview

frieze has no release automation yet: `RELEASING.md` describes a fully
manual flow (bump the version in a PR, tag the merge commit by hand, run
`cargo publish --workspace`). No tag exists yet, and the workspace is
already at `0.1.0`.

Move the versioning, tagging and GitHub Release to the reusable workflows
of [colophon](https://github.com/x7c1/colophon) (`docs/usage.md` in that
repository describes them), the same way `x7c1/delta` and `x7c1/coffret`
already do. Without a tag, colophon's `semver` scheme starts at `0.1.0`,
so the very first release (v0.1.0) can be cut through the same flow as
every later one. Publishing to crates.io stays manual for now: after the
Release exists, a person runs `cargo publish --workspace` from the tag.
Automating the crates.io publish is out of scope (it will be added to
colophon later, not to frieze's own workflows).

Add three workflows, each calling colophon pinned to the commit delta and
coffret use,
`x7c1/colophon/.github/workflows/<name>.yml@a4d0af8d30a36d9978d393e28b540bdb3c641c6f # v0.3.0`,
with `version-scheme: semver`:

- `.github/workflows/release-pr.yml` — on `push` to `main`,
  `pull_request` `edited`, and `workflow_dispatch`; calls
  `release-pr.yml` with `version-writer: command`, a `version-command`
  running the script below with `"$COLOPHON_VERSION"`,
  `app-client-id: ${{ vars.RELEASE_APP_CLIENT_ID }}` and the secret
  `app-private-key: ${{ secrets.RELEASE_APP_PRIVATE_KEY }}` (the GitHub
  App, its variable and its secret are already set up on the repository).
- `.github/workflows/validate-release-pr.yml` — on `pull_request`
  `[opened, edited, synchronize, reopened, ready_for_review]`; calls
  `validate-release-pr.yml`. Its job is named `validate`, so the check
  reads `validate / release-pr` like delta's.
- `.github/workflows/release.yml` — on `workflow_run` of `CI` completed
  on `main`; a `plan` job calling `release-plan.yml` and a `publish` job
  calling `release-publish.yml` with `tag`, `sha` and `pr-number` from
  `plan`. frieze attaches no release assets, so there is no build job and
  no `artifact-name`; check colophon's `release-publish.yml` at the pinned
  commit for whether `artifact-name` is optional, and follow what it
  requires.

Give every job explicit, minimal `permissions` (top-level
`permissions: {}`), as delta's workflows do. Use
`.github/workflows/{release-pr,validate-release-pr,release}.yml` of the
`x7c1/delta` repository as the reference for shape and comments,
leaving out delta's bundle, signing and attestation jobs.

Version writer: add `scripts/set-workspace-version.sh <version>`, run by
colophon in the repository root on a bare `ubuntu-latest` runner (rustup,
cargo and jq are on the image; nothing else is installed). Unlike delta,
frieze's workspace is at the repository root, and its version appears in
two places that must both move (see `RELEASING.md` § Cutting a release):
`[workspace.package] version`, and the `version = "..."` of every internal
crate entry under `[workspace.dependencies]` (the entries with a `path`
into `crates/`). The script rewrites exactly those, runs
`rustup toolchain install --profile minimal` (for the pinned
`rust-toolchain.toml`) and `cargo update --workspace` to bring
`Cargo.lock` in line, reads the version back through `cargo metadata`
and fails unless every published crate reports it, and fails on input
that is not `X.Y.Z`. It writes nothing but the root `Cargo.toml` and
`Cargo.lock`. Setting the version the workspace already has (the first
release, `0.1.0`) succeeds and leaves the files unchanged. Check the
fixture packages under `crates/apps/frieze-cli/tests/fixtures/` and decide
whether any version they carry must follow a release; if one must, the
script updates it too, and if none must, say why in the script's header.
Add `scripts/tests/set-workspace-version.test.sh` that runs the script
against throwaway copies of the workspace manifest (a temporary
directory), covering: a bump rewrites both places and the lock file, the
same version is a no-op, a malformed version is refused, and a manifest
without the `[workspace.package]` version line is refused. It must not
modify the checkout.

CI (`.github/workflows/ci.yml`):

- Add `ready_for_review` to the `pull_request` types.
- Give every job except `all-green` the condition that skips a draft PR
  whose branch starts with `release/`, as colophon's `docs/usage.md`
  (§ Calling the workflows) and delta's `ci.yml` do:
  `${{ !(github.event_name == 'pull_request' && github.event.pull_request.draft && startsWith(github.head_ref, 'release/')) }}`.
  `validate-title` already has an `if:`; combine the two.
- `validate-title` enforces Conventional Commit PR titles, which the
  release PR's title (`Release v0.1.0`) is not; the release PR's title is
  checked by `validate-release-pr` instead. Make `validate-title` skip PRs
  whose branch starts with `release/` and whose title starts with
  `Release v` (draft or not), so `all-green` (the required check, which
  accepts `skipped`) passes on the release PR. The branch alone is not
  enough: `validate-release-pr` passes any other title, so a PR from a
  `release/` branch with an ordinary title must still be checked here.
- `push` currently runs CI on every branch (`"**"`). Decide whether
  pushes to `release/**` branches (made by the App on every refresh)
  should run CI on push as well; `release.yml` only reacts to CI runs on
  `main`. Record the decision in a comment.
- The `name: CI` of the workflow must stay, since `release.yml` names it.

Rewrite `RELEASING.md` around the release PR flow: how the release PR is
opened and refreshed, writing the summary, choosing a minor/major by
editing the title, marking it ready, squash-merging, and that CI passing
on the merge commit tags `v<version>` and publishes the GitHub Release.
Then the manual step: from a clean checkout of the tag, run the
verification matrix if wanted and `cargo publish --workspace` (keep the
existing dry-run and per-crate fallback guidance, the version policy, the
publishable set, post-publish verification, and the version-skew
section). The manual "bump the version in two places" and "tag the merged
commit" steps go away, replaced by a pointer to the script. Also note the
repository settings this flow relies on: squash merge, and
`validate / release-pr` as a required check, which a person adds to the
`main` ruleset after this PR is merged (this PR does not change the
ruleset).

Guard: `README.md` § Status still says the crates are not yet published
on crates.io; that text is rewritten after the first publish, not here.
The check command pins it.

## Acceptance criteria

### Automated (pipeline-verified)

- [x] `.github/workflows/release-pr.yml`, `validate-release-pr.yml` and
      `release.yml` exist and each calls colophon pinned to
      `a4d0af8d30a36d9978d393e28b540bdb3c641c6f # v0.3.0`;
      `release-pr.yml` passes `vars.RELEASE_APP_CLIENT_ID`
- [x] `ci.yml` runs on `ready_for_review` and skips draft `release/`
      PRs in its jobs other than `all-green`
- [x] `scripts/set-workspace-version.sh` is exercised by
      `scripts/tests/set-workspace-version.test.sh` (bump, no-op,
      malformed version, missing version line), which passes
- [x] `RELEASING.md` describes the release PR flow and keeps the manual
      `cargo publish --workspace` step
- [x] `README.md` § Status keeps its not-yet-published wording
- [x] The full fmt / build / clippy / test matrix passes
