//! `#[frieze(max_length = <expr>)]` on a `String` field emits `maxLength`
//! next to the property's `type: string` (`docs/field-shapes/max-length.md`).
//! The expression is evaluated in the generated code as a `usize`, so it
//! may name a constant of the user's own type, be a literal, or be any
//! other constant expression. A non-nullable string renders identically
//! under OAS 3.0 and 3.1, which `snapshot_yaml` asserts.

use frieze::Schema;

mod common;

#[derive(Schema)]
#[allow(dead_code)]
pub struct Comment {
    #[frieze(max_length = Comment::BODY_MAX_LEN)]
    body: String,
}

impl Comment {
    pub const BODY_MAX_LEN: usize = 2000;
}

const TITLE_UNIT: usize = 40;

/// A post whose fields exercise the other expression forms and the
/// combination with a doc comment.
#[derive(Schema)]
#[allow(dead_code)]
pub struct Post {
    /// The post's title.
    #[frieze(max_length = 2 * TITLE_UNIT)]
    title: String,
    #[frieze(max_length = 140)]
    summary: String,
    /// Free-form body.
    body: String,
}

fn comment_schemas() -> frieze_model::Schemas {
    frieze::SchemasBuilder::new()
        .add::<Comment>()
        .build()
        .expect("schemas build should succeed for valid input")
}

#[test]
fn max_length_from_an_associated_constant_renders_under_both_versions() {
    insta::assert_snapshot!(common::snapshot_yaml(comment_schemas()), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Comment:
          type: object
          required:
          - body
          properties:
            body:
              type: string
              maxLength: 2000
    ");
}

#[test]
fn rendered_max_length_equals_the_constant() {
    let yaml = common::snapshot_yaml(comment_schemas());
    let document: serde_yaml::Value = serde_yaml::from_str(&yaml).expect("rendered YAML parses");
    let max_length = document["components"]["schemas"]["Comment"]["properties"]["body"]
        ["maxLength"]
        .as_u64()
        .expect("`maxLength` is rendered as an integer");
    assert_eq!(max_length, Comment::BODY_MAX_LEN as u64);
}

#[test]
fn literal_and_constant_expressions_render_next_to_the_description() {
    let s: frieze_model::Schemas = frieze::SchemasBuilder::new()
        .add::<Post>()
        .build()
        .expect("schemas build should succeed for valid input");

    insta::assert_snapshot!(common::snapshot_yaml(s), @"
    openapi: X.Y.Z
    info:
      title: snapshot test
      version: 0.0.0
    components:
      schemas:
        Post:
          type: object
          description: |-
            A post whose fields exercise the other expression forms and the
            combination with a doc comment.
          required:
          - title
          - summary
          - body
          properties:
            title:
              type: string
              description: The post's title.
              maxLength: 80
            summary:
              type: string
              maxLength: 140
            body:
              type: string
              description: Free-form body.
    ");
}
