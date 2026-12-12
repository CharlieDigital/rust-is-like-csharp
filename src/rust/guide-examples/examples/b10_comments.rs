// Demonstrates: item documentation and ordinary comments
// Guide: docs/pages/basics/comments.md#document-an-item
// Run:   cargo run -p guide-examples --example b10_comments
//! A small example of Rust documentation comments.

/// Returns a greeting for the given name.
fn greet(name: &str) -> String {
    format!("Hello {name}")
}
fn main() {
    // Check the result before displaying it.
    let greeting = greet("Ada");
    assert_eq!(greeting, "Hello Ada");
    println!("{greeting}");
}
