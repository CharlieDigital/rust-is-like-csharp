// Demonstrates: bindings, constants, statics, and shadowing.
// Guide: docs/pages/basics/variables.md#inferred-types
// Run:   cargo run -p guide-examples --example b01_variables

const MAX_RETRIES: u32 = 3;
static GREETING: &str = "Hello";

fn main() {
    let mut attempts = 0;
    attempts += 1;
    let count = "42";
    let count: u32 = count.parse().expect("valid count");
    println!("{GREETING}: {attempts}/{MAX_RETRIES}, count {count}");
}
