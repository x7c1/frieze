use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Field, Type};

use super::FieldAttrs;
use crate::ty::{type_to_display, unwrap_maybe, unwrap_option, unwrap_vec};

/// Builds the method-call suffix that attaches a maximum length to the
/// property built for `field`, or nothing when the field has no
/// `max_length`.
///
/// Leaves that syntactically cannot be a plain string are rejected here;
/// every other leaf is a named type the macro cannot classify, so the
/// expansion leaves it to the `frieze::__private::MaxLengthTarget` bound
/// of `assert_max_length_target::<Leaf>()`.
///
/// Must run after the field shape has been accepted by
/// [`crate::field::parse_field`], which already rejects the nested
/// `Option` / `Maybe` combinations.
pub(crate) fn max_length_tokens(
    field: &Field,
    attrs: &FieldAttrs,
) -> Result<TokenStream, syn::Error> {
    let Some(expr) = &attrs.max_length else {
        return Ok(TokenStream::new());
    };
    let leaf = string_leaf(&field.ty)?;
    let assertion = quote_spanned! {leaf.span()=>
        ::frieze::__private::assert_max_length_target::<#leaf>();
    };
    Ok(quote! {
        .with_max_length(::std::option::Option::Some({
            #assertion
            let max_length: usize = #expr;
            max_length
        }))
        .expect("frieze: `max_length` is only accepted on a plain string field")
    })
}

/// Peels one `Option` / `Maybe` layer off `ty` and returns the leaf
/// type, rejecting leaves that syntactically cannot be a plain string.
fn string_leaf(ty: &Type) -> Result<&Type, syn::Error> {
    let leaf = unwrap_maybe(ty).or_else(|| unwrap_option(ty)).unwrap_or(ty);
    let rendered_as = if unwrap_vec(leaf).is_some() {
        Some("type: array")
    } else {
        match type_to_display(leaf).as_str() {
            "i32" | "i64" | "u32" | "u64" => Some("type: integer"),
            "f32" | "f64" => Some("type: number"),
            "bool" => Some("type: boolean"),
            _ => None,
        }
    };
    match rendered_as {
        None => Ok(leaf),
        Some(rendered_as) => Err(syn::Error::new_spanned(
            ty,
            format!(
                "frieze: `#[frieze(max_length = ...)]` requires a field whose schema is a \
                 plain `type: string`, but `{}` renders as `{rendered_as}`. `max_length` is \
                 accepted on `String`, on `Box` / `Rc` / `Arc` of `String`, and on \
                 `Option<...>` / `Maybe<...>` of those.",
                type_to_display(ty)
            ),
        )),
    }
}
