use syn::Attribute;

use super::DocPart;

/// Collects the `doc` values of `attrs` in attribute order, skipping
/// the list form (`#[doc(hidden)]`, `#[doc(alias = "...")]`).
pub(super) fn doc_parts(attrs: &[Attribute]) -> Vec<DocPart> {
    let mut parts = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        // `#[doc = ...]` is a name-value attribute; `#[doc(hidden)]`
        // is a list attribute (`Meta::List`). Only the former carries a
        // description.
        let name_value = match &attr.meta {
            syn::Meta::NameValue(nv) => nv,
            syn::Meta::List(_) | syn::Meta::Path(_) => continue,
        };
        // A literal forwarded through a `macro_rules!` `$doc:expr`
        // fragment arrives wrapped in an invisible group; look through
        // it so it stays on the compile-time path.
        let mut value = &name_value.value;
        while let syn::Expr::Group(group) = value {
            value = &group.expr;
        }
        let part = match value {
            syn::Expr::Lit(syn::ExprLit {
                lit: syn::Lit::Str(s),
                ..
            }) => DocPart::Literal(s.value()),
            other => DocPart::Evaluated(other.clone()),
        };
        parts.push(part);
    }
    parts
}
