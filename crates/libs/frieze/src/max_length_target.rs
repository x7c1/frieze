//! Compile-time gate for `#[frieze(max_length = ...)]`.
//!
//! The derive rejects the attribute syntactically on fields whose type
//! is obviously not a plain string (the numeric and boolean scalars,
//! `Vec<T>`). Every other leaf type — `String`, an owned wrapper around
//! it, a nested struct, an enum, `uuid::Uuid`, a chrono type, a type
//! alias — is a named type the macro cannot classify, so the expansion
//! calls [`assert_max_length_target`] with it and leaves the decision
//! to the trait solver: only types whose schema is a plain
//! `type: string` implement [`MaxLengthTarget`].

use std::rc::Rc;
use std::sync::Arc;

/// Marker for types whose [`crate::Schema`] renders as a plain
/// `type: string` (no `format`, no `enum`), so `maxLength` can sit next
/// to its `type`. The owned wrappers render as their inner type, so they
/// pass the marker through.
#[diagnostic::on_unimplemented(
    message = "frieze: `#[frieze(max_length = ...)]` requires a field whose schema is a plain `type: string`, but `{Self}` is not",
    label = "`maxLength` cannot apply to this type",
    note = "`max_length` is accepted on `String`, on `Box` / `Rc` / `Arc` of `String`, and on `Option<...>` / `Maybe<...>` of those; remove the attribute from this field"
)]
pub trait MaxLengthTarget {}

impl MaxLengthTarget for String {}
impl<T: MaxLengthTarget + ?Sized> MaxLengthTarget for Box<T> {}
impl<T: MaxLengthTarget + ?Sized> MaxLengthTarget for Rc<T> {}
impl<T: MaxLengthTarget + ?Sized> MaxLengthTarget for Arc<T> {}

/// No-op whose only purpose is its bound: the derive calls it with the
/// leaf type of a field carrying `#[frieze(max_length = ...)]`, so a
/// type outside [`MaxLengthTarget`] fails to compile with that trait's
/// diagnostic.
#[inline(always)]
pub fn assert_max_length_target<T: MaxLengthTarget + ?Sized>() {}
