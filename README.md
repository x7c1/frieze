# frieze

Generate OpenAPI documents from Rust types via `#[derive(Schema)]`.

- **Derive-based schemas** — `#[derive(Schema)]` turns plain Rust
  structs and enums into OpenAPI Schema Objects, with unsupported
  shapes rejected at compile time rather than half-supported.
- **Presence and nullability, kept orthogonal** — `Option<T>`,
  `#[serde(skip_serializing_if)]`, and `Maybe<T>` cover all four
  optional × nullable field shapes.
- **serde-faithful output** — `///` doc comments become
  `description`s, `rename` / `rename_all` are honoured, and every
  serde attribute frieze cannot encode into the schema is a compile
  error, so the schema always matches what goes on the wire.
- **Composes with hand-written documents** — generated schemas merge
  into a partial OAS document (`info`, `paths`, vendor extensions)
  without disturbing the rest.
- **A cargo subcommand** — `cargo frieze generate` writes the declared
  documents from `Cargo.toml` metadata alone, with a `--check` mode
  that keeps the committed documents fresh in CI.
- **OAS 3.0 and 3.1 side by side** — the version is per-document
  runtime data, not a Cargo feature; one program can emit both.
- **No schema list to maintain** — every non-generic `#[derive(Schema)]`
  type is collected automatically, and reachable generic instantiations
  follow transitively (with explicit registration and a no_std / WASM
  opt-out when you need them).
- **`uuid` / `chrono` support** — opt-in features map `Uuid`,
  `DateTime<Tz>`, and `NaiveDate` to `format: uuid` / `date-time` /
  `date`.

## Status

frieze is in early development: the public API may still shift, and
the crates are not yet published on crates.io. Until then, depend on
`frieze` via a path dependency into a checkout of this repository, and
install the CLI with `cargo install --path crates/apps/frieze-cli`.

## Getting started

frieze splits an OpenAPI document into two halves: the schemas, derived
from your Rust types, and everything else (`info`, `paths`, ...),
written by hand as a *partial* document. `cargo frieze generate`
composes the two into one document. Every file shown below is an
excerpt of the complete, buildable [`examples/basic/`](examples/basic/)
package.

**1. Derive the schemas.** Add `frieze` to `[dependencies]` (a path
dependency for now — see [Status](#status)) and put `#[derive(Schema)]`
on the types to expose:

```rust
// src/lib.rs
use frieze::Schema;

/// A book in the catalog.
#[derive(Schema)]
pub struct Book {
    /// The catalog number.
    pub id: i64,
    pub title: String,
    pub author: Author,
}

/// The person credited with writing a book.
#[derive(Schema)]
pub struct Author {
    pub name: String,
}
```

**2. Write the partial** — the hand-written half, with no
`components.schemas` (the Rust types own that slot). It refers to the
generated schemas by name, through `$ref` (a name that matches no
generated schema is an unresolved reference, and fails the run):

```yaml
# openapi/partial.yaml
openapi: 3.0.3
info:
  title: Bookshelf API
  version: 0.1.0
paths:
  /books/{id}:
    get:
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: integer
            format: int64
      responses:
        "200":
          description: The book with the given catalog number.
          content:
            application/json:
              schema:
                $ref: "#/components/schemas/Book"
```

**3. Declare the output** in the package's `Cargo.toml`, naming the
partial to read and the document to write:

```toml
# Cargo.toml
[[package.metadata.frieze.outputs]]
name    = "default"
partial = "openapi/partial.yaml"
output  = "generated/openapi.yaml"
```

**4. Generate.** Install the CLI (see [Status](#status)) and run it
from the package directory:

```console
$ cargo frieze generate
generated → generated/openapi.yaml
```

The written document is the partial with the derived schemas filled in
under `components.schemas`. No list of types is needed: every
`#[derive(Schema)]` type is collected, the `///` doc comments become
`description`s, and the `author` field refers to the `Author` schema
through a `$ref`:

```yaml
# generated/openapi.yaml
components:
  schemas:
    Author:
      type: object
      description: The person credited with writing a book.
      required:
      - name
      properties:
        name:
          type: string
    Book:
      type: object
      description: A book in the catalog.
      required:
      - id
      - title
      - author
      properties:
        id:
          type: integer
          description: The catalog number.
          format: int64
        title:
          type: string
        author:
          $ref: '#/components/schemas/Author'
```

Commit the generated document and run `cargo frieze generate --check`
in CI to fail the build whenever it is out of date. The CLI's
configuration, workspace support, and `--check` are described in
[`docs/cli/`](docs/cli/README.md). To compose in-process instead —
from your own code, with no CLI — call `frieze_usecase::compose` on
the parsed partial and the collected schemas; see
[`docs/library/`](docs/library/README.md).

## Documentation

| Directory                                               | Topic                                                            |
|---------------------------------------------------------|------------------------------------------------------------------|
| [`docs/library/`](docs/library/README.md)               | Library walk-through: crate roles, `compose`, schema collection  |
| [`docs/cli/`](docs/cli/README.md)                       | The `cargo frieze generate` subcommand, workspaces, CI `--check` |
| [`docs/field-shapes/`](docs/field-shapes/README.md)     | Field types, presence/nullability, `uuid` / `chrono` support     |
| [`docs/oas-versions/`](docs/oas-versions/README.md)     | OAS version handling and version differences                     |
| [`docs/output-ordering/`](docs/output-ordering/README.md) | Output ordering guarantees                                     |
| [`docs/architecture/`](docs/architecture/README.md)     | Workspace layout, dependency direction, crate-boundary invariants |
| [`RELEASING.md`](RELEASING.md)                          | Release procedure and version policy                             |

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
