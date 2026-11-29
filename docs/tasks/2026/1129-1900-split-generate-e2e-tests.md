---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && ! test -e crates/apps/frieze-cli/tests/generate.rs && test -f crates/apps/frieze-cli/tests/generate/main.rs && [ $(ls crates/apps/frieze-cli/tests/generate/*.rs | wc -l) -ge 4 ] && [ $(grep -rh '^ *#\\[test\\]' crates/apps/frieze-cli/tests/generate | wc -l) -eq 24 ] && [ $(cargo test -p frieze-cli --test generate -- --list 2>/dev/null | grep -c ': test$') -eq 24 ] && ! grep -q 'tests/generate.rs' CLAUDE.md && git diff --quiet origin/main -- .github"
assignee: null
branch: task/1129-1900-split-generate-e2e-tests
created_at: 2026-11-29T18:36:39Z
updated_at: 2026-11-29T18:45:42Z
---

# test(cli): split the `cargo frieze generate` end-to-end tests by fixture group

## Overview

`crates/apps/frieze-cli/tests/generate.rs` (860 lines, 24 tests) holds
the whole end-to-end suite for `cargo frieze generate`: the shared
harness (the build lock `E2E_LOCK`, `repo_root`, `fixture_dir`, the
`run_generate*` helpers, `read`, and the `library_path_*` helpers that
produce the in-process reference documents) and every test, from the
single-output and multi-output fixtures through check mode, the
buildless configuration errors, the unresolved-`$ref` fixture, and the
workspace resolution matrix. Every new CLI behaviour adds tests here.
Split it by responsibility before it grows further.

Shape:

- Keep a single integration-test target named `generate`, so
  `cargo test -p frieze-cli --test generate` keeps working and the
  tests still share one process and one `E2E_LOCK`: move the file to
  `crates/apps/frieze-cli/tests/generate/main.rs` (Cargo picks up
  `tests/<name>/main.rs` as the target `<name>`) and declare the
  child modules from it.
- One module for the shared harness, and one module per fixture group,
  for example: generation of documents and byte-equivalence with the
  library path (single-output, multi-output, mixed formats, features,
  the basic example, the `--output` filter); check mode; failures
  caught before or during composition (oas-version mismatch, unknown
  metadata key, unsupported extension, unresolved `$ref`); workspace
  resolution. Choose the exact grouping from the tests; the four above
  are a suggestion.
- The module doc's general part (what the suite pins, the lock, the
  per-fixture build directories) stays in `main.rs`; the paragraphs
  that describe one group move with that group.

Do not change what any test does: the same 24 tests, with the same
assertions and fixtures, keep running (the check command counts both
the `#[test]` attributes under the new directory and the tests
`--list` reports for the target). Test names may gain a module path;
that is expected.

Update every reference to the old path: `CLAUDE.md` § End-to-end tests
names `crates/apps/frieze-cli/tests/generate.rs` (the check command
requires it to be gone from `CLAUDE.md`), and check comments in the
root `Cargo.toml`, the fixtures, and `docs/` (outside `docs/tasks/`)
for the same path.

`.github/` stays untouched (the check command enforces it).

## Acceptance criteria

### Automated (pipeline-verified)

- [x] `crates/apps/frieze-cli/tests/generate.rs` is gone, and
      `crates/apps/frieze-cli/tests/generate/` holds `main.rs` plus at
      least three modules (the `test`/`ls` gates in the check command).
- [x] The same 24 end-to-end tests exist and run under the single
      `generate` test target (the two count gates in the check
      command), and the full test matrix passes.
- [x] `CLAUDE.md` no longer names `tests/generate.rs` (grep gate).
- [x] `.github/` is unchanged.
