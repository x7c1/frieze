//! An internally-tagged enum (`#[serde(tag = "kind")]`) may mix unit
//! variants with newtype variants. serde writes a unit variant as an
//! object holding only the tag (`{"kind": "Ping"}`), so its `oneOf` arm
//! is the synthetic tag-property object alone — the same object the
//! newtype arms put second in their `allOf` — with no `allOf` and no
//! `$ref`. Arms keep declaration order, and a unit variant adds no
//! dependency to register.
//!
//! The output is identical under both OAS 3.0 and 3.1 (the shared
//! snapshot helper renders both and asserts they agree).

use frieze::Schema;
use serde::{Deserialize, Serialize};

mod common;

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

#[derive(Schema, Serialize, Deserialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Event {
    Login(LoginData),
    Ping,
    Logout(LogoutData),
}

#[test]
fn unit_arm_is_the_tag_property_object_alone() {
    // Only the enum is added: the derived `register_into` pulls in the
    // newtype inners, and the unit variant pulls in nothing.
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Event>()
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
          - type: object
            required:
            - kind
            properties:
              kind:
                type: string
                enum:
                - Ping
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

#[test]
fn unit_variant_serializes_as_an_object_holding_only_the_tag() {
    assert_eq!(
        serde_json::to_value(Event::Ping).unwrap(),
        serde_json::json!({"kind": "Ping"})
    );
    assert_eq!(
        serde_json::to_value(Event::Login(LoginData { user_id: 7 })).unwrap(),
        serde_json::json!({"kind": "Login", "user_id": 7})
    );
}

#[test]
fn unit_variant_has_no_inner_schema_in_the_model() {
    let frieze_model::Schema::OneOf(one_of) = <Event as Schema>::schema() else {
        panic!("an internally-tagged enum derives a oneOf schema");
    };
    let inners: Vec<(&str, Option<&str>)> = one_of
        .variants
        .iter()
        .map(|v| (v.wire_name.as_str(), v.inner.as_ref().map(|n| n.as_str())))
        .collect();
    assert_eq!(
        inners,
        vec![
            ("Login", Some("LoginData")),
            ("Ping", None),
            ("Logout", Some("LogoutData")),
        ]
    );
}
