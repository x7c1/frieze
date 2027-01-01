//! `#[frieze(max_length = ...)]` on the nullable and optional string
//! shapes under OAS 3.1: `maxLength` sits on the string schema itself,
//! next to the `type: [string, "null"]` sequence the 3.1 nullable
//! form folds the null into. Presence (`required`) follows the usual
//! composite-shape rules and is unaffected by the bound.

use frieze::Schema;
use frieze_model::Maybe;
use serde::Serialize;

mod common;

#[derive(Schema, Serialize)]
#[allow(dead_code)]
struct Profile {
    /// Shown when set; `null` otherwise.
    #[frieze(max_length = 64)]
    nickname: Option<String>,
    #[frieze(max_length = 160)]
    #[serde(skip_serializing_if = "Option::is_none")]
    bio: Option<String>,
    #[frieze(max_length = 2048)]
    #[serde(default, skip_serializing_if = "Maybe::is_missing")]
    avatar_url: Maybe<String>,
}

#[test]
fn nullable_and_optional_strings_carry_max_length_under_oas_3_1() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Profile>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml_3_1(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Profile:
          type: object
          required:
          - nickname
          properties:
            nickname:
              type:
              - string
              - 'null'
              description: Shown when set; `null` otherwise.
              maxLength: 64
            bio:
              type: string
              maxLength: 160
            avatar_url:
              type:
              - string
              - 'null'
              maxLength: 2048
    ");
}
