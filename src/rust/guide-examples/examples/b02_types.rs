// Demonstrates: primitive types and a distinct user ID type.
// Guide: docs/pages/basics/types.md#integers
// Run:   cargo run -p guide-examples --example b02_types

struct UserId(u64);

fn main() {
    let id = UserId(42);
    let age: i32 = 36;
    let count: usize = 2;
    let score: f64 = 0.5;
    let active: bool = true;
    let initial: char = 'A';
    println!("{} {age} {count} {score} {active} {initial}", id.0);
}
