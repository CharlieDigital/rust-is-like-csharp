// Demonstrates: expressions, pattern matching, guards, and let else
// Guide: docs/pages/basics/conditionals.md#if-expressions
// Run:   cargo run -p guide-examples --example b08_conditionals
fn describe(value: Option<i32>) -> &'static str {
    let Some(n) = value else { return "missing" };
    match n {
        x if x > 0 => "positive",
        0 => "zero",
        _ => "negative",
    }
}
fn main() {
    let n = 2;
    let parity = if n % 2 == 0 { "even" } else { "odd" };
    assert_eq!(parity, "even");
    if let Some(value) = Some(n) {
        assert_eq!(value, 2);
    }
    assert_eq!(describe(Some(n)), "positive");
    assert_eq!(describe(None), "missing");
}
