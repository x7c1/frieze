use super::DocPart;

/// The description an item's doc comment yields.
#[derive(Clone)]
pub(crate) enum Description {
    /// Every `doc` value was a string literal; the normalized text (or
    /// `None` when it is empty) is known at compile time.
    Static(Option<String>),
    /// At least one `doc` value is evaluated at run time. Holds every
    /// part, literal or not, in attribute order, so the run-time
    /// normalization sees the lines exactly as the compile-time one
    /// would.
    Runtime(Vec<DocPart>),
}
