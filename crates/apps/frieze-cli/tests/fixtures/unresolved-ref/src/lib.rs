//! End-to-end fixture: the one generated schema, which the partial
//! misspells.

use frieze::Schema;

#[derive(Schema)]
pub struct Book {
    pub id: i64,
}
