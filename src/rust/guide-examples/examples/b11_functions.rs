// Demonstrates: Functions, closure captures, and callback bounds.
// Guide: docs/pages/basics/functions.md#closures
// Run:   cargo run -p guide-examples --example b11_functions

fn apply_twice(mut f: impl FnMut()) {
    f();
    f();
}

fn multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |value| value * factor
}

fn greet(name: &str, title: Option<&str>) -> String {
    format!("Hello, {} {name}", title.unwrap_or("Friend"))
}

fn main() {
    let mut count = 0;
    apply_twice(|| count += 1);
    assert_eq!(count, 2);
    assert_eq!(multiplier(2)(21), 42);
    assert_eq!(greet("Ada", None), "Hello, Friend Ada");
    println!("{} ({count} calls)", greet("Ada", Some("Dr.")));
}
