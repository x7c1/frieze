use frieze::Schema;

#[derive(Schema)]
struct Comment {
    #[frieze(max_length = 10)]
    #[frieze(max_length = 20)]
    body: String,
}

fn main() {}
