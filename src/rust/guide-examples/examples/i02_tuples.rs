// Demonstrates: Tuple destructuring and a tuple struct.
// Guide: docs/pages/intermediate/tuples.md#tuple-structs
// Run:   cargo run -p guide-examples --example i02_tuples
struct Email(String);
fn main() {
    let (name, years) = ("Ada Lovelace", 5);
    let email = Email("ada@example.com".into());
    assert_eq!(years, 5);
    println!("{name}: {}", email.0);
}
