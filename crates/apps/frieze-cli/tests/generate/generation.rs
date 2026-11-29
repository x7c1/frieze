//! Generation of documents, and byte-equivalence with the library
//! path: the single-output, multi-output, mixed-format and
//! feature-gated fixtures, the `--output` filter, and the reference
//! example.
//!
//! The reference example under `examples/basic/` is held to the same
//! harness: its committed generated document must pass
//! `cargo frieze generate --check`, so the example a new user copies
//! never drifts from what the CLI actually produces.

use crate::harness::{
    fixture_dir, library_path_json, library_path_yaml, read, repo_root, run_generate,
    run_generate_args, run_generate_in, E2E_LOCK,
};

#[test]
fn single_output_generates_the_declared_document() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = fixture_dir("single-output");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    let output = run_generate("single-output");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "generate failed.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("generated → ") && stdout.contains("openapi.yaml"),
        "stdout should announce the written path, got:\n{stdout}"
    );

    // Byte-equivalence: the CLI route (scratch crate → inventory dump
    // → compose → sink) and the in-process library route must render
    // identical bytes. `User` pulls `Profile` in transitively, exactly
    // like the inventory walk does.
    let expected = library_path_yaml(&fixture.join("openapi/partial.yaml"), |builder| {
        builder.add::<single_output::User>()
    });
    assert_eq!(read(&output_file), expected);

    // A second run is an idempotent overwrite.
    let rerun = run_generate("single-output");
    assert!(rerun.status.success());
    assert_eq!(read(&output_file), expected);
}

#[test]
fn the_basic_example_commits_a_fresh_generated_document() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Check mode only: the committed document is the thing under test,
    // so the run must never rewrite it.
    let check = run_generate_in(
        &repo_root().join("examples/basic"),
        "example-basic",
        &["--check"],
    );
    let stdout = String::from_utf8_lossy(&check.stdout);
    let stderr = String::from_utf8_lossy(&check.stderr);
    assert!(
        check.status.success(),
        "`cargo frieze generate --check` failed in examples/basic; if \
         generated/openapi.yaml is stale, regenerate it with `cargo frieze generate` \
         there.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
}

#[test]
fn multi_output_shares_one_collection_across_two_documents() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = fixture_dir("multi-output");
    let public_file = fixture.join("generated/public.yaml");
    let internal_file = fixture.join("generated/internal.yaml");
    let _ = std::fs::remove_file(&public_file);
    let _ = std::fs::remove_file(&internal_file);

    let output = run_generate("multi-output");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "generate failed.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    // Both outputs are announced, in declaration order.
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 2, "expected two generated lines:\n{stdout}");
    assert!(lines[0].contains("public.yaml"), "got: {}", lines[0]);
    assert!(lines[1].contains("internal.yaml"), "got: {}", lines[1]);

    // Each document is its own partial composed with the same
    // collected schema set (`Pet` reaches `Owner` transitively).
    for (file, partial) in [
        (&public_file, "openapi/public-partial.yaml"),
        (&internal_file, "openapi/internal-partial.yaml"),
    ] {
        let expected = library_path_yaml(&fixture.join(partial), |builder| {
            builder.add::<multi_output::Pet>()
        });
        assert_eq!(read(file), expected, "for {}", file.display());
    }
    // The two documents differ (different partials), proving the
    // per-output compose actually ran per output.
    assert_ne!(read(&public_file), read(&internal_file));
}

#[test]
fn mixed_formats_covers_json_output_and_oas_3_1_dispatch() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = fixture_dir("mixed-formats");
    let json_file = fixture.join("generated/openapi.json");
    let yaml_file = fixture.join("generated/v31.yaml");
    let _ = std::fs::remove_file(&json_file);
    let _ = std::fs::remove_file(&yaml_file);

    let output = run_generate("mixed-formats");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "generate failed.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // The `.json` output is byte-for-byte the library path's
    // pretty-JSON rendering of the same OAS 3.0 partial and types.
    let expected_json = library_path_json(&fixture.join("openapi/v30-partial.yaml"), |builder| {
        builder.add::<mixed_formats::Order>()
    });
    assert_eq!(read(&json_file), expected_json);

    // The second output's partial declares OAS 3.1: the version is
    // lifted from the partial at runtime and the serialization
    // dispatches on it — same collection, different shape.
    let expected_yaml = library_path_yaml(&fixture.join("openapi/v31-partial.yaml"), |builder| {
        builder.add::<mixed_formats::Order>()
    });
    assert_eq!(read(&yaml_file), expected_yaml);
    assert!(
        expected_yaml.starts_with("openapi: 3.1.0"),
        "the YAML output must carry the partial's 3.1 version, got:\n{expected_yaml}"
    );
    // The nullable field proves the 3.1 shape was actually emitted
    // (3.0 would say `nullable: true`).
    assert!(
        expected_yaml.contains("'null'") && !expected_yaml.contains("nullable"),
        "expected the OAS 3.1 null-type encoding, got:\n{expected_yaml}"
    );
}

#[test]
fn metadata_features_gate_what_the_collection_sees() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let fixture = fixture_dir("feature-gated");
    let output_file = fixture.join("generated/openapi.yaml");
    let _ = std::fs::remove_file(&output_file);

    let output = run_generate("feature-gated");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "generate failed.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // `Gated` sits behind the fixture's non-default `extra` feature;
    // it can only appear because `[package.metadata.frieze] features`
    // was transcribed onto the scratch crate's dependency.
    let written = read(&output_file);
    assert!(
        written.contains("Gated:"),
        "the feature-gated schema must be collected, got:\n{written}"
    );
    let expected = library_path_yaml(&fixture.join("openapi/partial.yaml"), |builder| {
        builder
            .add::<feature_gated::Base>()
            .add::<feature_gated::Gated>()
    });
    assert_eq!(written, expected);
}

#[test]
fn output_flag_generates_only_the_named_output() {
    let _guard = E2E_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    // Reuses the multi-output fixture (and its build cache).
    let fixture = fixture_dir("multi-output");
    let public_file = fixture.join("generated/public.yaml");
    let internal_file = fixture.join("generated/internal.yaml");
    let _ = std::fs::remove_file(&public_file);
    let _ = std::fs::remove_file(&internal_file);

    let output = run_generate_args("multi-output", &["--output", "public"]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "generate failed.\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // Exactly one output is announced and written.
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines.len(), 1, "expected one generated line:\n{stdout}");
    assert!(lines[0].contains("public.yaml"), "got: {}", lines[0]);
    assert!(public_file.is_file());
    assert!(
        !internal_file.exists(),
        "the filtered-out output must not be written"
    );
}
