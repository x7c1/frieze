use frieze::Schema;

#[derive(Schema)]
struct Tags {
    #[frieze(max_length = 10)]
    tags: Vec<String>,
}

fn main() {}
