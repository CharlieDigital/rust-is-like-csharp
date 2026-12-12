// Demonstrates: module paths, visibility, and re-exports.
// Guide: docs/pages/basics/import-vs-using.md#run-the-example
// Run:   cargo run -p guide-examples --example b18_modules_visibility

mod people {
    pub struct Person(pub &'static str);
    pub(crate) fn count() -> usize {
        1
    }
    pub(super) fn label() -> &'static str {
        "People"
    }
    pub mod nested {
        pub fn count() -> usize {
            super::count()
        }
        pub fn title() -> &'static str {
            crate::people::label()
        }
    }
}
pub use people::Person;

fn main() {
    let person = Person("Ada Lovelace");
    println!(
        "{}: {} ({})",
        people::nested::title(),
        person.0,
        people::nested::count()
    );
}
