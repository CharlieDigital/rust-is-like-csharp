// Demonstrates: owned and borrowed UTF-8 strings.
// Guide: docs/pages/basics/strings.md#owned-and-borrowed
// Run:   cargo run -p guide-examples --example b04_strings

fn main() {
    let mut name = String::from("Ada");
    name.push_str(" Lovelace");
    let borrowed: &str = &name;
    let greeting = format!("Hello, {borrowed}!");
    let json = r#"{"name":"Ada"}"#;
    let text = "é👋";
    assert_eq!(text.len(), 6);
    assert_eq!(text.chars().count(), 2);
    println!("{greeting} {json}");
}
