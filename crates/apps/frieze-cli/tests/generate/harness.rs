//! The shared harness: the build lock, fixture paths, the
//! `cargo-frieze generate` runners, and the library-path renderings
//! the outputs are compared against.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

/// Serializes the e2e tests: nested cargo builds running in parallel
/// would compete for CPU and rustup/registry locks for no benefit.
pub(crate) static E2E_LOCK: Mutex<()> = Mutex::new(());

/// The frieze repository root (this manifest lives at
/// `crates/apps/frieze-cli/`).
pub(crate) fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root must resolve")
}

pub(crate) fn fixture_dir(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Runs `cargo-frieze generate` inside the fixture directory with a
/// per-fixture build directory. The fixtures declare `frieze` as a
/// path dependency into this checkout, so the generated scratch crate
/// mirrors that path (the collector's rule for path-declared frieze)
/// and the runs never touch crates.io.
pub(crate) fn run_generate(fixture: &str) -> std::process::Output {
    run_generate_args(fixture, &[])
}

/// Like [`run_generate`], with extra arguments after `generate`.
pub(crate) fn run_generate_args(fixture: &str, args: &[&str]) -> std::process::Output {
    run_generate_from(fixture, "", args)
}

/// Like [`run_generate_args`], invoked from `subdir` inside the
/// fixture — workspace fixtures exercise resolution from the root and
/// from member directories, all sharing the fixture's build directory.
pub(crate) fn run_generate_from(
    fixture: &str,
    subdir: &str,
    args: &[&str],
) -> std::process::Output {
    run_generate_in(&fixture_dir(fixture).join(subdir), fixture, args)
}

/// Runs `cargo-frieze generate` inside `dir`, building under
/// `target/e2e/<build_dir>/`.
pub(crate) fn run_generate_in(dir: &Path, build_dir: &str, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-frieze"))
        .arg("generate")
        .args(args)
        .current_dir(dir)
        .env(
            "CARGO_TARGET_DIR",
            repo_root().join("target/e2e").join(build_dir),
        )
        .output()
        .expect("cargo-frieze must spawn")
}

pub(crate) fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
}

/// The library-path rendering of the same inputs: parse the fixture's
/// partial and compose the schemas registered by `register`.
pub(crate) fn library_path_document(
    partial: &Path,
    register: impl FnOnce(frieze::SchemasBuilder) -> frieze::SchemasBuilder,
) -> frieze_openapi::Document {
    let partial: frieze_openapi::Document =
        serde_yaml::from_str(&read(partial)).expect("the fixture partial must parse");
    let schemas = register(frieze::SchemasBuilder::new())
        .build()
        .expect("the fixture schemas must build");
    frieze_usecase::compose(partial, schemas).expect("the fixture inputs must compose")
}

/// [`library_path_document`], rendered to YAML.
pub(crate) fn library_path_yaml(
    partial: &Path,
    register: impl FnOnce(frieze::SchemasBuilder) -> frieze::SchemasBuilder,
) -> String {
    frieze_openapi::to_yaml(&library_path_document(partial, register))
}

/// [`library_path_document`], rendered to pretty-printed JSON with a
/// trailing newline — the same serialization the JSON output sink
/// uses.
pub(crate) fn library_path_json(
    partial: &Path,
    register: impl FnOnce(frieze::SchemasBuilder) -> frieze::SchemasBuilder,
) -> String {
    let document = library_path_document(partial, register);
    let mut json =
        serde_json::to_string_pretty(&document).expect("the fixture document must serialize");
    json.push('\n');
    json
}
