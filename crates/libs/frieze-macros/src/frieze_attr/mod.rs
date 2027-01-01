//! The `#[frieze(...)]` derive helper attribute.
//!
//! `#[derive(Schema)]` registers `frieze` as a helper attribute, so a
//! `#[frieze(...)]` placed after the derive is inert for rustc and read
//! here. The attribute's contract is in the crate docs.
//!
//! [`parse_field_attrs`] reads a field's attribute; [`reject_attrs()`]
//! rejects the attribute on every other position (the struct or enum
//! itself, an enum variant, a newtype variant's field), where rustc
//! would otherwise accept it silently. [`max_length_tokens()`] builds the
//! `with_max_length(...)` call for the property.

mod max_length_tokens;
pub(crate) use max_length_tokens::max_length_tokens;

mod reject_attrs;
pub(crate) use reject_attrs::reject_attrs;

use quote::quote;
use syn::{Attribute, Expr, Meta};

/// What a named-struct field's `#[frieze(...)]` attributes carry.
#[derive(Default)]
pub(crate) struct FieldAttrs {
    /// The `max_length = <expr>` value, passed through verbatim.
    pub(crate) max_length: Option<Expr>,
}

const ATTR_USAGE: &str = "`#[frieze(max_length = <usize expression>)]`";

/// Reads every `#[frieze(...)]` attribute on a named-struct field.
///
/// Rejects, with a curated error: an attribute that is not a
/// parenthesised list (`#[frieze]`, `#[frieze = ...]`), an unknown key,
/// a `max_length` without a value (or with a list value), and a repeated
/// `max_length` (also across two attributes).
pub(crate) fn parse_field_attrs(attrs: &[Attribute]) -> Result<FieldAttrs, syn::Error> {
    let mut parsed = FieldAttrs::default();
    for attr in attrs {
        if !attr.path().is_ident("frieze") {
            continue;
        }
        if !matches!(attr.meta, Meta::List(_)) {
            return Err(syn::Error::new_spanned(
                attr,
                format!("frieze: a field's `#[frieze]` attribute takes a key: {ATTR_USAGE}."),
            ));
        }
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("max_length") {
                let path = &meta.path;
                let key = path_to_display(path);
                return Err(meta.error(format!(
                    "frieze: unknown key `{key}` in a field's `#[frieze(...)]`; the only \
                     supported key is `max_length`: {ATTR_USAGE}."
                )));
            }
            if meta.input.is_empty() || meta.input.peek(syn::Token![,]) {
                return Err(meta.error(format!(
                    "frieze: `max_length` requires a value: {ATTR_USAGE}."
                )));
            }
            if !meta.input.peek(syn::Token![=]) {
                return Err(meta.error(format!(
                    "frieze: `max_length` takes its value after `=`: {ATTR_USAGE}."
                )));
            }
            let expr: Expr = meta.value()?.parse()?;
            if parsed.max_length.is_some() {
                return Err(meta.error(
                    "frieze: `max_length` is specified more than once on this field; keep one.",
                ));
            }
            parsed.max_length = Some(expr);
            Ok(())
        })?;
    }
    Ok(parsed)
}

/// Renders a key path compactly (`max_length`, `a::b`) for a message.
fn path_to_display(path: &syn::Path) -> String {
    quote!(#path).to_string().split_whitespace().collect()
}
