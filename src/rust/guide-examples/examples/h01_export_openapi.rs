// Demonstrates: Export a minimal OpenAPI document
// Guide: docs/pages/how-to/openapi-bindings.md
// Run:   cargo run -p guide-examples --example h01_export_openapi

use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let document = json!({
        "openapi": "3.0.3",
        "info": { "title": "Example API", "version": "1.0.0" },
        "paths": {}
    });
    println!("{}", serde_json::to_string_pretty(&document)?);
    Ok(())
}
