//! A `$ref` in a partial OAS document that points at a schema the
//! composed document does not contain.

use std::fmt;

/// One `$ref: '#/components/schemas/<name>'` of a partial OAS document
/// whose `<name>` is not a key of the composed `components.schemas`.
///
/// Carried by [`crate::Error::UnresolvedPartialSchemaRefs`], which
/// lists every such reference of one partial in document order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnresolvedSchemaRef {
    /// The `$ref` value, verbatim as the partial spells it (e.g.
    /// `#/components/schemas/Bok`).
    pub reference: String,
    /// The schema name the reference looks up: the first JSON Pointer
    /// segment after `#/components/schemas/`, with the `~1` / `~0`
    /// escapes decoded.
    pub name: String,
    /// Where the `$ref` member sits in the partial, as a JSON Pointer
    /// (RFC 6901) from the document root, e.g.
    /// `/paths/~1books/get/responses/200/content/application~1json/schema/$ref`.
    pub location: String,
    /// The generated schema name closest to `name`, when it is close
    /// enough to be a plausible typo.
    pub suggestion: Option<String>,
}

impl fmt::Display for UnresolvedSchemaRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`$ref: '{}'` at `{}`: no schema `{}` is generated",
            self.reference, self.location, self.name
        )?;
        if let Some(suggestion) = &self.suggestion {
            write!(f, " (did you mean `{suggestion}`?)")?;
        }
        Ok(())
    }
}
