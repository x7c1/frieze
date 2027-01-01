/// One `#[doc = ...]` value, in attribute order.
#[derive(Clone)]
pub(crate) enum DocPart {
    /// A string literal, read at compile time.
    Literal(String),
    /// Any other expression rustc accepts as a `doc` value (a macro
    /// call such as `concat!` or `include_str!`). Passed through into
    /// the generated code and evaluated there as a `&str`.
    Evaluated(syn::Expr),
}
