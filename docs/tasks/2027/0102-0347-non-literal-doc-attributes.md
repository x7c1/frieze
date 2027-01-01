---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && ! grep -rqF 'are likewise ignored' crates/libs/frieze-macros/src/ && grep -rqF 'concat!' docs/field-shapes/descriptions.md && git diff --quiet origin/main -- .github"
assignee: null
branch: task/0102-0347-non-literal-doc-attributes
created_at: 2027-01-01T18:48:01Z
updated_at: 2027-01-01T19:10:15Z
---

# feat: render `doc` attributes that are not string literals into descriptions

## Overview

`parse_doc_attrs` in `crates/libs/frieze-macros/src/doc.rs` reads only
`#[doc = "<string literal>"]`. Any other value, such as
`#[doc = concat!("Up to ", "2000", " characters.")]` or
`#[doc = include_str!("body.md")]`, is skipped without a word. That line of
the doc comment then disappears from the generated OpenAPI document, even
though rustdoc shows it. Render these lines as well.

Start by pinning, with tests, what the derive macro actually receives for each
of these forms: whether rustc hands it the macro call unexpanded or already
expanded to a literal. Then handle what it receives:

- A value the macro can read as a string literal keeps today's compile-time
  path.
- A value it cannot read (a macro call such as `concat!`, `include_str!`,
  `stringify!` or `env!`, or any other expression rustc accepts in a `doc`
  attribute) is not an error. The derive passes the expression through into
  the generated code, where it is evaluated as a `&str`, and the description
  is assembled at run time. The per-line normalization and the empty-result
  omission stay exactly as `docs/field-shapes/descriptions.md` states them
  (strip one leading space, trim trailing whitespace, join with `\n`, drop
  trailing blank lines, omit an empty result). The literal and the evaluated
  lines of one item are normalized together, in attribute order.
- This applies on every item whose doc comment becomes a description: the
  struct, a struct field, an enum, and an enum variant. For enum variants, the
  description composed from variant bullets (`compose_enum_description`)
  follows the same rules when any part is evaluated at run time. A shared
  helper reachable through `::frieze::__private` is a reasonable place for the
  run-time normalization. Respect the crate boundaries of
  `docs/architecture/README.md`.
- `#[doc(hidden)]` stays ignored.
- Output for doc comments written only with `///` (string literals) must not
  change: the existing snapshot tests pin this, and no snapshot may be
  re-accepted with changes.

If rustc itself rejects a `doc` attribute value (for example, a bare constant
path `#[doc = SOME_CONST]` may be refused by the compiler before any derive
sees it), that form is out of scope. Pin the compiler's behaviour with a
trybuild test only if it is stable, and document under
`docs/field-shapes/descriptions.md` which forms work and which the compiler
refuses. Do not add a new attribute to work around it.

Update `docs/field-shapes/descriptions.md` with a section on doc values that
are not string literals, including a `concat!` example and its rendered
description, and update the doc comment of `parse_doc_attrs`, which currently
says such payloads are ignored.

## Acceptance criteria

### Automated (pipeline-verified)

- [x] Tests pin what the derive receives for `#[doc = concat!(...)]` and
      `#[doc = include_str!(...)]` (the latter reading a small fixture file
      next to the test).
- [x] Snapshot tests render a struct, a struct field, an enum and an enum
      variant whose doc comments mix `///` lines with `#[doc = concat!(...)]`
      and `#[doc = include_str!(...)]`, and the description holds every line,
      in attribute order, normalized as the docs state.
- [x] A test covers an evaluated doc value that is empty or only whitespace,
      together with no other doc lines, and the `description` key is omitted.
- [x] `parse_doc_attrs` no longer documents non-literal payloads as ignored,
      and `docs/field-shapes/descriptions.md` documents the forms with a
      `concat!` example (the greps at the end of `check_command`).
- [x] Existing snapshot files are unchanged, and the full fmt / build /
      clippy / test matrix of `docs/oas-versions/README.md` passes.
