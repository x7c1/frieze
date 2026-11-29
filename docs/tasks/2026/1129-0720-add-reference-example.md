---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && test -d examples/basic && grep -q 'examples/basic' README.md && grep -qF 'the crates are not yet published on crates.io' README.md && git diff --quiet origin/main -- .github"
assignee: null
branch: task/1129-0720-add-reference-example
created_at: 2026-11-29T07:20:00Z
updated_at: 2026-11-29T07:55:22Z
---

# docs: add a minimal reference example of generated schemas composed into a partial

## Overview

frieze's core workflow is: derive schemas from Rust types with
`#[derive(Schema)]`, write the rest of the OAS document by hand as a
partial (`info`, `paths`, ...), and compose the two into one document.
The repository has no self-contained example of that workflow a new
user can open and copy:

- `README.md` § Getting started stops at
  `frieze_usecase::from_schemas` — it never shows a partial being
  composed, and its code block is not compiled by anything, so it can
  drift from the API unnoticed.
- `docs/cli/README.md` § "From zero to a generated document" walks the
  full flow, but only as prose and snippets.
- `crates/apps/frieze-cli/tests/fixtures/single-output/` holds the
  real thing (types, partial, `[package.metadata.frieze]`), but it is
  a test fixture, sits next to error-case fixtures, and changes for
  test reasons.

Add a minimal example package at `examples/basic/`:

- Types with `#[derive(Schema)]` — small, but enough to show a nested
  `$ref` and a doc comment becoming a `description` (one root type and
  one nested type is the right size).
- `openapi/partial.yaml` with `info` and a `paths` entry that
  references a generated schema via `$ref`.
- `[[package.metadata.frieze.outputs]]` in its `Cargo.toml`, and the
  generated document committed at the declared `output` path.
- `publish = false`. It depends on `frieze` by path into this
  checkout, like the CLI fixtures do.

Keep the example honest with tests that `cargo test --workspace` runs
(CI already runs that, so no workflow change is needed — and `.github/`
must stay untouched, which the check command enforces):

- The committed generated document is exactly what
  `cargo frieze generate --check` accepts for the example — add an
  end-to-end test to `crates/apps/frieze-cli/tests/generate.rs`
  following the existing harness (build lock, per-fixture build
  directory under `target/e2e/`). Decide whether the example joins the
  workspace (as a member, or via a path dev-dependency like the
  byte-equivalence fixtures) or stays its own workspace root, following
  the two-group note in the root `Cargo.toml`, and update that note and
  `exclude` if the example changes the picture.
- The code blocks that `README.md` § Getting started shows (Rust,
  YAML, TOML) are verbatim excerpts of the example's files; a test
  fails when a README block no longer appears in the corresponding
  example file.

Rewrite `README.md` § Getting started around the example: show the
types, the partial, the outputs declaration, and the
`cargo frieze generate` command, then link to `examples/basic/`. The
library route (`compose` in-process) gets a sentence and a link to
`docs/library/README.md` rather than its own long snippet. Point
`docs/cli/README.md` step 2's "exactly as in Getting started" wording
at whatever Getting started now shows, and give `examples/basic/` a
short `README.md` saying what it demonstrates and how to regenerate.

Guard: `README.md` § Status (which says the crates are not yet
published and to use a path dependency) stays as it is — it is
rewritten by the release itself, not here. The check command pins its
wording.

Out of scope: publishing, the `docs/field-shapes/` pages, and changing
the CLI fixtures' content.

## Acceptance criteria

### Automated (pipeline-verified)

- [x] `examples/basic/` exists with derived types, `openapi/partial.yaml`,
      an outputs declaration in `Cargo.toml`, and the committed generated
      document, and an e2e test in `crates/apps/frieze-cli/tests/generate.rs`
      runs `cargo frieze generate --check` against it and passes.
- [x] A test asserts every code block in `README.md` § Getting started
      appears verbatim in the matching file under `examples/basic/`.
- [x] `README.md` links to `examples/basic/` (`grep -q 'examples/basic' README.md`).
- [x] `README.md` § Status still says the crates are not yet published
      (pinned by `grep -qF` in the check command).
- [x] Nothing under `.github/` changes (`git diff --quiet origin/main -- .github`).
- [x] The full fmt / build / clippy / test matrix stays green.

### Before merge (verified outside the check command)

- [x] `README.md` § Getting started reads as a complete first walk-through
      for someone who has never seen frieze: derive, write the partial,
      declare the output, generate — needs a person: whether the
      explanation reads right is the maintainer's judgement.
