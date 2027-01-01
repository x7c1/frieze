//! A `doc` value that is not a string literal — `concat!(...)`,
//! `include_str!(...)` — reaches the derive unexpanded, so the derive
//! evaluates it in the generated code and assembles the description at
//! run time. Its lines join the `///` lines of the same item in
//! attribute order, under the same normalization: one leading space
//! stripped, trailing whitespace trimmed, trailing blank lines dropped.
//!
//! `derive_non_literal_doc.md` next to this file holds
//! `" Read from a file.\n And its second line.\n"`; its final newline
//! leaves a blank line before whatever follows it.
//!
//! The output is identical under both OAS 3.0 and 3.1.

use frieze::Schema;
use serde::{Deserialize, Serialize};

mod common;

/// A note.
#[doc = concat!(" Up to ", "2000", " characters.   ")]
#[doc = include_str!("derive_non_literal_doc.md")]
#[doc(hidden)]
/// The last line.
#[derive(Schema)]
#[allow(dead_code)]
struct Note {
    /// The body.
    #[doc = concat!(" At most ", 2000, " characters.")]
    #[doc = include_str!("derive_non_literal_doc.md")]
    body: String,
    #[doc = concat!(" Limit: ", "2000")]
    limit: String,
}

#[test]
fn struct_and_field_descriptions_hold_evaluated_lines_in_order() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Note>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Note:
          type: object
          description: |-
            A note.
            Up to 2000 characters.
            Read from a file.
            And its second line.

            The last line.
          required:
          - body
          - limit
          properties:
            body:
              type: string
              description: |-
                The body.
                At most 2000 characters.
                Read from a file.
                And its second line.
            limit:
              type: string
              description: 'Limit: 2000'
    ");
}

/// Lifecycle state.
#[doc = concat!(" Stored as ", "snake_case", ".")]
#[derive(Schema, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
enum Status {
    /// Running.
    #[doc = include_str!("derive_non_literal_doc.md")]
    Active,
    #[doc = concat!(" Stopped after ", 3, " failures.")]
    Inactive,
    Unknown,
}

#[test]
fn unit_enum_and_variant_descriptions_hold_evaluated_lines_in_order() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Status>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Status:
          type: string
          description: |-
            Lifecycle state.
            Stored as snake_case.

            - active: Running.
              Read from a file.
              And its second line.
            - inactive: Stopped after 3 failures.
          enum:
          - active
          - inactive
          - unknown
    ");
}

/// A literal-only enum doc still composes with an evaluated variant doc.
#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
enum Mode {
    /// Fast.
    Fast,
    #[doc = concat!(" Slow, ", "but safe.")]
    Slow,
}

#[test]
fn literal_enum_doc_composes_with_an_evaluated_variant_doc() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Mode>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Mode:
          type: string
          description: |-
            A literal-only enum doc still composes with an evaluated variant doc.

            - Fast: Fast.
            - Slow: Slow, but safe.
          enum:
          - Fast
          - Slow
    ");
}

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct LoginData {
    user_id: i64,
}

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct LogoutData {
    reason: String,
}

#[doc = concat!(" A user ", "session event.")]
#[derive(Schema, Serialize, Deserialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Event {
    /// The user logged in.
    #[doc = include_str!("derive_non_literal_doc.md")]
    Login(LoginData),
    /// The user logged out.
    Logout(LogoutData),
}

#[test]
fn tagged_enum_and_variant_descriptions_hold_evaluated_lines_in_order() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Event>()
        .add::<LoginData>()
        .add::<LogoutData>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Event:
          description: |-
            A user session event.

            - Login: The user logged in.
              Read from a file.
              And its second line.
            - Logout: The user logged out.
          oneOf:
          - allOf:
            - $ref: '#/components/schemas/LoginData'
            - type: object
              required:
              - kind
              properties:
                kind:
                  type: string
                  enum:
                  - Login
          - allOf:
            - $ref: '#/components/schemas/LogoutData'
            - type: object
              required:
              - kind
              properties:
                kind:
                  type: string
                  enum:
                  - Logout
          discriminator:
            propertyName: kind
        LoginData:
          type: object
          required:
          - user_id
          properties:
            user_id:
              type: integer
              format: int64
        LogoutData:
          type: object
          required:
          - reason
          properties:
            reason:
              type: string
    ");
}

// A doc comment whose evaluated value is empty or only whitespace, with
// no other doc lines, yields no `description` key at all, on the item
// and on its fields. (Plain comments here, since a `///` line would be
// a doc line of its own.)
#[doc = concat!("", "")]
#[doc = include_str!("derive_non_literal_doc_blank.md")]
#[derive(Schema)]
#[allow(dead_code)]
struct Blank {
    #[doc = concat!(" ", "  ")]
    value: String,
}

#[test]
fn empty_evaluated_doc_omits_the_description_key() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Blank>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Blank:
          type: object
          required:
          - value
          properties:
            value:
              type: string
    ");
}

// An enum whose only docs are evaluated and blank yields no
// `description` key either.
#[doc = concat!(" ", "")]
#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
enum BlankEnum {
    #[doc = concat!("", "")]
    Only,
}

#[test]
fn empty_evaluated_enum_doc_omits_the_description_key() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<BlankEnum>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        BlankEnum:
          type: string
          enum:
          - Only
    ");
}

// The run-time path normalizes exactly as the compile-time one: the
// same text written as string literals and as `concat!` calls renders
// the same description. (Plain comments here, since a `///` line would
// join the descriptions under test.)
#[derive(Schema)]
#[allow(dead_code)]
#[doc = " leading space   "]
#[doc = "  two spaces"]
#[doc = "no space\n second physical line \t"]
#[doc = ""]
#[doc = " after a blank line"]
#[doc = ""]
#[doc = "   "]
struct AsLiterals {
    value: String,
}

#[derive(Schema)]
#[allow(dead_code)]
#[doc = concat!(" leading ", "space   ")]
#[doc = concat!("  two", " spaces")]
#[doc = concat!("no space\n", " second physical line \t")]
#[doc = concat!("", "")]
#[doc = concat!(" after a ", "blank line")]
#[doc = concat!("", "")]
#[doc = concat!(" ", "  ")]
struct AsEvaluated {
    value: String,
}

#[test]
fn run_time_normalization_matches_compile_time_normalization() {
    let render = |s: frieze_model::Schemas| common::snapshot_yaml(s);
    let literal = render(
        frieze::SchemasBuilder::new()
            .add::<AsLiterals>()
            .build()
            .expect("schemas build should succeed for valid input"),
    );
    let evaluated = render(
        frieze::SchemasBuilder::new()
            .add::<AsEvaluated>()
            .build()
            .expect("schemas build should succeed for valid input"),
    );
    assert_eq!(
        literal.replace("AsLiterals", "Same"),
        evaluated.replace("AsEvaluated", "Same")
    );
    insta::assert_snapshot!(evaluated, @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        AsEvaluated:
          type: object
          description: |-
            leading space
             two spaces
            no space
            second physical line

            after a blank line
          required:
          - value
          properties:
            value:
              type: string
    ");
}

// The same holds for an enum's composed description: enum doc and
// variant bullets (multi-line, blank-only and undocumented variants
// included) render the same whether written as string literals, which
// compose at compile time, or as `concat!` calls, which compose at run
// time.
#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
#[doc = " Enum doc.  "]
#[doc = ""]
enum EnumAsLiterals {
    #[doc = " First line."]
    #[doc = "  indented second line \t"]
    Multi,
    // A doc that is only whitespace is the case under test here.
    #[allow(clippy::empty_docs)]
    #[doc = "   "]
    BlankOnly,
    Undocumented,
    #[doc = "no leading space"]
    Single,
}

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
#[doc = concat!(" Enum ", "doc.  ")]
#[doc = concat!("", "")]
enum EnumAsEvaluated {
    #[doc = concat!(" First ", "line.")]
    #[doc = concat!("  indented ", "second line \t")]
    Multi,
    #[doc = concat!(" ", "  ")]
    BlankOnly,
    Undocumented,
    #[doc = concat!("no leading ", "space")]
    Single,
}

#[test]
fn run_time_enum_composition_matches_compile_time_composition() {
    let render = |s: frieze_model::Schemas| common::snapshot_yaml(s);
    let literal = render(
        frieze::SchemasBuilder::new()
            .add::<EnumAsLiterals>()
            .build()
            .expect("schemas build should succeed for valid input"),
    );
    let evaluated = render(
        frieze::SchemasBuilder::new()
            .add::<EnumAsEvaluated>()
            .build()
            .expect("schemas build should succeed for valid input"),
    );
    assert_eq!(
        literal.replace("EnumAsLiterals", "Same"),
        evaluated.replace("EnumAsEvaluated", "Same")
    );
    insta::assert_snapshot!(evaluated, @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        EnumAsEvaluated:
          type: string
          description: |-
            Enum doc.

            - Multi: First line.
               indented second line
            - Single: no leading space
          enum:
          - Multi
          - BlankOnly
          - Undocumented
          - Single
    ");
}
