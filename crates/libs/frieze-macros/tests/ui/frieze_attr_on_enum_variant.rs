use frieze::Schema;

#[derive(Schema)]
enum Status {
    #[frieze(max_length = 10)]
    Active,
    Inactive,
}

fn main() {}
