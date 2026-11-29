//! [`Schema`](crate::Schema) / [`Register`](crate::Register)
//! implementations for chrono's date and date-time types, behind the
//! `chrono04` feature:
//!
//! | Rust                            | name       |
//! |---------------------------------|------------|
//! | `chrono::DateTime<Utc>`         | `DateTime` |
//! | `chrono::DateTime<FixedOffset>` | `DateTime` |
//! | `chrono::DateTime<Local>`       | `DateTime` |
//! | `chrono::NaiveDate`             | `Date`     |
//!
//! `chrono::DateTime<Tz>` gets those three impls and no more, even
//! though chrono can *serialize* every `Tz`. RFC 3339 carries a numeric
//! offset and no zone name, so `Utc`, `FixedOffset` and `Local` are
//! exactly the time zones chrono implements `Deserialize` for; pinning
//! the impl set to them makes "has a frieze schema" coincide with
//! "round-trips the wire". A field typed with any other `Tz`
//! (`chrono_tz::Tz`, say) fails at derive time with the ordinary
//! missing-`Schema` trait-bound error, exactly like every other
//! unsupported type, instead of obtaining a schema that the struct's own
//! `#[derive(Deserialize)]` cannot honour.
//!
//! `chrono::NaiveDateTime` is deliberately absent: it carries no UTC
//! offset, so serde writes it as a naive `2015-09-18T23:56:04` rather
//! than an RFC 3339 `date-time`, and declaring `format: date-time` for
//! it would break the rule that the declared format matches the wire
//! shape.

// This module is itself named `chrono`, so the crate is named from the
// extern prelude with a leading `::`.
impl_primitive_schema!(::chrono::NaiveDate, "Date", Date);

// One impl per time zone rather than a single impl generic over `Tz`;
// the module doc explains why the set is pinned to the three time zones
// chrono can deserialize.
//
// All three share the schema name `"DateTime"` instead of composing the
// type argument the way generic user structs do (`Container<i64>` →
// `Int64_Container`). That is what makes them usable as fields: the
// derive emits `Reference(<DateTime<Utc> as Schema>::name())`, and only
// the bare name `DateTime` is inlined as the leaf scalar by the
// boundary. A per-`Tz` name would be wrong on the wire as well, since
// all three describe the same `{type: string, format: date-time}`
// shape.
impl_primitive_schema!(::chrono::DateTime<::chrono::Utc>, "DateTime", DateTime);
impl_primitive_schema!(
    ::chrono::DateTime<::chrono::FixedOffset>,
    "DateTime",
    DateTime
);
impl_primitive_schema!(::chrono::DateTime<::chrono::Local>, "DateTime", DateTime);

#[cfg(test)]
mod tests {
    use crate::schema::Schema;
    use frieze_model::{PropertyType, ScalarSchema, Schema as ModelSchema};

    #[test]
    fn date_time_name_is_date_time_for_every_supported_time_zone() {
        assert_eq!(
            <::chrono::DateTime<::chrono::Utc> as Schema>::name(),
            "DateTime"
        );
        assert_eq!(
            <::chrono::DateTime<::chrono::FixedOffset> as Schema>::name(),
            "DateTime"
        );
        assert_eq!(
            <::chrono::DateTime<::chrono::Local> as Schema>::name(),
            "DateTime"
        );
    }

    #[test]
    fn date_time_schema_is_scalar_date_time_for_every_supported_time_zone() {
        let expected = ModelSchema::Scalar(ScalarSchema::new(PropertyType::DateTime).unwrap());
        assert_eq!(
            <::chrono::DateTime<::chrono::Utc> as Schema>::schema(),
            expected
        );
        assert_eq!(
            <::chrono::DateTime<::chrono::FixedOffset> as Schema>::schema(),
            expected
        );
        assert_eq!(
            <::chrono::DateTime<::chrono::Local> as Schema>::schema(),
            expected
        );
    }

    #[test]
    fn naive_date_name_is_date() {
        assert_eq!(<::chrono::NaiveDate as Schema>::name(), "Date");
    }

    #[test]
    fn naive_date_schema_is_scalar_date() {
        let schema = <::chrono::NaiveDate as Schema>::schema();
        let expected = ModelSchema::Scalar(ScalarSchema::new(PropertyType::Date).unwrap());
        assert_eq!(schema, expected);
    }
}
