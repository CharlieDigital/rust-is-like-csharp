// Demonstrates: Destructuring, slice patterns, and struct update.
// Guide: docs/pages/basics/destructuring-spread.md#structs
// Run:   cargo run -p guide-examples --example b14_destructuring

#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

fn main() {
    let user = User {
        name: "Ada".into(),
        age: 30,
    };
    let User { name, age } = &user;
    assert_eq!((name.as_str(), *age), ("Ada", 30));

    let older = User { age: 31, ..user };
    assert_eq!(older.name, "Ada");

    let names = ["Tomi", "Rascal", "Puck"];
    match names.as_slice() {
        [first, rest @ ..] => {
            println!("{first} and {} more", rest.len());
        }
        [] => println!("No names"),
    }
}
