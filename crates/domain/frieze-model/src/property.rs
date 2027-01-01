//! A validated property attached to a schema.

use crate::description::normalize_description;
use crate::error::Error;
use crate::presence::Presence;
use crate::property_name::PropertyName;
use crate::property_type::{primitive_property_type_for, PropertyType};

/// A property attached to a schema, in its validated form.
///
/// A property is the tuple (name, type, presence, description, maximum
/// length).
/// **Presence** controls whether the field name is listed under the
/// schema's `required` array; **nullability** of the value is encoded
/// inside [`PropertyType`] via [`PropertyType::Nullable`]. The two axes
/// are independent — see [`Presence`] for the four combinations they
/// enumerate. **Description** carries optional free-form text sourced
/// from the originating Rust `///` doc-comment; it is rendered as the
/// `description` field of the per-property OAS schema when present.
/// **Maximum length** is an optional upper bound on the length of a
/// string value, rendered as `maxLength` next to the string schema's
/// `type`; it is only allowed on a property whose value is a plain
/// string (see [`Property::with_max_length`]).
///
/// Validation happens once, in [`Property::new`]. The fields are `pub`
/// because the type's contract is its shape, not behavior: callers may read
/// or (re-)assign fields directly. Maintaining the documented invariants on
/// a value built via struct-literal or post-construction mutation is the
/// caller's responsibility — the constructor is the only place that checks
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    pub name: PropertyName,
    /// `ty` follows the Rust AST convention (e.g. `syn::Field::ty`, the `ty`
    /// fragment specifier in `macro_rules!`). `frieze-macros` reads
    /// `syn::Field::ty` to populate this field, so the naming is consistent
    /// across the AST boundary. Kept short and idiomatic rather than
    /// `type_` / `tpe` / `r#type`.
    pub ty: PropertyType,
    /// Whether the property key is required to appear in the serialized
    /// object. Drives the schema's `required` array; the value-level
    /// nullability is independent and lives inside [`PropertyType`].
    pub presence: Presence,
    /// Free-form description text sourced from the originating Rust
    /// `///` doc-comment. Empty / whitespace-only inputs are normalized
    /// to `None` at the [`Property::with_description`] entry point so
    /// the renderer never emits an empty `description` key (see the
    /// empty-container omission rule).
    pub description: Option<String>,
    /// Upper bound on the length of the string value, rendered as the
    /// `maxLength` field of the per-property OAS schema when present.
    /// Set through [`Property::with_max_length`].
    pub max_length: Option<usize>,
}

impl Property {
    /// Builds a property, rejecting empty names. The description is
    /// initialized to `None`; use [`Property::with_description`] to
    /// attach one.
    pub fn new(
        name: impl Into<String>,
        ty: PropertyType,
        presence: Presence,
    ) -> Result<Self, Error> {
        Ok(Self {
            name: PropertyName::new(name)?,
            ty,
            presence,
            description: None,
            max_length: None,
        })
    }

    /// Attaches a description to the property, normalizing empty or
    /// whitespace-only input to `None` so the renderer never emits an
    /// empty `description` key.
    #[must_use]
    pub fn with_description(mut self, description: Option<String>) -> Self {
        self.description = description.and_then(normalize_description);
        self
    }

    /// Attaches an upper bound on the length of the property's string
    /// value, rendered as `maxLength`. `None` leaves the property
    /// without a bound.
    ///
    /// Rejects a bound on a property whose value is not a plain string
    /// with [`Error::MaxLengthOnNonStringProperty`]. A plain string is
    /// [`PropertyType::String`], or a [`PropertyType::Reference`] to the
    /// primitive `String` schema (which the boundary conversion inlines
    /// as `type: string`), optionally wrapped once in
    /// [`PropertyType::Nullable`].
    pub fn with_max_length(mut self, max_length: Option<usize>) -> Result<Self, Error> {
        if max_length.is_some() && !is_plain_string(&self.ty) {
            return Err(Error::MaxLengthOnNonStringProperty {
                property: self.name.as_str().to_string(),
            });
        }
        self.max_length = max_length;
        Ok(self)
    }
}

/// Whether `ty` renders as a plain `type: string` schema, possibly
/// nullable. See [`Property::with_max_length`].
fn is_plain_string(ty: &PropertyType) -> bool {
    let leaf = match ty {
        PropertyType::Nullable(inner) => inner.as_ref(),
        other => other,
    };
    match leaf {
        PropertyType::String => true,
        PropertyType::Reference(name) => {
            primitive_property_type_for(name) == Some(PropertyType::String)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schema_name::SchemaName;

    #[test]
    fn rejects_empty_name() {
        let err = Property::new("", PropertyType::Int64, Presence::Required).unwrap_err();
        assert_eq!(err, Error::EmptyPropertyName);
    }

    #[test]
    fn accepts_required_property() {
        let property = Property::new("id", PropertyType::Int64, Presence::Required).unwrap();
        assert_eq!(property.name.as_str(), "id");
        assert_eq!(property.ty, PropertyType::Int64);
        assert_eq!(property.presence, Presence::Required);
        assert_eq!(property.description, None);
    }

    #[test]
    fn accepts_optional_property() {
        let property = Property::new(
            "nickname",
            PropertyType::Nullable(Box::new(PropertyType::String)),
            Presence::Optional,
        )
        .unwrap();
        assert_eq!(property.name.as_str(), "nickname");
        assert_eq!(
            property.ty,
            PropertyType::Nullable(Box::new(PropertyType::String))
        );
        assert_eq!(property.presence, Presence::Optional);
    }

    #[test]
    fn with_description_attaches_text() {
        let property = Property::new("name", PropertyType::String, Presence::Required)
            .unwrap()
            .with_description(Some("display name".into()));
        assert_eq!(property.description.as_deref(), Some("display name"));
    }

    #[test]
    fn with_description_normalizes_empty_to_none() {
        let property = Property::new("name", PropertyType::String, Presence::Required)
            .unwrap()
            .with_description(Some(String::new()));
        assert_eq!(property.description, None);
    }

    #[test]
    fn with_description_normalizes_whitespace_only_to_none() {
        let property = Property::new("name", PropertyType::String, Presence::Required)
            .unwrap()
            .with_description(Some("   \n\t  ".into()));
        assert_eq!(property.description, None);
    }

    #[test]
    fn with_max_length_attaches_bound_to_string() {
        let property = Property::new("name", PropertyType::String, Presence::Required)
            .unwrap()
            .with_max_length(Some(80))
            .unwrap();
        assert_eq!(property.max_length, Some(80));
    }

    #[test]
    fn with_max_length_accepts_nullable_string() {
        let property = Property::new(
            "name",
            PropertyType::Nullable(Box::new(PropertyType::String)),
            Presence::Optional,
        )
        .unwrap()
        .with_max_length(Some(80))
        .unwrap();
        assert_eq!(property.max_length, Some(80));
    }

    #[test]
    fn with_max_length_accepts_reference_to_primitive_string() {
        let string_ref = || PropertyType::Reference(SchemaName::new("String").unwrap());
        for ty in [string_ref(), PropertyType::Nullable(Box::new(string_ref()))] {
            let property = Property::new("name", ty, Presence::Required)
                .unwrap()
                .with_max_length(Some(3))
                .unwrap();
            assert_eq!(property.max_length, Some(3));
        }
    }

    #[test]
    fn with_max_length_none_is_accepted_on_any_type() {
        let property = Property::new("id", PropertyType::Int64, Presence::Required)
            .unwrap()
            .with_max_length(None)
            .unwrap();
        assert_eq!(property.max_length, None);
    }

    #[test]
    fn with_max_length_rejects_non_string_types() {
        let cases = [
            PropertyType::Int64,
            PropertyType::Boolean,
            PropertyType::Uuid,
            PropertyType::DateTime,
            PropertyType::Array(Box::new(PropertyType::String)),
            PropertyType::Nullable(Box::new(PropertyType::Array(Box::new(
                PropertyType::String,
            )))),
            PropertyType::Reference(SchemaName::new("User").unwrap()),
            PropertyType::Reference(SchemaName::new("Int64").unwrap()),
            PropertyType::Nullable(Box::new(PropertyType::Reference(
                SchemaName::new("User").unwrap(),
            ))),
        ];
        for ty in cases {
            let err = Property::new("field", ty.clone(), Presence::Required)
                .unwrap()
                .with_max_length(Some(10))
                .unwrap_err();
            assert_eq!(
                err,
                Error::MaxLengthOnNonStringProperty {
                    property: "field".into()
                },
                "expected `{ty:?}` to be rejected"
            );
        }
    }

    #[test]
    fn with_description_passes_through_none() {
        let property = Property::new("name", PropertyType::String, Presence::Required)
            .unwrap()
            .with_description(None);
        assert_eq!(property.description, None);
    }
}
