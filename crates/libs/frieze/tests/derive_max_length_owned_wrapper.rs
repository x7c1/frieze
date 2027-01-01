//! `#[frieze(max_length = ...)]` is accepted on the owned wrappers that
//! render as a plain string (`Box<String>`, `Rc<String>`,
//! `Arc<String>`, nested), directly and inside `Option` / `Maybe`. The
//! wrapper is transparent (`docs/field-shapes/owned-wrappers.md`), so the
//! property renders exactly as a `String` field with the same bound.

// `Box<String>` and friends are exactly the shapes under test, so the
// clippy lints that discourage them in application code are allowed here.
#![allow(clippy::box_collection, clippy::redundant_allocation)]

use std::rc::Rc;
use std::sync::Arc;

use frieze::Schema;
use frieze_model::Maybe;
use serde::Serialize;

mod common;

#[derive(Schema)]
#[allow(dead_code)]
struct Wrapped {
    #[frieze(max_length = 10)]
    boxed: Box<String>,
    #[frieze(max_length = 20)]
    shared: Arc<Box<String>>,
    #[frieze(max_length = 30)]
    counted: Option<Rc<String>>,
}

// A separate struct, because the `Maybe<T>` serde attribute pair needs
// `Serialize`, and serde implements it for `Rc` / `Arc` only behind its
// `rc` feature.
#[derive(Schema, Serialize)]
#[allow(dead_code)]
struct MaybeWrapped {
    #[frieze(max_length = 40)]
    #[serde(default, skip_serializing_if = "Maybe::is_missing")]
    maybe_boxed: Maybe<Box<String>>,
}

fn schemas() -> frieze_model::Schemas {
    frieze::SchemasBuilder::new()
        .add::<Wrapped>()
        .add::<MaybeWrapped>()
        .build()
        .expect("schemas build should succeed for valid input")
}

#[test]
fn owned_wrappers_of_string_carry_max_length_under_oas_3_0() {
    insta::assert_snapshot!(common::snapshot_yaml_3_0(schemas()), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        MaybeWrapped:
          type: object
          properties:
            maybe_boxed:
              type: string
              maxLength: 40
              nullable: true
        Wrapped:
          type: object
          required:
          - boxed
          - shared
          - counted
          properties:
            boxed:
              type: string
              maxLength: 10
            shared:
              type: string
              maxLength: 20
            counted:
              type: string
              maxLength: 30
              nullable: true
    ");
}

#[test]
fn owned_wrappers_of_string_carry_max_length_under_oas_3_1() {
    insta::assert_snapshot!(common::snapshot_yaml_3_1(schemas()), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        MaybeWrapped:
          type: object
          properties:
            maybe_boxed:
              type:
              - string
              - 'null'
              maxLength: 40
        Wrapped:
          type: object
          required:
          - boxed
          - shared
          - counted
          properties:
            boxed:
              type: string
              maxLength: 10
            shared:
              type: string
              maxLength: 20
            counted:
              type:
              - string
              - 'null'
              maxLength: 30
    ");
}
