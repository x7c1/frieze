use frieze::Schema;

#[derive(Schema)]
struct Comment {
    #[frieze(min_length = 1)]
    body: String,
}

fn main() {}
