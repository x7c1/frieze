use frieze::Schema;

#[derive(Schema)]
#[frieze(max_length = 10)]
struct Comment {
    body: String,
}

fn main() {}
