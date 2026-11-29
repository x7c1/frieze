//! [`Schema`](crate::Schema) / [`Register`](crate::Register)
//! implementations for the Rust primitive scalars (`i32`, `i64`, `u32`,
//! `u64`, `f32`, `f64`, `bool`, `String`). The names they use are in the
//! parent module's table.

impl_primitive_schema!(i32, "Int32", Int32);
impl_primitive_schema!(i64, "Int64", Int64);
impl_primitive_schema!(u32, "UInt32", UInt32);
impl_primitive_schema!(u64, "UInt64", UInt64);
impl_primitive_schema!(f32, "Float", Float);
impl_primitive_schema!(f64, "Double", Double);
impl_primitive_schema!(bool, "Boolean", Boolean);
impl_primitive_schema!(String, "String", String);

#[cfg(test)]
mod tests {
    use crate::schema::Schema;
    use frieze_model::{PropertyType, ScalarSchema, Schema as ModelSchema};

    #[test]
    fn i32_name_is_int32() {
        assert_eq!(<i32 as Schema>::name(), "Int32");
    }

    #[test]
    fn i64_name_is_int64() {
        assert_eq!(<i64 as Schema>::name(), "Int64");
    }

    #[test]
    fn u32_name_is_uint32() {
        assert_eq!(<u32 as Schema>::name(), "UInt32");
    }

    #[test]
    fn u64_name_is_uint64() {
        assert_eq!(<u64 as Schema>::name(), "UInt64");
    }

    #[test]
    fn f32_name_is_float() {
        assert_eq!(<f32 as Schema>::name(), "Float");
    }

    #[test]
    fn f64_name_is_double() {
        assert_eq!(<f64 as Schema>::name(), "Double");
    }

    #[test]
    fn bool_name_is_boolean() {
        assert_eq!(<bool as Schema>::name(), "Boolean");
    }

    #[test]
    fn string_name_is_string() {
        assert_eq!(<String as Schema>::name(), "String");
    }

    #[test]
    fn i64_schema_is_scalar_int64() {
        let schema = <i64 as Schema>::schema();
        let expected = ModelSchema::Scalar(ScalarSchema::new(PropertyType::Int64).unwrap());
        assert_eq!(schema, expected);
    }

    #[test]
    fn string_schema_is_scalar_string() {
        let schema = <String as Schema>::schema();
        let expected = ModelSchema::Scalar(ScalarSchema::new(PropertyType::String).unwrap());
        assert_eq!(schema, expected);
    }
}
