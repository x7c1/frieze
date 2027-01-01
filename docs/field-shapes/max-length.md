# String length limits (`max_length`)

A string field's length limit can be written into the schema, as
`maxLength`, with the `#[frieze(max_length = ...)]` field attribute, so
a client reads it mechanically instead of from prose in the
description:

```rust
use frieze::Schema;

#[derive(Schema)]
pub struct Comment {
    #[frieze(max_length = Comment::BODY_MAX_LEN)]
    body: String,
}

impl Comment {
    pub const BODY_MAX_LEN: usize = 2000;
}
```

```yaml
Comment:
  type: object
  required: [body]
  properties:
    body:
      type: string
      maxLength: 2000
```

`frieze` is a helper attribute of `#[derive(Schema)]`, so it needs no
import of its own.

## The value

The macro does not read the value: a derive cannot see a constant's
value, and the schema is built at run time. The expression is passed
through into the generated `Schema::schema()` body and evaluated there
as a `usize`, so it may be

- a constant of your own type (`Comment::BODY_MAX_LEN`, or
  `Self::BODY_MAX_LEN`, since the expression is evaluated inside the
  `impl Schema for Comment`),
- a literal (`max_length = 140`), or
- any other constant expression (`max_length = 2 * TITLE_UNIT`).

An expression that is not a `usize` is a compile error (`mismatched
types: expected usize`) pointing at the expression in your attribute.
Naming a constant the rest of your code also checks against (a
validator, a database column width) keeps the documented limit and the
enforced one from drifting apart.

## Accepted field types

`maxLength` applies to `type: string`, so the attribute is accepted on
a field whose schema is a plain `type: string` (no `format`, no
`enum`):

| Field type                                                 | Rendered                                  |
|------------------------------------------------------------|-------------------------------------------|
| `String`                                                   | `{type: string, maxLength: N}`            |
| `Box<String>`, `Rc<String>`, `Arc<String>` (also nested)   | same as `String` — the [owned wrappers](owned-wrappers.md) are transparent |
| `Option<S>`, `Option<S>` + `skip_serializing_if`, `Maybe<S>` for any `S` above | the [composite shape](composite-shapes.md) of `S`, with `maxLength` on the string schema |

`maxLength` sits on the string schema itself, next to `type`, under both
OAS versions, including the nullable forms:

| Field                                  | OAS 3.0                                          | OAS 3.1                                 |
|----------------------------------------|--------------------------------------------------|-----------------------------------------|
| `String`                               | `{type: string, maxLength: N}`                   | `{type: string, maxLength: N}`          |
| `Option<String>` (serde default)       | `{type: string, maxLength: N, nullable: true}`   | `{type: [string, "null"], maxLength: N}`|
| `Option<String>` + `skip_serializing_if` | `{type: string, maxLength: N}`                 | `{type: string, maxLength: N}`          |
| `Maybe<String>`                        | `{type: string, maxLength: N, nullable: true}`   | `{type: [string, "null"], maxLength: N}`|

Presence (`required`) follows the usual composite-shape rules and is
not affected by the attribute. A field's `///` doc comment stays where
it is: `description` comes right after `type`, and `maxLength` after
`description` (see the [canonical key
order](../output-ordering/README.md#canonical-key-order-within-a-schema-object)).

## Rejected uses (compile error)

- The attribute on any other field type: the numeric scalars, `bool`,
  `Vec<T>` (and `Option<Vec<T>>` / `Maybe<Vec<T>>`), `uuid::Uuid`, the
  chrono types, nested structs, and enums. `Uuid` and the chrono types
  render as a string with a `format`, and a unit-variant enum as a
  string `enum`, whose values already fix their lengths. The numeric,
  `bool` and `Vec` types are rejected by the macro; the named types
  (including the owned wrappers of a non-string, such as `Box<i64>`)
  are rejected through a trait bound whose message names the field
  type. A type parameter (`T`) is rejected the same way, since it may
  be anything.
- The attribute on the struct itself, on an enum, on an enum variant,
  or on the field of a newtype variant.
- `max_length` given twice on one field, in one attribute or across
  two.
- `max_length` without a value (`#[frieze(max_length)]`).
- Any other key inside a field's `#[frieze(...)]`; `max_length` is the
  only one.

## Next to `#[frieze(namespace)]`

`frieze` is also the name of the [`#[frieze(namespace)]` attribute
macro](generics.md#primitive-scalar-names-are-reserved), which a module
may import by its bare name (`use frieze::frieze;`, or a glob
`use frieze::*;`). That import does not get in the way of the field
attribute: rustc resolves a `#[frieze(...)]` inside a deriving struct
to the derive's helper attribute, with no ambiguity error, so both
forms work side by side:

```rust
use frieze::{frieze, Schema};

#[frieze(namespace)]
pub mod v1 {
    use frieze::Schema;

    #[derive(Schema)]
    pub struct Comment {
        #[frieze(max_length = 2000)]
        pub body: String,
    }
}
```

The import is only used by the attribute macro; a module that imports
`frieze::frieze` without applying `#[frieze(namespace)]` gets an
`unused_imports` warning.
