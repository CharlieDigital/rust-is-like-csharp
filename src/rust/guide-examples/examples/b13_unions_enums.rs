// Demonstrates: Closed enums, matching, Option, and Result.
// Guide: docs/pages/basics/unions-and-closed-hierarchies.md#methods-on-an-enum
// Run:   cargo run -p guide-examples --example b13_unions_enums

enum Pet {
    Cat(String),
    Dog { name: String },
    Unknown,
}

impl Pet {
    fn name(&self) -> &str {
        match self {
            Self::Cat(name) | Self::Dog { name } => name,
            Self::Unknown => "Unknown",
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pets = [
        Pet::Cat("Puck".into()),
        Pet::Dog {
            name: "Tomi".into(),
        },
        Pet::Unknown,
    ];
    assert_eq!(pets.first().map(Pet::name), Some("Puck"));
    assert_eq!("31".parse::<u32>()?, 31);
    for pet in &pets {
        println!("{}", pet.name());
    }
    Ok(())
}
