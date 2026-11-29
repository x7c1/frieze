//! Finding the `$ref`s of a partial OAS document that point at a
//! schema the composed document does not contain.
//!
//! Only references of the form `#/components/schemas/<name>` are
//! checked. Every other `$ref` — into another component map
//! (`#/components/responses/...`), into any other local part of the
//! document, to an external file, or to a URL — points at something the
//! partial owns or that lives outside the document, so it is left alone.
//!
//! The walk covers every value the partial carries, the opaque ones
//! included (`paths`, `servers`, `tags`, component maps other than
//! `schemas`, vendor extensions at the top level and under `info`, ...),
//! and only reads them: nothing is rewritten. `components.schemas`
//! itself is not walked — it is the generated side, whose references
//! the schema builder has already resolved.
//!
//! Members are visited in document order, i.e. the order the composed
//! document serializes them in, so the reported list is deterministic.

use frieze_model::UnresolvedSchemaRef;
use frieze_openapi::Document;
use serde_json::Value;

use crate::edit_distance::suggest_key;

/// The `$ref` prefix of a reference into `components.schemas`, as a
/// URI fragment holding a JSON Pointer.
const SCHEMA_REF_PREFIX: &str = "#/components/schemas/";

/// Returns every `#/components/schemas/<name>` reference of `document`
/// whose `<name>` is not a key of the document's own
/// `components.schemas`, in document order.
///
/// `<name>` is the first JSON Pointer segment after the prefix, with the
/// `~1` (`/`) and `~0` (`~`) escapes decoded before the lookup. A
/// reference that goes deeper into a schema
/// (`#/components/schemas/Book/properties/id`) is checked by that first
/// segment only. Percent-encoding is not decoded: OAS component names
/// never need it.
pub(crate) fn unresolved_schema_refs(document: &Document) -> Vec<UnresolvedSchemaRef> {
    let known = document
        .components
        .iter()
        .flat_map(|components| components.schemas.keys())
        .map(String::as_str)
        .collect();
    let mut walker = Walker {
        known,
        found: Vec::new(),
    };
    let info = &document.info;
    for (key, value) in &info.extensions {
        walker.visit(value, &child_pointer(&child_pointer("", "info"), key));
    }
    let opaque_before_components = [("servers", &document.servers), ("paths", &document.paths)];
    for (key, value) in opaque_before_components {
        if let Some(value) = value {
            walker.visit(value, &child_pointer("", key));
        }
    }
    if let Some(components) = &document.components {
        let base = child_pointer("", "components");
        for (key, value) in &components.other {
            walker.visit(value, &child_pointer(&base, key));
        }
    }
    let opaque_after_components = [
        ("security", &document.security),
        ("tags", &document.tags),
        ("externalDocs", &document.external_docs),
    ];
    for (key, value) in opaque_after_components {
        if let Some(value) = value {
            walker.visit(value, &child_pointer("", key));
        }
    }
    for (key, value) in &document.extensions {
        walker.visit(value, &child_pointer("", key));
    }
    walker.found
}

/// Accumulates the unresolved references while walking the values of
/// one document.
struct Walker<'a> {
    /// The names of the composed `components.schemas`, in their order
    /// (which is also the tie-break order of the suggestion).
    known: Vec<&'a str>,
    found: Vec<UnresolvedSchemaRef>,
}

impl Walker<'_> {
    /// Visits `value`, located at the JSON Pointer `pointer`, and every
    /// value nested inside it.
    fn visit(&mut self, value: &Value, pointer: &str) {
        match value {
            Value::Object(members) => {
                for (key, member) in members {
                    let member_pointer = child_pointer(pointer, key);
                    if key == "$ref" {
                        if let Value::String(reference) = member {
                            self.check(reference, member_pointer.clone());
                        }
                    }
                    self.visit(member, &member_pointer);
                }
            }
            Value::Array(items) => {
                for (index, item) in items.iter().enumerate() {
                    self.visit(item, &child_pointer(pointer, &index.to_string()));
                }
            }
            Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => {}
        }
    }

    /// Records `reference` when it points into `components.schemas` at
    /// a name the composed map does not hold.
    fn check(&mut self, reference: &str, location: String) {
        let Some(rest) = reference.strip_prefix(SCHEMA_REF_PREFIX) else {
            return;
        };
        let segment = rest.split('/').next().unwrap_or_default();
        let name = decode_segment(segment);
        if self.known.contains(&name.as_str()) {
            return;
        }
        let suggestion = suggest_key(&name, &self.known).map(str::to_string);
        self.found.push(UnresolvedSchemaRef {
            reference: reference.to_string(),
            name,
            location,
            suggestion,
        });
    }
}

/// Appends `key` to `pointer` as one JSON Pointer segment, escaping `~`
/// as `~0` and `/` as `~1` (RFC 6901).
fn child_pointer(pointer: &str, key: &str) -> String {
    format!("{pointer}/{}", key.replace('~', "~0").replace('/', "~1"))
}

/// Decodes one JSON Pointer segment: `~1` to `/` first, then `~0` to
/// `~` (RFC 6901), so `~01` decodes to `~1` rather than `/`.
fn decode_segment(segment: &str) -> String {
    segment.replace("~1", "/").replace("~0", "~")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_segments_round_trip_the_escapes() {
        assert_eq!(
            child_pointer("/paths", "/books/{id}"),
            "/paths/~1books~1{id}"
        );
        assert_eq!(child_pointer("", "a~b"), "/a~0b");
        assert_eq!(decode_segment("~1books"), "/books");
        assert_eq!(decode_segment("~01"), "~1");
    }
}
