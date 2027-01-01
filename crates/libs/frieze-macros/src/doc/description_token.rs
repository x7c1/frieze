use proc_macro2::TokenStream;
use quote::quote;

use super::{Description, DocPart};

/// Builds the `Option<String>` token a `with_description(...)` call
/// expects: `None` if the description is absent, `Some(<literal>)`
/// otherwise. Emitting `None` rather than `Some("")` keeps the
/// generated code aligned with the model side's empty-container
/// normalization (the `with_description` call is then a no-op).
///
/// A [`Description::Runtime`] becomes a call to
/// `::frieze::__private::normalize_doc` over its parts.
pub(crate) fn description_token(description: &Description) -> TokenStream {
    match description {
        Description::Static(Some(s)) => {
            quote! { ::std::option::Option::Some(::std::string::String::from(#s)) }
        }
        Description::Static(None) => {
            quote! { ::std::option::Option::<::std::string::String>::None }
        }
        Description::Runtime(parts) => {
            let part_exprs = parts.iter().map(|part| match part {
                DocPart::Literal(s) => quote! { #s },
                DocPart::Evaluated(expr) => quote! { #expr },
            });
            quote! {
                ::frieze::__private::normalize_doc(&[ #( #part_exprs ),* ])
            }
        }
    }
}
