use frieze::Schema;
use serde::Serialize;

#[derive(Schema, Serialize)]
#[allow(dead_code)]
struct PingData {
    at: i64,
}

// A unit variant and a newtype variant of an internally-tagged enum
// share one wire-name space: `Ping` renames to `"Pong"`, the wire name
// of the unit variant `Pong`, so the two arms could not be told apart.
#[derive(Schema, Serialize)]
#[serde(tag = "kind")]
#[allow(dead_code)]
enum Event {
    #[serde(rename = "Pong")]
    Ping(PingData),
    Pong,
}

fn main() {}
