# OAS versions

`frieze` supports OpenAPI Specification 3.0.x and 3.1.x. The version
is **per-document runtime data**: every `frieze_openapi::Document`
carries the version it targets, and serialization dispatches on it.
There are no version-selection Cargo features — a single build can
produce 3.0 and 3.1 documents side by side.

## The runtime `Version` handle

`frieze-openapi` exposes a `Version` enum that carries the major.minor
discriminant as data:

```rust
use frieze_openapi::Version;

let v = Version::V3_0;
assert_eq!(v.openapi_string(), "3.0.3");
```

Every `Document` parsed from YAML or JSON has an
`oas_version: Version` field, lifted from its `openapi:` string at
deserialize time. The wire-format string itself (patch included, e.g.
`"3.0.5"`) is preserved verbatim in `Document.openapi`; `oas_version`
never appears in serialized output, so the wire format carries only
the standard `openapi:` field.

The parser (`Version::parse_from_openapi`) is patch-tolerant: any
`3.0.x` string with a decimal patch number lifts to `Version::V3_0`, and
the corresponding `3.1.x` form lifts to
`Version::V3_1` — OAS patch releases are editorial-only and never
change schema shape — and the bare `3.0` / `3.1` forms are also
accepted. Deserializing a document whose `openapi:` field is missing,
empty, or outside the supported range fails with an error carrying the
`VersionParseError` message. There is no default version: the value
always comes from explicit input, either the parsed `openapi:` field
or an explicit argument.

## Serialization dispatches on the document's version

`Document`'s `Serialize` impl routes the whole document tree through a
version-aware emitter keyed by `oas_version`. Calling
`frieze_openapi::to_yaml(&doc)` (or `serde_yaml` / `serde_json`
directly) therefore emits the OAS shape the document declares — the
per-version encoding differences below are applied at this point, not
when the schemas are built.

The schema types themselves (`Components`, `SchemaObject`, ...) store
version-neutral data: `nullable` is a plain flag and `description`
sits directly on a `$ref` schema. Serializing a `Components` value
*directly* (outside a `Document`) uses that canonical, version-neutral
form — a machine-readable dump that round-trips through `Deserialize`
and can later be composed into documents of any supported version.

## Composition entry points

Both entry points in `frieze-usecase` carry the version as data:

```rust
pub fn from_schemas(info: Info, schemas: Schemas, version: Version) -> Document;
pub fn compose(partial: Document, schemas: Schemas) -> Result<Document, Error>;
```

`from_schemas` takes the target version explicitly and stamps the
canonical `openapi` string for it (`3.0.3` / `3.1.0`). `compose` uses
`partial.oas_version` (lifted at parse time) and preserves the
partial's raw `openapi` string in the output. The version-neutral
`Schemas -> Components` conversion is also available on its own as
`frieze_usecase::components_from_schemas(&schemas)`.

## Per-version encoding differences

The differences between OAS 3.0 and OAS 3.1 that affect the emitted
schema:

### Nullable scalars and arrays

| Rust shape          | OAS 3.0                                                | OAS 3.1                                           |
|---------------------|--------------------------------------------------------|---------------------------------------------------|
| `Option<T>`         | `{type: <base>, nullable: true}`                       | `{type: [<base>, "null"]}`                        |
| `Option<Vec<T>>`    | `{type: array, items: ..., nullable: true}`            | `{type: [array, "null"], items: ...}`             |
| `Vec<Option<T>>`    | items carry `nullable: true`                           | items carry `type: [<base>, "null"]`              |

A string bound from [`#[frieze(max_length = ...)]`](../field-shapes/max-length.md)
sits on the same string schema under both versions:
`{type: string, maxLength: N, nullable: true}` under 3.0,
`{type: [string, "null"], maxLength: N}` under 3.1.

### Nullable nested references

| Rust shape                      | OAS 3.0                                       | OAS 3.1                                            |
|---------------------------------|-----------------------------------------------|----------------------------------------------------|
| `Option<U>` (serde default)     | `{allOf: [{$ref: ...}], nullable: true}`      | `{oneOf: [{$ref: ...}, {type: "null"}]}`           |
| `Maybe<U>`                      | `{allOf: [{$ref: ...}], nullable: true}`      | `{oneOf: [{$ref: ...}, {type: "null"}]}`           |

### `description` on a `$ref` property

A `///` doc comment on a field whose type is another `Schema`-deriving
struct or enum needs a per-version encoding because `$ref` schemas
cannot freely carry sibling keys on OAS 3.0:

| Rust shape                  | OAS 3.0                                                          | OAS 3.1                                              |
|-----------------------------|------------------------------------------------------------------|------------------------------------------------------|
| `U` (with `///`)            | `{description, allOf: [{$ref: ...}]}`                            | `{$ref: ..., description}`                           |
| `Option<U>` (with `///`)    | `{description, allOf: [{$ref: ...}], nullable: true}`            | `{description, oneOf: [{$ref: ...}, {type: "null"}]}`|

OAS 3.0 wraps the reference in `allOf` so the description sits on the
outer schema. OAS 3.1 places the description either next to the `$ref`
(plain reference) or on the existing `oneOf` wrap (nullable
reference). Either way, `description` rides on the outermost schema,
never inside the `allOf` / `oneOf` array.

### String enums are version-agnostic

A unit-variant enum derives `type: string, enum: [...]`. The shape
is identical under both OAS 3.0 and 3.1 — neither involves
nullability nor `$ref` siblings, so no per-version wrap is needed.
A nullable enum reference (`Option<EnumType>` field) reuses the same
nullable-reference wrap as a nullable nested-struct reference; see
the table above.

### Internally-tagged enums are version-agnostic

An internally-tagged enum (`#[serde(tag = "...")]` whose variants are
newtypes of `Schema`-implementing structs or unit variants, with at
least one newtype variant) derives a `oneOf` schema
with a top-level `discriminator: {propertyName: <tag>}` block. The
shape is identical under both OAS 3.0 and 3.1. A nullable
`oneOf` reference (`Option<EnumType>` field) reuses the same
nullable-reference wrap as a nullable nested-struct reference; see
the table above.

The `discriminator.mapping` block is deliberately omitted (see
[Internally-tagged enums](../field-shapes/internally-tagged-enums.md) for
the rationale).

### Why the difference

- OAS 3.0 uses a dedicated `nullable: true` keyword. Combined with the
  `$ref`-sibling-ignore rule (sibling keys next to `$ref` are
  silently ignored), nullable references must be wrapped in `allOf`
  to escape that sibling rule.
- OAS 3.1 removes `nullable` entirely in favour of `type` arrays that
  may include `"null"`, and relaxes the `$ref`-sibling rule. Nullable
  references are expressed with `oneOf` against `{type: "null"}`.

## Build / Test

Both OAS versions are exercised by the same test run — the
version-paired snapshot tests build documents with explicit
`Version::V3_0` / `Version::V3_1` arguments. The matrix varies only
the three features the `frieze` crate declares — `inventory` (on by
default, opt-out for no_std / WASM targets), `uuid1` (off by default,
the `uuid::Uuid` scalar), and `chrono04` (off by default, the
`chrono::DateTime<Tz>` / `chrono::NaiveDate` scalars):

```
cargo fmt --all -- --check
cargo build  --workspace
cargo build  --workspace --no-default-features
cargo build  -p frieze --features uuid1
cargo build  -p frieze --features chrono04
cargo clippy --workspace --all-targets -- -D warnings
cargo clippy --workspace --all-targets --no-default-features -- -D warnings
cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings
cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings
cargo test   --workspace
cargo test   --workspace --no-default-features
cargo test   -p frieze --features uuid1
cargo test   -p frieze --features chrono04
```

Every configuration must remain green; CI runs the matrix on every PR.
