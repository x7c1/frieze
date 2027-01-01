//! A named struct with no fields (`struct Empty {}`) — which serde
//! writes as `{}` — derives an object schema with no properties. Under
//! the empty-container rule both `properties` and `required` are left
//! out, so the schema is `type: object` plus its `description` when the
//! struct carries a doc comment. Such a struct can also be the inner of
//! an internally-tagged enum's newtype variant.
//!
//! The output is identical under both OAS 3.0 and 3.1.

use frieze::Schema;
use serde::{Deserialize, Serialize};

mod common;

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct Empty {}

/// An acknowledgement with no body.
#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct Ack {}

#[derive(Schema, Serialize, Deserialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Reply {
    Ack(Ack),
}

#[test]
fn fieldless_struct_renders_as_bare_object() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Empty>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Empty:
          type: object
    ");
}

#[test]
fn fieldless_struct_keeps_its_doc_comment_as_description() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Ack>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Ack:
          type: object
          description: An acknowledgement with no body.
    ");
}

#[test]
fn fieldless_struct_can_be_a_newtype_variant_inner() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Reply>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Ack:
          type: object
          description: An acknowledgement with no body.
        Reply:
          oneOf:
          - allOf:
            - $ref: '#/components/schemas/Ack'
            - type: object
              required:
              - kind
              properties:
                kind:
                  type: string
                  enum:
                  - Ack
          discriminator:
            propertyName: kind
    ");
}

#[test]
fn fieldless_struct_serializes_as_empty_object() {
    assert_eq!(
        serde_json::to_value(Empty {}).unwrap(),
        serde_json::json!({})
    );
    assert_eq!(
        serde_json::to_value(Reply::Ack(Ack {})).unwrap(),
        serde_json::json!({"kind": "Ack"})
    );
}
