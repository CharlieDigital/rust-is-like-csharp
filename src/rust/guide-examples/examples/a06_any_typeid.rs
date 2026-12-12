// Demonstrates: Downcast using Any and TypeId
// Guide: docs/pages/advanced/reflection.md
// Run:   cargo run -p guide-examples --example a06_any_typeid

use std::any::{Any, TypeId};

fn describe(value: &dyn Any) {
    if value.type_id() == TypeId::of::<String>() {
        let text = value.downcast_ref::<String>().unwrap();
        println!("{text}");
    }
}

fn main() {
    describe(&String::from("Ada"));
}
