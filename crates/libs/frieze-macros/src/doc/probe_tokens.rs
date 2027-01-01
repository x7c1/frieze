use proc_macro2::TokenStream;
use quote::quote;

use super::{doc_parts, DocPart};

/// The expansion of the `__FriezeDocProbe` test derive: an inherent
/// const listing how each `doc` value on `ast` was classified.
pub(crate) fn probe_tokens(ast: &syn::DeriveInput) -> TokenStream {
    let ident = &ast.ident;
    let entries = doc_parts(&ast.attrs).into_iter().map(|part| {
        let (kind, detail) = match part {
            DocPart::Literal(s) => ("literal", s),
            DocPart::Evaluated(syn::Expr::Macro(m)) => (
                "macro",
                m.mac
                    .path
                    .segments
                    .last()
                    .map(|segment| segment.ident.to_string())
                    .unwrap_or_default(),
            ),
            DocPart::Evaluated(_) => ("expr", String::new()),
        };
        quote! { (#kind, #detail) }
    });
    quote! {
        impl #ident {
            #[allow(dead_code)]
            const FRIEZE_DOC_PARTS: &'static [(&'static str, &'static str)] =
                &[ #( #entries ),* ];
        }
    }
}
