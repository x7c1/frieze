//! [`Schema`](crate::Schema) / [`Register`](crate::Register)
//! implementation for `uuid::Uuid`, behind the `uuid1` feature:
//!
//! | Rust         | name   |
//! |--------------|--------|
//! | `uuid::Uuid` | `Uuid` |

// This module is itself named `uuid`, so the crate is named from the
// extern prelude with a leading `::`.
impl_primitive_schema!(::uuid::Uuid, "Uuid", Uuid);

#[cfg(test)]
mod tests {
    use crate::schema::Schema;
    use frieze_model::{PropertyType, ScalarSchema, Schema as ModelSchema};

    #[test]
    fn uuid_name_is_uuid() {
        assert_eq!(<::uuid::Uuid as Schema>::name(), "Uuid");
    }

    #[test]
    fn uuid_schema_is_scalar_uuid() {
        let schema = <::uuid::Uuid as Schema>::schema();
        let expected = ModelSchema::Scalar(ScalarSchema::new(PropertyType::Uuid).unwrap());
        assert_eq!(schema, expected);
    }
}
