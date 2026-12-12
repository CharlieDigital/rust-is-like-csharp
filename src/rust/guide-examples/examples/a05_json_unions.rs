// Demonstrates: Serialize tagged enum variants
// Guide: docs/pages/advanced/json-serialization.md
// Run:   cargo run -p guide-examples --example a05_json_unions

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
enum Event {
    Message { text: String },
    Score { value: u8 },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event = Event::Message {
        text: "Hello".into(),
    };
    let json = serde_json::to_string(&event)?;
    let decoded: Event = serde_json::from_str(&json)?;
    println!("{json}: {decoded:?}");
    Ok(())
}
