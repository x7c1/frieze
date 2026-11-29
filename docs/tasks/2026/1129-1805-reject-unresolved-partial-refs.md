---
status: completed
pipeline_phase: null
plan: null
base_ref: null
perspectives: [rust-module-structure, completeness, clarity]
max_refine_rounds: 3
retries_remaining: 1
check_command: "cargo fmt --all -- --check && cargo build --workspace && cargo build --workspace --no-default-features && cargo build -p frieze --features uuid1 && cargo build -p frieze --features chrono04 && cargo clippy --workspace --all-targets -- -D warnings && cargo clippy --workspace --all-targets --no-default-features -- -D warnings && cargo clippy -p frieze --all-targets --features uuid1 -- -D warnings && cargo clippy -p frieze --all-targets --features chrono04 -- -D warnings && cargo test --workspace && cargo test --workspace --no-default-features && cargo test -p frieze --features uuid1 && cargo test -p frieze --features chrono04 && grep -rqi 'unresolved' docs/library/ && grep -rqi 'unresolved' docs/cli/ && git diff --quiet origin/main -- .github"
assignee: null
branch: task/1129-1805-reject-unresolved-partial-refs
created_at: 2026-11-29T18:01:00Z
updated_at: 2026-11-29T18:23:05Z
---

# feat: reject partials whose `$ref` points at a schema that is not generated

## Overview

`compose` (`crates/domain/frieze-usecase/src/compose.rs`) rejects a
partial that already carries `components.schemas`
(`Error::PartialAlreadyHasSchemas`), but it never looks at the `$ref`s
inside the partial. A hand-written partial that says
`$ref: '#/components/schemas/Bok'` when the generated schema is `Book`
composes cleanly and the dangling reference ships in the output.
Endpoints are written by hand in the partial, so this is the most
likely mistake a user makes, and the composer is the place that knows
both sides. Stop it there.

This must land before the first crates.io release: added later, it
would start rejecting partials that used to compose, which is a
behavior change for existing users.

Behavior:

- Only `$ref` values of the form `#/components/schemas/<name>` are
  checked, wherever they appear in the partial (`paths`, `components`
  other than `schemas`, vendor extensions, ... — any value the partial
  carries, including the opaque ones).
- If `<name>` is not a key of the composed `components.schemas`,
  `compose` and `compose_components` return an error and produce no
  document. The check runs against the composed map, so it applies the
  same way to both entry points.
- The error names every unresolved reference — not just the first —
  and gives each one's location in the partial as a JSON Pointer (or an
  equivalent path that does not depend on YAML line numbers). Order the
  list deterministically (document order).
- Other `$ref`s are out of scope and must keep passing untouched:
  `#/components/responses/...`, `#/components/parameters/...` and other
  local refs into parts the partial owns, refs to external files, and
  URLs. A JSON Pointer escape in the name (`~0`, `~1`) is decoded before
  the lookup, or explicitly documented as compared verbatim — pick one
  and test it.
- Opaque parts of the partial (`paths` and the like) stay opaque values
  passed through as they are; the check only walks them.
- `cargo frieze generate` reports the error with the output name and
  the partial's path, as it does for its other per-output errors, and
  exits non-zero. `--check` ends with the same error.

Add the new error as a variant of `frieze_model::Error` (beside
`PartialAlreadyHasSchemas` in `crates/domain/frieze-model/src/error.rs`)
or wherever the existing per-output CLI errors make it fit best; keep the
`Display` text actionable (say which name did not resolve and where).

Tests:

- A partial with unresolved `#/components/schemas/...` refs (at least
  two, in different places, e.g. a response body under `paths` and a
  `components.responses` entry) makes `compose` fail with an error that
  lists each name and location.
- A partial whose `#/components/schemas/...` refs all resolve, plus
  out-of-scope refs (`#/components/responses/...`, an external file,
  a URL), composes exactly as before.
- `compose_components` rejects the same way.
- CLI end-to-end, in `crates/apps/frieze-cli/tests/generate.rs`
  following the existing harness: a fixture under
  `crates/apps/frieze-cli/tests/fixtures/` whose partial carries an
  unresolved ref makes `cargo frieze generate` (and `--check`) fail with
  a message containing the output name and the partial's path. Keep the
  fixture as small as the existing error fixtures.

Docs: describe the check where `compose` is described in
`docs/library/README.md` and `docs/cli/README.md` (the word
"unresolved" is what the check command looks for), and update any
other doc in `docs/` that states `compose` passes the partial through
without checking.

`.github/` stays untouched (the check command enforces it).

## Acceptance criteria

### Automated (pipeline-verified)

- [x] `compose` and `compose_components` return an error listing every
      unresolved `#/components/schemas/<name>` reference in the partial
      with its location, covered by tests in the workspace.
- [x] Partials whose schema refs resolve, and partials with only
      out-of-scope refs (other component kinds, external files, URLs),
      still compose as before, covered by tests.
- [x] `cargo frieze generate` and `--check` fail on a fixture with an
      unresolved ref, with a message naming the output and the partial's
      path, covered by an end-to-end test in
      `crates/apps/frieze-cli/tests/generate.rs`.
- [x] `docs/library/` and `docs/cli/` describe the check (the
      `grep -rqi 'unresolved'` gates in the check command).
- [x] The full fmt / build / clippy / test matrix passes and `.github/`
      is unchanged.
