use frieze::Schema;

#[derive(Schema)]
struct Comment {
    #[frieze(max_length)]
    body: String,
}

fn main() {}
