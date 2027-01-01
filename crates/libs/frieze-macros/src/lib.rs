//! Proc-macro derives for frieze.
//!
//! `#[derive(Schema)]` generates an implementation of the `frieze::Schema`
//! trait. Three top-level shapes are supported:
//!
//! - **Named struct** — a struct with no fields (`struct Empty {}`,
//!   which serde writes as `{}`) renders as `type: object` with no
//!   properties. Otherwise every field type must come from the small fixed
//!   scalar set, optionally composed with `Vec<T>`, `Option<T>`, and/or
//!   `Maybe<T>`, or be itself a `Schema`-deriving type (rendered as
//!   `$ref`). The presence/nullability mapping is documented in the
//!   table below. Struct derives additionally `impl IsStructSchema`
//!   so they can appear as the inner of an internally-tagged enum
//!   variant.
//! - **Unit-variant enum** — every variant must be a unit variant. The
//!   derive emits a `type: string, enum: [...]` schema whose values are
//!   each variant's wire name, computed from the variant identifier
//!   with any container-level `#[serde(rename_all = "...")]` applied
//!   first and any variant-level `#[serde(rename = "literal")]`
//!   overriding it.
//! - **Internally-tagged enum** (`#[serde(tag = "...")]`) — every
//!   variant must be a newtype wrapping a `Schema`-implementing struct
//!   or a unit variant, with at least one newtype variant. The derive
//!   emits a `oneOf` schema where each newtype arm is an `allOf` of the
//!   inner struct's `$ref` and a synthesized object constraining the
//!   discriminator property to the variant's wire name, and each unit
//!   arm is that synthesized object alone (serde writes a unit variant
//!   as `{"<tag>": "<wire name>"}`); the enclosing schema carries
//!   `discriminator: {propertyName: <tag>}` (no `mapping` block).
//!
//! Any other shape produces a compile error — see the field-shapes
//! spec for the full table of accepted and rejected forms.
//!
//! # Rust shape → OAS combination
//!
//! The struct mapping is driven by syntactic type recognition plus a
//! small fixed set of serde attributes the macro reads: `rename`,
//! `rename_all`, `default`, `skip_serializing_if`, and (for enum
//! containers) `tag`. Any other `#[serde(...)]` entry is rejected because
//! frieze cannot verify that a single OAS schema matches its effect
//! (`alias`,
//! `flatten`, `content`, `untagged`, `transparent`,
//! `rename_all_fields`, `with` / `serialize_with` /
//! `deserialize_with`, `from` / `try_from` / `into`, `skip` /
//! `skip_serializing` / `skip_deserializing`, `other`, and the
//! direction-split `rename(serialize = ..., deserialize = ...)` /
//! `rename_all(...)` forms) is a compile error.
//!
//! | Rust shape                                                       | Presence | Nullability        |
//! |------------------------------------------------------------------|----------|--------------------|
//! | `T` (scalar)                                                     | required | non-nullable       |
//! | `Option<T>` (serde default)                                      | required | nullable           |
//! | `Option<T>` + `#[serde(skip_serializing_if = "Option::is_none")]`| optional | non-nullable       |
//! | `Maybe<T>`                                                       | optional | nullable           |
//! | `Vec<T>`                                                         | required | array, items as T  |
//! | `Vec<Option<T>>`                                                 | required | array, items nullable |
//! | `Option<Vec<T>>`                                                 | required | nullable array     |
//! | `Option<Vec<T>>` + `#[serde(skip_serializing_if = "Option::is_none")]` | optional | non-nullable array |
//! | `Option<Vec<Option<T>>>`                                         | required | nullable array, items nullable |
//! | `Maybe<Vec<T>>`                                                  | optional | nullable array     |
//! | `Maybe<Vec<Option<T>>>`                                          | optional | nullable array, items nullable |
//!
//! # Rejected shapes (compile error)
//!
//! - `Option<Option<T>>` — serde flattens nested options.
//! - `Vec<Vec<T>>` — nested arrays are not modelled.
//! - `Vec<Maybe<T>>` — array elements cannot be `Missing`; use
//!   `Vec<Option<T>>` for arrays of nullable items.
//! - `Option<Maybe<T>>` — presence is doubly defined.
//! - `Maybe<Option<T>>` — nullability is doubly defined.
//! - `Maybe<Maybe<T>>` — nested `Maybe` is not supported.
//!
//! In addition, a `Maybe<T>` field that is missing either
//! `#[serde(default)]` or `#[serde(skip_serializing_if = "Maybe::is_missing")]`
//! is rejected at compile time: without the pair, the three-state
//! missing / null / present mapping collapses on the wire.
//!
//! # Field attribute: `#[frieze(max_length = ...)]`
//!
//! `frieze` is registered as a helper attribute of the derive. On a
//! named-struct field whose schema is a plain `type: string` — `String`,
//! `Box` / `Rc` / `Arc` of it, and `Option<...>` / `Maybe<...>` of those
//! — `#[frieze(max_length = <expr>)]` emits `maxLength` next to the
//! string schema's `type` (under OAS 3.0 and 3.1 alike):
//!
//! ```ignore
//! #[derive(Schema)]
//! pub struct Comment {
//!     #[frieze(max_length = Comment::BODY_MAX_LEN)]
//!     body: String,
//! }
//! ```
//!
//! The expression is not read by the macro; it is passed through into
//! the generated `Schema::schema()` body and evaluated there as a
//! `usize`, so a constant of the user's type, a literal, or any constant
//! expression works, and a mistyped one is a compile error at the
//! user's tokens. The attribute on any other field type, on the struct
//! or enum itself, on an enum variant, a repeated or value-less
//! `max_length`, and any other key are compile errors. A module that
//! imports the `frieze` attribute macro by its bare name can still use
//! the field attribute: rustc resolves it to the derive's helper.
//!
//! The expansion routes every reference through the `frieze::__private`
//! module so downstream users only need to depend on the `frieze` crate.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use syn::{parse, parse_macro_input, Data, DeriveInput, Ident, Meta};

use crate::expand_enum::expand_enum;
use crate::expand_struct::expand_struct;

mod doc;
mod expand_enum;
mod expand_struct;
mod field;
mod frieze_attr;
mod namespace_attr;
mod property_type;
mod register;
mod rename;
mod serde_scan;
mod ty;

/// Derive `frieze::Schema`. See the crate-level docs for the supported
/// top-level shapes (named struct, unit-variant enum, internally-tagged
/// enum), the mapping table for struct fields, and the
/// `#[frieze(max_length = ...)]` field attribute, which this derive
/// registers as its helper attribute.
#[proc_macro_derive(Schema, attributes(frieze))]
pub fn derive_schema(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    expand(ast)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

/// Test probe, not part of the API: reports what the derive receives
/// for each `#[doc = ...]` value on the input item.
///
/// Emits an inherent associated const `FRIEZE_DOC_PARTS` listing, in
/// attribute order, `("literal", <text>)` for a value the derive reads as
/// a string literal and `("macro", <macro name>)` or `("expr", "")` for
/// one it receives as an expression. The crate's own integration tests
/// use it to pin how rustc hands `doc` values to a derive.
#[doc(hidden)]
#[proc_macro_derive(__FriezeDocProbe)]
pub fn derive_doc_probe(input: TokenStream) -> TokenStream {
    let ast = parse_macro_input!(input as DeriveInput);
    doc::probe_tokens(&ast).into()
}

/// The `#[frieze(...)]` attribute macro.
///
/// Currently the only recognised sub-keyword is `namespace`. (The
/// `#[frieze(max_length = ...)]` field attribute is not this macro but
/// the helper attribute of `#[derive(Schema)]`.) The
/// `#[frieze(namespace)]` form is applied to a `mod` declaration to
/// register the module as a namespace for OAS schema-name composition
/// — see `namespace_attr::expand_namespace` in the source for the full semantics.
///
/// The attribute path is `#[frieze(...)]` rather than
/// `#[frieze::namespace]` to match serde-style conventions where a
/// single attribute name dispatches on the inner keyword
/// (`#[serde(rename = "...")]`, `#[serde(skip)]`, ...).
#[proc_macro_attribute]
pub fn frieze(args: TokenStream, input: TokenStream) -> TokenStream {
    let args_ts2: TokenStream2 = args.into();
    let (keyword, remainder) = match parse_frieze_keyword(args_ts2.clone()) {
        Ok(parts) => parts,
        Err(err) => return err.to_compile_error().into(),
    };

    match keyword.to_string().as_str() {
        "namespace" => namespace_attr::expand_namespace(remainder.into(), input),
        other => syn::Error::new(
            keyword.span(),
            format!(
                "frieze: unknown sub-keyword `{other}` for `#[frieze(...)]`. \
                 The only currently supported keyword is `namespace`."
            ),
        )
        .to_compile_error()
        .into(),
    }
}

/// Parse the attribute arguments into a leading keyword identifier and
/// the remaining tokens (for the keyword's own arg parser).
///
/// `#[frieze(namespace)]` → keyword `namespace`, remainder empty.
/// `#[frieze(namespace = "v1")]` → keyword `namespace`, remainder
///   `= "v1"`. The remainder is forwarded to the keyword's expander
/// (here `namespace_attr::expand_namespace`), which rejects non-empty
/// remainders with a curated diagnostic.
fn parse_frieze_keyword(args: TokenStream2) -> Result<(Ident, TokenStream2), syn::Error> {
    // Empty `#[frieze]` is rejected up front — the attribute is a
    // dispatch entry point and needs a keyword to know what to do.
    if args.is_empty() {
        return Err(syn::Error::new(
            proc_macro2::Span::call_site(),
            "frieze: `#[frieze(...)]` requires a sub-keyword (e.g. `#[frieze(namespace)]`).",
        ));
    }

    // Use `syn::Meta` to lift the first token group cleanly: it
    // recognises both `namespace` (Path) and `namespace = ...`
    // (NameValue) shapes uniformly, so the keyword + remainder split
    // is the same code path.
    let meta: Meta = parse(args.clone().into())?;
    match meta {
        Meta::Path(path) => {
            let ident = path.get_ident().cloned().ok_or_else(|| {
                syn::Error::new_spanned(
                    &path,
                    "frieze: `#[frieze(...)]` sub-keyword must be a single identifier.",
                )
            })?;
            Ok((ident, TokenStream2::new()))
        }
        Meta::NameValue(nv) => {
            let ident = nv.path.get_ident().cloned().ok_or_else(|| {
                syn::Error::new_spanned(
                    &nv.path,
                    "frieze: `#[frieze(...)]` sub-keyword must be a single identifier.",
                )
            })?;
            // Reconstruct the `= <value>` portion so the keyword's
            // expander can decide whether to accept or reject it.
            let value = &nv.value;
            let remainder = quote::quote! { = #value };
            Ok((ident, remainder))
        }
        Meta::List(list) => {
            let ident = list.path.get_ident().cloned().ok_or_else(|| {
                syn::Error::new_spanned(
                    &list.path,
                    "frieze: `#[frieze(...)]` sub-keyword must be a single identifier.",
                )
            })?;
            let tokens = list.tokens.clone();
            Ok((ident, tokens))
        }
    }
}

fn expand(ast: DeriveInput) -> Result<proc_macro2::TokenStream, syn::Error> {
    match &ast.data {
        Data::Struct(_) => expand_struct(&ast),
        Data::Enum(data) => expand_enum(&ast, data),
        Data::Union(_) => Err(syn::Error::new_spanned(
            &ast.ident,
            "frieze: #[derive(Schema)] does not support unions.",
        )),
    }
}
