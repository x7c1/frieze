use frieze::Schema;

#[derive(Schema)]
struct Address {
    city: String,
}

#[derive(Schema)]
struct User {
    #[frieze(max_length = 10)]
    address: Address,
}

fn main() {}
