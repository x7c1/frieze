---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && test -d crates/libs/frieze/src/primitive_schema_impls && [ $(ls crates/libs/frieze/src/primitive_schema_impls/*.rs | wc -l) -ge 3 ] && git diff --quiet origin/main -- .github"
assignee: null
branch: task/1129-1830-split-primitive-schema-impls
created_at: 2026-11-29T18:24:11Z
updated_at: 2026-11-29T18:35:48Z
---

# refactor(frieze): split primitive scalar `Schema` impls into a directory module

## Overview

`crates/libs/frieze/src/primitive_schema_impls.rs` holds the `Schema` /
`Register` implementations of every leaf scalar: the Rust primitives
(`i32`, `i64`, `u32`, `u64`, `f32`, `f64`, `bool`, `String`), the
`uuid1`-gated `uuid::Uuid`, and the `chrono04`-gated `chrono::NaiveDate`
and `chrono::DateTime<Utc | FixedOffset | Local>`, together with the
shared `impl_primitive_schema!` macro, a long module doc, and the unit
tests. Every new format adds a family of types here, so the file keeps
growing. Split it into a directory module now, one file per family of
types, before the next format lands.

Shape:

- Keep the module name `primitive_schema_impls` and its declaration in
  `crates/libs/frieze/src/lib.rs`. Follow the repository's existing
  directory-module style (`schemas_builder.rs` beside
  `schemas_builder/`), so the split creates
  `crates/libs/frieze/src/primitive_schema_impls/`.
- The parent module keeps what all families share: the macro, the
  shared invariant message, and the module doc's general part (why
  primitives implement `Schema` and `Register` but not
  `IsRegistrable`, the naming table).
- One child module per family: the Rust primitives, `uuid`
  (`#[cfg(feature = "uuid1")]` on the module), and `chrono`
  (`#[cfg(feature = "chrono04")]` on the module). The chrono-specific
  rationale (why only those three `Tz`, why no `NaiveDateTime`) moves
  with the chrono module, and the uuid row with the uuid module.
- Move each unit test next to the impls it tests.

Behaviour does not change: the same types implement `Schema` and
`Register` with the same names and the same feature gates, and the
public API is untouched. Existing tests must keep passing unchanged
apart from their location; do not delete or weaken any. Update the
comment in `crates/libs/frieze/src/wrapper_impls.rs` that names the
sibling `primitive_schema_impls` module if the split makes it
inaccurate.

`.github/` stays untouched (the check command enforces it).

## Acceptance criteria

### Automated (pipeline-verified)

- [x] `crates/libs/frieze/src/primitive_schema_impls/` exists with at
      least three `.rs` files (one per family), enforced by the
      `test -d` and file-count gates in the check command.
- [x] The full fmt / build / clippy / test matrix passes with and
      without the `uuid1` and `chrono04` features, so every impl is
      still compiled and tested under its gate.
- [x] `.github/` is unchanged.
