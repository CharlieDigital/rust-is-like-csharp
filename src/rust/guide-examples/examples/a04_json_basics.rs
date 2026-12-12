// Demonstrates: Serialize and deserialize a record
// Guide: docs/pages/advanced/json-serialization.md
// Run:   cargo run -p guide-examples --example a04_json_basics

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Person {
    first_name: String,
    #[serde(default)]
    active: bool,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let person: Person = serde_json::from_str(r#"{"firstName":"Ada"}"#)?;
    println!("{}", serde_json::to_string_pretty(&person)?);
    Ok(())
}
