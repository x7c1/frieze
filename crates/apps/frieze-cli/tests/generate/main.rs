//! End-to-end tests for `cargo frieze generate`.
//!
//! Each test runs the real `cargo-frieze` binary against a fixture
//! package under `tests/fixtures/`, driving the full pipeline: read
//! `[package.metadata.frieze]`, generate and run the scratch crate
//! through real cargo (which links the fixture and dumps its
//! registered schemas), compose each partial, and write the outputs.
//!
//! Two properties are pinned:
//!
//! - **The linker path works**: the schemas arrive via the inventory
//!   registrations of the *fixture* crate linked into the scratch
//!   binary — nothing in the CLI process itself knows the fixture's
//!   types.
//! - **Byte-equivalence with the library path**: the written YAML or
//!   JSON is compared against what `compose` plus the same
//!   serialization produce in-process for the same partial and the
//!   same types.
//!
//! The tests are grouped by module:
//!
//! - [`generation`] — writing documents, compared byte for byte
//!   against the library path, including the reference example;
//! - [`check_mode`] — `--check`, alone and with the `--output` filter;
//! - [`failures`] — configuration mistakes and failures at composition;
//! - [`workspace`] — target-package resolution in workspaces;
//!
//! with the shared runners and reference renderings in [`harness`].
//!
//! The tests invoke real cargo builds, so they are serialized through
//! a lock and each fixture gets its own build directory
//! (`target/e2e/<fixture>/`) to keep runs independent; the directory
//! persists between runs so local reruns hit the incremental cache.
//! Tests that share a fixture also share its cache, so only the first
//! of them pays for a cold build.

mod check_mode;
mod failures;
mod generation;
mod harness;
mod workspace;
