//! A generic internally-tagged enum may carry unit variants next to its
//! newtype-of-generic-struct variants. The unit arm needs no
//! `IsStructSchema` check and no type parameter, and renders as the
//! tag-property object alone.
//!
//! The shape is identical under OAS 3.0 and 3.1.

use frieze::Schema;
use serde::{Deserialize, Serialize};

mod common;

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct Container<T> {
    value: T,
}

#[derive(Schema, Serialize, Deserialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Slot<T> {
    Held(Container<T>),
    Empty,
}

#[test]
fn generic_enum_with_unit_variant_renders() {
    assert_eq!(<Slot<i64> as Schema>::name(), "Int64_Slot");
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Slot<i64>>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Int64_Container:
          type: object
          required:
          - value
          properties:
            value:
              type: integer
              format: int64
        Int64_Slot:
          oneOf:
          - allOf:
            - $ref: '#/components/schemas/Int64_Container'
            - type: object
              required:
              - kind
              properties:
                kind:
                  type: string
                  enum:
                  - Held
          - type: object
            required:
            - kind
            properties:
              kind:
                type: string
                enum:
                - Empty
          discriminator:
            propertyName: kind
    ");
}

#[test]
fn generic_unit_variant_serializes_as_tag_only() {
    assert_eq!(
        serde_json::to_value(Slot::<i64>::Empty).unwrap(),
        serde_json::json!({"kind": "Empty"})
    );
}
