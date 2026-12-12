// Demonstrates: Structs, composition, traits, and dispatch.
// Guide: docs/pages/basics/classes.md#traits-and-interfaces
// Run:   cargo run -p guide-examples --example b12_structs_traits

#[derive(Debug, Clone, PartialEq)]
struct Contact {
    name: String,
}

struct Employee {
    contact: Contact,
}

trait Notify {
    fn notify(&self) -> String;
}

impl Notify for Employee {
    fn notify(&self) -> String {
        format!("Hello, {}", self.contact.name)
    }
}

fn send_static(value: &impl Notify) -> String {
    value.notify()
}

fn send_dynamic(value: &dyn Notify) -> String {
    value.notify()
}

fn main() {
    let employee = Employee {
        contact: Contact { name: "Ada".into() },
    };
    assert_eq!(send_static(&employee), "Hello, Ada");
    assert_eq!(send_dynamic(&employee), "Hello, Ada");
    println!("{}", employee.notify());
}
