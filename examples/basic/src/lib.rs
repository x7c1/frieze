//! The Rust half of the example: the types whose schemas
//! `cargo frieze generate` collects into `components.schemas`.

use frieze::Schema;

/// A book in the catalog.
#[derive(Schema)]
pub struct Book {
    /// The catalog number.
    pub id: i64,
    pub title: String,
    pub author: Author,
}

/// The person credited with writing a book.
#[derive(Schema)]
pub struct Author {
    pub name: String,
}
