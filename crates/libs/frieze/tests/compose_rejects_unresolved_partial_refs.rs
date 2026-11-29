//! `compose` and `compose_components` reject a partial whose
//! `$ref: '#/components/schemas/<name>'` names a schema that is not
//! generated, and leave every other `$ref` alone.
//!
//! The check runs against the composed `components.schemas` map, so a
//! hand-written endpoint that misspells a generated type's name fails
//! at composition instead of shipping a dangling reference. The error
//! lists every unresolved reference, in document order, with its
//! location as a JSON Pointer.

use frieze::Schema;
use frieze_model::{Error, UnresolvedSchemaRef};
use frieze_openapi::{to_yaml, Document};
use frieze_usecase::{components_from_schemas, compose, compose_components};

#[derive(Schema)]
#[allow(dead_code)]
struct Book {
    id: i64,
}

#[derive(Schema)]
#[allow(dead_code)]
struct Author {
    name: String,
}

fn schemas() -> frieze_model::Schemas {
    frieze::SchemasBuilder::new()
        .add::<Book>()
        .add::<Author>()
        .build()
        .expect("schemas build should succeed for valid input")
}

fn parse(yaml: &str) -> Document {
    serde_yaml::from_str(yaml).expect("partial YAML must parse as Document")
}

/// Two misspelled schema names — one in a response body under `paths`,
/// one in a `components.responses` entry — plus a resolved reference
/// between them that must not be reported.
const UNRESOLVED_YAML: &str = "\
openapi: 3.0.3
info:
  title: Unresolved
  version: 0.1.0
paths:
  /books/{id}:
    get:
      responses:
        '200':
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Bok'
        '404':
          $ref: '#/components/responses/NotFound'
  /authors:
    get:
      responses:
        '200':
          content:
            application/json:
              schema:
                type: array
                items:
                  $ref: '#/components/schemas/Author'
components:
  responses:
    NotFound:
      description: not found
      content:
        application/json:
          schema:
            $ref: '#/components/schemas/Problem'
";

fn expected_unresolved() -> Vec<UnresolvedSchemaRef> {
    vec![
        UnresolvedSchemaRef {
            reference: "#/components/schemas/Bok".to_string(),
            name: "Bok".to_string(),
            location:
                "/paths/~1books~1{id}/get/responses/200/content/application~1json/schema/$ref"
                    .to_string(),
            suggestion: Some("Book".to_string()),
        },
        UnresolvedSchemaRef {
            reference: "#/components/schemas/Problem".to_string(),
            name: "Problem".to_string(),
            location: "/components/responses/NotFound/content/application~1json/schema/$ref"
                .to_string(),
            suggestion: None,
        },
    ]
}

#[test]
fn compose_lists_every_unresolved_schema_ref_with_its_location() {
    let err = compose(parse(UNRESOLVED_YAML), schemas())
        .expect_err("compose must reject unresolved schema refs");
    assert_eq!(
        err,
        Error::UnresolvedPartialSchemaRefs {
            refs: expected_unresolved()
        }
    );
}

#[test]
fn the_message_names_each_reference_and_where_it_is() {
    let err = compose(parse(UNRESOLVED_YAML), schemas()).unwrap_err();
    let message = err.to_string();
    for needle in [
        "2 unresolved",
        "`$ref: '#/components/schemas/Bok'` at \
         `/paths/~1books~1{id}/get/responses/200/content/application~1json/schema/$ref`: \
         no schema `Bok` is generated (did you mean `Book`?)",
        "`$ref: '#/components/schemas/Problem'` at \
         `/components/responses/NotFound/content/application~1json/schema/$ref`: \
         no schema `Problem` is generated",
    ] {
        assert!(
            message.contains(needle),
            "message should contain {needle:?}, got:\n{message}"
        );
    }
}

#[test]
fn compose_components_rejects_the_same_way() {
    let components = components_from_schemas(&schemas());
    let err = compose_components(parse(UNRESOLVED_YAML), components)
        .expect_err("compose_components must reject unresolved schema refs");
    assert_eq!(
        err,
        Error::UnresolvedPartialSchemaRefs {
            refs: expected_unresolved()
        }
    );
}

/// Every schema ref resolves; the other refs point at a component map
/// the partial owns, an external file, and a URL. A vendor extension
/// and a deep pointer into a generated schema resolve too.
const RESOLVED_YAML: &str = "\
openapi: 3.1.0
info:
  title: Resolved
  version: 0.1.0
paths:
  /books:
    get:
      parameters:
      - $ref: '#/components/parameters/Limit'
      responses:
        '200':
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Book'
        '400':
          $ref: 'common.yaml#/components/responses/BadRequest'
        '500':
          $ref: 'https://example.com/errors.yaml#/components/schemas/Missing'
components:
  parameters:
    Limit:
      name: limit
      in: query
      schema:
        $ref: '#/components/schemas/Book/properties/id'
x-default-author:
  $ref: '#/components/schemas/Author'
";

#[test]
fn resolved_and_unchecked_refs_compose() {
    let composed =
        compose(parse(RESOLVED_YAML), schemas()).expect("resolved and unchecked refs must compose");

    // The same document, composed by hand: the partial with the
    // generated schemas filled in, nothing else touched.
    let mut expected = parse(RESOLVED_YAML);
    expected
        .components
        .as_mut()
        .expect("the partial carries components")
        .schemas = components_from_schemas(&schemas()).schemas;
    assert_eq!(composed, expected);
    assert_eq!(to_yaml(&composed), to_yaml(&expected));
}

#[test]
fn pointer_escapes_in_the_name_are_decoded_before_the_lookup() {
    // `~1` decodes to `/` and `~0` to `~`: no generated schema name can
    // hold either, so the decoded name is what the error reports.
    let partial = parse(
        "\
openapi: 3.0.3
info:
  title: Escapes
  version: 0.1.0
x-refs:
- $ref: '#/components/schemas/Bo~1ok'
- $ref: '#/components/schemas/Bo~0ok'
",
    );
    let err = compose(partial, schemas()).unwrap_err();
    let Error::UnresolvedPartialSchemaRefs { refs } = err else {
        panic!("expected UnresolvedPartialSchemaRefs, got {err:?}");
    };
    let found: Vec<(&str, &str)> = refs
        .iter()
        .map(|r| (r.name.as_str(), r.location.as_str()))
        .collect();
    assert_eq!(
        found,
        [("Bo/ok", "/x-refs/0/$ref"), ("Bo~ok", "/x-refs/1/$ref")]
    );
}
