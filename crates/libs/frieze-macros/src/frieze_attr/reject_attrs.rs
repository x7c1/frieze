use syn::Attribute;

use super::ATTR_USAGE;

/// Rejects every `#[frieze(...)]` attribute in `attrs`. `position`
/// names the item in the message (`a struct`, `an enum variant`, ...).
pub(crate) fn reject_attrs(attrs: &[Attribute], position: &str) -> Result<(), syn::Error> {
    match attrs.iter().find(|attr| attr.path().is_ident("frieze")) {
        None => Ok(()),
        Some(attr) => Err(syn::Error::new_spanned(
            attr,
            format!(
                "frieze: `#[frieze(...)]` is not supported on {position}; it is only \
                 accepted on a field of a named struct deriving `Schema`, as {ATTR_USAGE}."
            ),
        )),
    }
}
