//! Unit variants of an internally-tagged enum take their wire names the
//! way newtype variants do — container `rename_all` first, a per-variant
//! `rename` overriding it — and their doc comments compose into the
//! enum's `description` bullet list under the wire name.
//!
//! The output is identical under both OAS 3.0 and 3.1.

use frieze::Schema;
use serde::{Deserialize, Serialize};

mod common;

#[derive(Schema, Serialize, Deserialize)]
#[allow(dead_code)]
struct LoginData {
    user_id: i64,
}

/// A session event.
#[derive(Schema, Serialize, Deserialize)]
#[serde(tag = "event_type", rename_all = "snake_case")]
#[allow(dead_code)]
enum SessionEvent {
    /// The user logged in.
    UserLogin(LoginData),
    /// A keep-alive with no payload.
    KeepAlive,
    #[serde(rename = "bye")]
    SignedOut,
}

#[test]
fn unit_variants_follow_rename_all_rename_and_doc_composition() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<SessionEvent>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        LoginData:
          type: object
          required:
          - user_id
          properties:
            user_id:
              type: integer
              format: int64
        SessionEvent:
          description: |-
            A session event.

            - user_login: The user logged in.
            - keep_alive: A keep-alive with no payload.
          oneOf:
          - allOf:
            - $ref: '#/components/schemas/LoginData'
            - type: object
              required:
              - event_type
              properties:
                event_type:
                  type: string
                  enum:
                  - user_login
          - type: object
            required:
            - event_type
            properties:
              event_type:
                type: string
                enum:
                - keep_alive
          - type: object
            required:
            - event_type
            properties:
              event_type:
                type: string
                enum:
                - bye
          discriminator:
            propertyName: event_type
    ");
}

#[test]
fn renamed_unit_variants_serialize_under_their_wire_names() {
    assert_eq!(
        serde_json::to_value(SessionEvent::KeepAlive).unwrap(),
        serde_json::json!({"event_type": "keep_alive"})
    );
    assert_eq!(
        serde_json::to_value(SessionEvent::SignedOut).unwrap(),
        serde_json::json!({"event_type": "bye"})
    );
}
