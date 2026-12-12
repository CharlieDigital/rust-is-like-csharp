// Demonstrates: typed errors, propagation, and application context
// Guide: docs/pages/basics/error-handling.md#add-a-typed-error
// Run:   cargo run -p guide-examples --example b07_error_handling
use anyhow::Context;

#[derive(Debug, thiserror::Error)]
enum NumberError {
    #[error("invalid number: {0}")]
    Invalid(#[from] std::num::ParseIntError),
}
fn parse_number(text: &str) -> Result<i32, NumberError> {
    Ok(text.parse()?)
}
fn main() -> anyhow::Result<()> {
    let value = parse_number("42").context("parsing the example number")?;
    assert_eq!(value, 42);
    assert!(parse_number("Ada").is_err());
    Ok(())
}
