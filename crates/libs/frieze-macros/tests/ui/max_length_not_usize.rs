use frieze::Schema;

#[derive(Schema)]
struct Comment {
    #[frieze(max_length = "2000")]
    body: String,
}

fn main() {}
