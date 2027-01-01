//! `frieze` names both the `#[frieze(namespace)]` attribute macro and the
//! `#[frieze(...)]` helper attribute of `#[derive(Schema)]`. A module that
//! imports the attribute macro by its bare name — `use frieze::frieze;`,
//! or a glob `use frieze::*;` — can still put
//! `#[frieze(max_length = ...)]` on a field: rustc resolves an attribute
//! placed inside a deriving item to the derive's helper, with no
//! ambiguity error, and the bound reaches the schema. (The import is not
//! what resolves the field attribute: a module that imports `frieze`
//! only for field attributes gets an `unused_imports` warning.)

use frieze::Schema;

mod named_import {
    use frieze::frieze;
    use frieze::Schema;

    #[frieze(namespace)]
    pub mod v1 {
        use frieze::Schema;

        #[derive(Schema)]
        #[allow(dead_code)]
        pub struct Comment {
            #[frieze(max_length = 100)]
            pub body: String,
        }
    }

    #[derive(Schema)]
    #[allow(dead_code)]
    pub struct Note {
        #[frieze(max_length = 200)]
        pub body: String,
    }
}

mod glob_import {
    use frieze::*;

    #[derive(Schema)]
    #[allow(dead_code)]
    pub struct Memo {
        #[frieze(max_length = 300)]
        pub body: String,
    }
}

fn max_length_of<T: Schema>() -> Option<usize> {
    match T::schema() {
        frieze_model::Schema::Object(object) => {
            object
                .properties
                .values()
                .next()
                .expect("the struct has one field")
                .max_length
        }
        other => panic!("expected an object schema, got {other:?}"),
    }
}

#[test]
fn field_attribute_works_beside_a_bare_name_import_of_the_attribute_macro() {
    assert_eq!(max_length_of::<named_import::v1::Comment>(), Some(100));
    assert_eq!(max_length_of::<named_import::Note>(), Some(200));
}

#[test]
fn field_attribute_works_beside_a_glob_import_of_the_frieze_crate() {
    assert_eq!(max_length_of::<glob_import::Memo>(), Some(300));
}
