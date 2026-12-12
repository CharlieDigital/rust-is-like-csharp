// Demonstrates: Generic types, trait bounds, and type inference.
// Guide: docs/pages/basics/generics.md#generic-types
// Run:   cargo run -p guide-examples --example b15_generics

use std::fmt::Display;

struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    fn get(&self) -> &T {
        &self.value
    }
}

fn describe<T: Display>(value: &T) -> String {
    format!("Value: {value}")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let name = Holder { value: "Ada" };
    let age = "31".parse::<u32>()?;
    assert_eq!(describe(name.get()), "Value: Ada");
    assert_eq!(describe(&age), "Value: 31");
    println!("{}, {}", describe(name.get()), describe(&age));
    Ok(())
}
