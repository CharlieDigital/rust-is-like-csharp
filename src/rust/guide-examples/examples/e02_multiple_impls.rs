// Demonstrates: Separate impl blocks across modules
// Guide: docs/pages/bonus/partial-classes.md
// Run:   cargo run -p guide-examples --example e02_multiple_impls

struct Person {
    name: String,
}

impl Person {
    fn new(name: &str) -> Self {
        Self { name: name.into() }
    }
}

mod greeting {
    use super::Person;

    impl Person {
        pub fn greet(&self) {
            println!("Hello, {}", self.name);
        }
    }
}

fn main() {
    Person::new("Ada").greet();
}
