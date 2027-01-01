---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity, spec-alignment]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && ! grep -rq 'contains a unit variant' crates/libs/frieze-macros/src/ && ! grep -rq 'at least one named field' crates/libs/frieze-macros/src/ && ! grep -rqF 'mixed with a unit variant' docs/field-shapes/ && git diff --quiet origin/main -- .github"
assignee: null
branch: task/0102-0312-unit-variants-in-tagged-enums
created_at: 2027-01-01T18:03:32Z
updated_at: 2027-01-01T18:22:11Z
---

# feat: accept unit variants in internally-tagged enums and structs with no fields

## Overview

Two shapes that serde serializes without trouble are rejected by
`#[derive(Schema)]` today, and the reason is not written down anywhere
beyond the error message:

1. **A unit variant in an internally-tagged enum.** With
   `#[serde(tag = "kind")] enum Event { Login(LoginData), Ping }`,
   serde writes `Ping` as `{"kind": "Ping"}`. `expand_one_of` in
   `crates/libs/frieze-macros/src/expand_enum.rs` rejects the variant
   (the `VariantShape::Unit` arm, "contains a unit variant"), which keeps a
   response made only of a tag from being an arm of a `oneOf`.
2. **A named struct with no fields** (`struct Empty {}`), which serde
   writes as `{}`. `expand_struct` in
   `crates/libs/frieze-macros/src/expand_struct.rs` rejects it ("struct
   must have at least one named field"), and
   `frieze_model::ObjectSchema::new` refuses an empty property list
   (`Error::NoProperties`).

Accept both:

- A unit variant of an internally-tagged enum becomes a `oneOf` arm that is
  an object with only the tag property, with no `allOf` and no `$ref`:
  `{type: object, required: [<tag>], properties: {<tag>: {type: string,
  enum: [<wire name>]}}}` — the same synthetic object the newtype arms put
  as the second element of their `allOf`. Newtype and unit variants may be
  mixed in one enum, in declaration order. Variant wire names (`rename`,
  `rename_all`), the uniqueness check, per-variant doc comments composed
  into the enum's description, and generic enums work for unit variants as
  they do for newtype variants. The unit variant adds no `$ref` and no
  dependency to register. The model (`frieze_model::OneOfVariant`) and the
  plain OAS representation (`frieze_openapi::OneOfVariant`) need a way to
  say that an arm has no inner schema; the build-time check that an inner
  reference is a registered struct schema applies only to arms that have
  one. Both OAS 3.0 and 3.1 emit the same shape.
- A named struct with no fields becomes an object schema with no
  properties: `type: object`, with `properties` and `required` omitted
  under the empty-container rule (`docs/output-ordering/README.md`). A
  top-level doc comment still becomes its `description`. Such a struct can
  also be the inner of a newtype variant. `ObjectSchema::new` accepts an
  empty property list; `Error::NoProperties` may be removed once nothing
  returns it (the workspace is going to a 0.2 minor release, which Cargo
  treats as a breaking-allowed bump for 0.x crates).

What stays rejected, with its current message: a unit-only enum with an
explicit `#[serde(tag = "...")]` (it has a cleaner string-enum form), unit
structs (`struct Empty;`, which serde writes as `null`, not as an object),
tuple structs, struct variants, multi-field tuple variants, and
`#[serde(other)]` on a variant (handled separately later). Existing accepted
shapes must produce byte-identical output: the existing snapshot tests pin
this and must not be re-accepted with changes.

Update the docs that describe the accepted and rejected shapes: the table in
`docs/field-shapes/internally-tagged-enums.md` (the row for a unit variant
mixed into a tagged enum becomes accepted, with an example of the rendered
arm), the module docs of `expand_enum.rs` and `frieze-macros/src/lib.rs`,
`docs/field-shapes/nested-structs.md` or `README.md` of
`docs/field-shapes/` where struct shapes are listed, and the empty-container
section of `docs/output-ordering/README.md` if it now covers `properties`.
Remove the trybuild UI cases that pinned the two lifted rejections
(`crates/libs/frieze-macros/tests/ui/enum_internal_tagged_with_unit_variant.*`
and `empty_named_struct.*`), and keep `unit_struct.*`.

## Acceptance criteria

### Automated (pipeline-verified)

- [x] A snapshot test in `crates/libs/frieze/tests/` renders an
      internally-tagged enum mixing newtype and unit variants under both OAS
      3.0 and 3.1, and the unit arm is the tag-only object described above
      with no `allOf` or `$ref`.
- [x] Tests cover a unit variant with `rename`, with `rename_all`, with a
      doc comment (it appears in the enum description's bullet list), a
      duplicate wire name between a unit and a newtype variant (rejected),
      and a generic internally-tagged enum with a unit variant.
- [x] A test serializes the enum with `serde_json` and checks that the unit
      variant is written as `{"<tag>": "<wire name>"}` and a fieldless
      struct as `{}`, so the schema and the wire agree.
- [x] A snapshot test renders a named struct with no fields as `type:
      object` with no `properties` or `required` key, with and without a
      doc comment, and as the inner of a newtype variant.
- [x] The rejection messages for these two shapes are gone from
      `crates/libs/frieze-macros/src/`, and the docs no longer list a unit
      variant mixed into a tagged enum as rejected (the greps at the end of
      `check_command`).
- [x] Unit structs, a unit-only enum with an explicit tag, and
      `#[serde(other)]` are still rejected (their existing UI tests pass
      unchanged).
- [x] Existing snapshot files are unchanged, and the full fmt / build /
      clippy / test matrix of `docs/oas-versions/README.md` passes.
