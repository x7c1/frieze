//! Doc-comment extraction and rendering.
//!
//! Collects `#[doc = ...]` attributes into a [`Description`], converts
//! it into the token expression a `with_description(...)` call expects,
//! and composes the per-enum description from the enum-level doc plus
//! per-variant docs.
//!
//! A description whose every `doc` value is a string literal is
//! normalized here, at compile time, and emitted as a literal. One with
//! any other value (`concat!(...)`, `include_str!(...)`, ...) cannot be
//! read by the macro: rustc hands a derive such a value unexpanded. Its
//! parts are then emitted in attribute order and normalized at run time
//! by the helpers under `::frieze::__private`, which apply the same
//! rules as the compile-time path in [`parse_doc_attrs()`] and
//! [`enum_description_token()`].

mod description;
pub(crate) use description::Description;

mod description_token;
pub(crate) use description_token::description_token;

mod doc_part;
use doc_part::DocPart;

mod doc_parts;
use doc_parts::doc_parts;

mod enum_description_token;
pub(crate) use enum_description_token::enum_description_token;

mod parse_doc_attrs;
pub(crate) use parse_doc_attrs::parse_doc_attrs;

mod probe_tokens;
pub(crate) use probe_tokens::probe_tokens;
