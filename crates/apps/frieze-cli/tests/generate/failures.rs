//! Failures caught before or during composition.
//!
//! Configuration mistakes (an unknown key, an unsupported output
//! extension, an `oas-version` mismatch, a frieze version requirement
//! the CLI cannot match, a frieze path dependency outside a checkout)
//! are covered by dedicated fixtures whose runs fail before any build
//! starts — those tests are cheap and skip the build lock.
//!
//! A partial whose `$ref` names a schema the crate does not generate
//! (`unresolved-ref`) fails at composition, after a real build, in
//! both write and check mode. A target crate that disables the frieze
//! `inventory` feature (`inventory-off`) is rejected with a curated
//! error; that test takes the build lock.

use crate::harness::{fixture_dir, run_generate, run_generate_args, E2E_LOCK};

#[test]
fn an_oas_version_mismatch_is_a_curated_error_without_a_build() {
    // No lock: the run fails at the consistency check, before any
    // cargo invocation.
    let fixture = fixture_dir("version-mismatch");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    let output = run_generate("version-mismatch");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail on the version mismatch"
    );
    // The message names the output, the partial's version, and the
    // pinned value.
    for needle in ["`default`", "3.0.3", "oas-version = \"3.1\""] {
        assert!(
            stderr.contains(needle),
            "stderr should contain {needle:?}, got:\n{stderr}"
        );
    }
    assert!(!output_file.exists());
}

#[test]
fn an_unresolved_partial_ref_fails_generate_and_check() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // The partial's `$ref` misspells the one generated schema, so the
    // run fails at composition, after the schemas are collected.
    let fixture = fixture_dir("unresolved-ref");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    for args in [&[][..], &["--check"][..]] {
        let output = run_generate_args("unresolved-ref", args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !output.status.success(),
            "generate {args:?} must fail on the unresolved ref"
        );
        // The message names the output, the partial's path, the
        // reference with its location, and the likely intended name.
        for needle in [
            "output `default`",
            "openapi/partial.yaml",
            "1 unresolved `#/components/schemas/` reference(s)",
            "`$ref: '#/components/schemas/Bok'` at \
             `/paths/~1books/get/responses/200/content/application~1json/schema/$ref`",
            "did you mean `Book`?",
        ] {
            assert!(
                stderr.contains(needle),
                "generate {args:?}: stderr should contain {needle:?}, got:\n{stderr}"
            );
        }
        assert!(!output_file.exists(), "no output may be written");
    }
}

#[test]
fn an_unknown_metadata_key_suggests_the_intended_one() {
    let output = run_generate("unknown-key");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail on the unknown key"
    );
    assert!(
        stderr.contains("unknown key `parital`") && stderr.contains("did you mean `partial`?"),
        "stderr should reject the typo with a suggestion, got:\n{stderr}"
    );
}

#[test]
fn an_unsupported_output_extension_lists_the_allowed_ones() {
    let output = run_generate("bad-extension");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail on the unsupported extension"
    );
    assert!(
        stderr.contains("openapi.txt") && stderr.contains("yaml, yml, json"),
        "stderr should name the path and the allowed extensions, got:\n{stderr}"
    );
}

#[test]
fn a_frieze_requirement_the_cli_cannot_match_is_a_curated_error() {
    // No lock: the run fails at the version-requirement check inside
    // the package inspection, before any build.
    let fixture = fixture_dir("version-skew");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    let output = run_generate("version-skew");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail on the frieze version skew"
    );
    // The message names both sides — the declared requirement and the
    // CLI's frieze version — plus the two ways out. The CLI version in
    // the message is this workspace's shared version, which is also
    // this test binary's own package version.
    let cli_version = env!("CARGO_PKG_VERSION");
    for needle in [
        "requires `frieze = \"=99.99.99\"`",
        &format!("this cargo-frieze collects with ({cli_version})"),
        &format!("cargo install frieze-cli --version {cli_version}"),
    ] {
        assert!(
            stderr.contains(needle),
            "stderr should contain {needle:?}, got:\n{stderr}"
        );
    }
    assert!(
        !output_file.exists(),
        "no output may be written when collection is rejected"
    );
}

#[test]
fn a_frieze_path_dependency_outside_a_checkout_is_a_curated_error() {
    // No lock: locating frieze-usecase next to the vendored path fails
    // inside the package inspection, before any build.
    let output = run_generate("vendored-frieze");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail for a frieze path outside a checkout"
    );
    for needle in [
        "does not sit inside a checkout of the frieze repository",
        "frieze-usecase",
        "vendor/frieze",
    ] {
        assert!(
            stderr.contains(needle),
            "stderr should contain {needle:?}, got:\n{stderr}"
        );
    }
}

#[test]
fn an_inventory_disabled_target_fails_with_a_curated_error() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = fixture_dir("inventory-off");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    let output = run_generate("inventory-off");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !output.status.success(),
        "generate must fail for an inventory-disabled target"
    );
    // The full curated wording is pinned: a weaker check (say, just
    // "inventory") could be satisfied by an unrelated failure whose
    // message happens to carry the fixture's path.
    assert!(
        stderr.contains("disables the frieze `inventory` feature"),
        "stderr should explain the disabled feature, got:\n{stderr}"
    );
    assert!(
        !output_file.exists(),
        "no output may be written when collection is rejected"
    );
}
