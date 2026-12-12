// Demonstrates: Handling optional values without null
// Guide: docs/pages/basics/nulls.md#option-vs-nulls
// Run:   cargo run -p guide-examples --example b03_option_nulls

fn initial(name: Option<&str>) -> Option<char> {
    let name = name?;
    name.chars().next()
}

fn main() {
    let name = std::env::args().nth(1);
    let name = name.as_deref();
    let display = name.unwrap_or("Unknown");
    let length = name.map(str::len);
    println!("{display}: {length:?}");
    println!("Initial: {:?}", initial(name));
    assert_eq!(initial(None), None);
}
