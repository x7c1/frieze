# examples/basic

The smallest complete use of frieze's core workflow, and the package
the [Getting started](../../README.md#getting-started) walk-through is
excerpted from:

- [`src/lib.rs`](src/lib.rs) — two types with `#[derive(Schema)]`:
  `Book` refers to `Author`, which becomes a `$ref` between their
  schemas, and the `///` doc comments become `description`s.
- [`openapi/partial.yaml`](openapi/partial.yaml) — the hand-written
  half of the document: `info` and a `paths` entry whose response
  refers to the generated `Book` schema via `$ref`.
- [`Cargo.toml`](Cargo.toml) — the `[[package.metadata.frieze.outputs]]`
  declaration that pairs the partial with the output path.
- [`generated/openapi.yaml`](generated/openapi.yaml) — the composed
  document, committed as `cargo frieze generate` writes it.

The package depends on `frieze` by path into this repository, so it
always builds against the checkout it sits in.

## Regenerating

Install the CLI from this checkout and run it from this directory:

```console
$ cargo install --path ../../crates/apps/frieze-cli
$ cargo frieze generate
```

The repository's test suite runs `cargo frieze generate --check`
against this package, so a change to the types or the partial must
come with the regenerated document. It also checks that the code
blocks in the root README's Getting started section still appear
verbatim in these files.
