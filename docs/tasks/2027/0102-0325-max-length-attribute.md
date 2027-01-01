---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity, user-experience]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && grep -rq 'max_length' docs/field-shapes/ && grep -rq 'maxLength' docs/output-ordering/ && ! grep -rqF 'implementing struct) derives a' docs/oas-versions/ && git diff --quiet origin/main -- .github"
assignee: null
branch: task/0102-0325-max-length-attribute
created_at: 2027-01-01T18:25:19Z
updated_at: 2027-01-01T18:46:46Z
---

# feat: emit `maxLength` from a `#[frieze(max_length = ...)]` field attribute

## Overview

Today a string field's length limit reaches the generated OpenAPI document
only as prose in its description, so a client cannot read it mechanically.
Add a field attribute that puts the limit into the schema as `maxLength`:

```rust
#[derive(Schema)]
pub struct Comment {
    #[frieze(max_length = Comment::BODY_MAX_LEN)]
    body: String,
}
impl Comment {
    pub const BODY_MAX_LEN: usize = 2000;
}
```

renders `body` as `{type: string, maxLength: 2000}`.

How it works:

- `#[frieze(max_length = <expr>)]` is accepted on a named-struct field
  deriving `Schema` (register `frieze` as a helper attribute of the derive in
  `crates/libs/frieze-macros/src/lib.rs`). The macro does not read the
  expression: a derive macro cannot see a constant's value, and the schema is
  built at run time. It passes the expression through into the generated
  code, where it is evaluated as a `usize`, so a mistyped expression is a
  compile error pointing at the user's attribute. It may name a constant of
  the user's domain type, a literal, or any constant expression.
- Allowed on fields whose schema is a plain `type: string`: `String`, and
  `Option<String>` / `Maybe<String>` in every form the crate already accepts,
  plus the owned wrappers of `docs/field-shapes/owned-wrappers.md` that
  render as a plain string. `maxLength` sits on the string schema itself,
  next to `type`, under both OAS 3.0 (the `nullable: true` form) and OAS 3.1
  (the `type: [string, "null"]` form). A field description stays where it is
  today.
- Rejected with a curated compile error: the attribute on any other field
  type (integers, `bool`, `Vec<String>`, `uuid::Uuid`, chrono types, nested
  structs and enums), on an enum variant or a container, a repeated
  `max_length`, a `max_length` without a value, and any unknown key inside a
  field's `#[frieze(...)]`.
- The model (`frieze-model`), the plain OAS representation (`frieze-openapi`)
  and the boundary conversion (`frieze-usecase`) carry the value, respecting
  the crate-boundary invariants of `docs/architecture/README.md`. Add
  `maxLength` to the canonical key order in `docs/output-ordering/README.md`
  and to the handwritten `Serialize` impl, right after the keys that describe
  the type (`type`, `format`, `nullable`). A schema without the attribute
  renders byte-identically to today: existing snapshots must not change.

`#[frieze(namespace)]` on a `mod` stays as it is. `frieze` is also the name
of that attribute macro, so check whether a module that imports it by its
bare name (`use frieze::frieze;`) can still use the field attribute, or
whether rustc reports the helper attribute as ambiguous. Pin the answer with
a test. If a restriction applies, document it where the field attribute is
documented, and make the docs' namespace examples use a form that works next
to field attributes.

Document the attribute in `docs/field-shapes/` (a new page or a section of
`scalars.md`, linked from `docs/field-shapes/README.md`), in the macro
crate's module docs, and in `README.md` if it lists field attributes.

Also fix one stale sentence in `docs/oas-versions/README.md` (the
"Internally-tagged enums are version-agnostic" section, around lines
119-120). It still says every variant of an internally-tagged enum is a
newtype of a `Schema`-implementing struct, although unit variants are now
accepted as well (alongside at least one newtype variant).

## Acceptance criteria

### Automated (pipeline-verified)

- [x] A snapshot test renders a struct whose `String` field carries
      `#[frieze(max_length = <const of the struct's impl>)]` with `maxLength`
      equal to the constant's value, under OAS 3.0 and 3.1, and a test
      compares the rendered number with the constant.
- [x] Snapshot tests cover `Option<String>` (skipped and non-skipped forms)
      and `Maybe<String>` with `max_length` under both OAS versions, a
      literal expression, and a field that carries both a doc comment and
      `max_length`.
- [x] Trybuild UI tests pin the curated errors for `max_length` on a
      non-string field (at least an integer, `Vec<String>` and a nested
      struct), a repeated `max_length`, a missing value, an unknown key, and
      an expression that is not a `usize`.
- [x] A test pins whether the field attribute works in a module that imports
      the `frieze` attribute macro by its bare name.
- [x] The attribute is documented under `docs/field-shapes/`, `maxLength`
      appears in `docs/output-ordering/`, and the stale sentence in
      `docs/oas-versions/README.md` is gone (the greps at the end of
      `check_command`).
- [x] Existing snapshot files are unchanged, and the full fmt / build /
      clippy / test matrix of `docs/oas-versions/README.md` passes.
