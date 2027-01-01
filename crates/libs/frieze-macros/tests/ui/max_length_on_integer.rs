use frieze::Schema;

#[derive(Schema)]
struct Counter {
    #[frieze(max_length = 10)]
    count: i64,
}

fn main() {}
