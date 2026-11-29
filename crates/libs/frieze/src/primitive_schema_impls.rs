//! [`Schema`](crate::Schema) / [`Register`](crate::Register)
//! implementations for leaf scalar types.
//!
//! Primitive scalars implement [`Schema`](crate::Schema) and
//! [`Register`](crate::Register) so they can
//! appear as generic arguments — `Box<i64>`, `Page<String>`, etc. — and
//! let generic derive output keep uniform trait bounds across struct,
//! enum, and primitive arguments.
//!
//! Primitives intentionally **do not** implement [`crate::IsRegistrable`].
//! This is the compile-time guard that rejects
//! `Schemas::add::<i64>()` — primitives are not standalone OAS schema
//! entries. The `Schema::Scalar` arm in the boundary conversion is the
//! defensive secondary guard.
//!
//! Schema names follow OAS type/format conventions:
//!
//! | Rust   | name      |
//! |--------|-----------|
//! | `i32`  | `Int32`   |
//! | `i64`  | `Int64`   |
//! | `u32`  | `UInt32`  |
//! | `u64`  | `UInt64`  |
//! | `f32`  | `Float`   |
//! | `f64`  | `Double`  |
//! | `bool` | `Boolean` |
//! | `String` | `String` |
//!
//! Each family of types lives in a child module: the Rust primitives in
//! [`rust_primitives`], and the leaf scalars that optional features add
//! (not Rust primitives, but types that behave like one here) in `uuid`
//! (`uuid1`) and `chrono` (`chrono04`). Each feature-gated module carries
//! the table of the names it uses.
//!
//! Only the impls are feature-gated — the matching leaf variants and
//! their reserved names live unconditionally in `frieze-model`.
//!
//! Every family implements its types through `impl_primitive_schema!`,
//! which spells out every path it uses so that it expands the same way
//! in each child module.

const PRIMITIVE_SCALAR_INVARIANT_MSG: &str =
    "frieze: primitive scalar satisfies the leaf-PropertyType invariant by construction";

macro_rules! impl_primitive_schema {
    ($ty:ty, $name:literal, $variant:ident) => {
        impl $crate::schema::Schema for $ty {
            fn name() -> ::std::string::String {
                ::std::string::String::from($name)
            }
            fn schema() -> ::frieze_model::Schema {
                ::frieze_model::Schema::new_scalar(::frieze_model::PropertyType::$variant)
                    .expect($crate::primitive_schema_impls::PRIMITIVE_SCALAR_INVARIANT_MSG)
            }
        }
        impl $crate::register::Register for $ty {
            fn register_into(_builder: &mut $crate::schemas_builder::SchemasBuilder) {
                // Primitive scalars are inlined at the boundary
                // conversion and never registered as standalone
                // entries under `#/components/schemas`. The override
                // stays a no-op so transitive `register_into` calls
                // from derived schemas can be emitted uniformly
                // (`<#ty as Register>::register_into`) without the
                // macro special-casing primitive field types.
            }
        }
    };
}

// The macro is textually scoped, so the child modules must be declared
// after it.
mod rust_primitives;

#[cfg(feature = "uuid1")]
mod uuid;

#[cfg(feature = "chrono04")]
mod chrono;
