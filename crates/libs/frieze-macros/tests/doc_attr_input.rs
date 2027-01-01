//! Pins what rustc hands a derive for `doc` values that are not string
//! literals.
//!
//! A `///` line reaches the derive as `#[doc = "<literal>"]`, but a
//! macro call in a `doc` attribute reaches it unexpanded: the derive
//! sees `concat!(...)` and `include_str!(...)`, not the string they
//! produce. This is why `#[derive(Schema)]` cannot read such a value at
//! compile time and passes it through into the generated code instead.
//! The probe derive reports how each value arrived, in attribute order.

use frieze_macros::__FriezeDocProbe;

/// A literal line.
#[doc = concat!("Up to ", 2000, " characters.")]
#[doc = include_str!("doc_attr_input.txt")]
#[doc = stringify!(a b)]
#[doc(hidden)]
/// A last literal line.
#[derive(__FriezeDocProbe)]
#[allow(dead_code)]
struct Probed;

#[test]
fn derive_receives_doc_macro_calls_unexpanded_in_attribute_order() {
    assert_eq!(
        Probed::FRIEZE_DOC_PARTS,
        &[
            ("literal", " A literal line."),
            ("macro", "concat"),
            ("macro", "include_str"),
            ("macro", "stringify"),
            ("literal", " A last literal line."),
        ]
    );
}

/// The same holds for attributes written after the derive.
#[derive(__FriezeDocProbe)]
#[doc = concat!("after ", "the derive")]
#[allow(dead_code)]
struct AfterDerive;

#[test]
fn doc_attributes_after_the_derive_are_received_unexpanded_too() {
    assert_eq!(
        AfterDerive::FRIEZE_DOC_PARTS,
        &[
            (
                "literal",
                " The same holds for attributes written after the derive."
            ),
            ("macro", "concat"),
        ]
    );
}
