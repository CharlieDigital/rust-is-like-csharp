// Demonstrates: derive, serde, and conditional attributes.
// Guide: docs/pages/intermediate/decorators-vs-attributes.md#attributes-and-macros
// Run:   cargo run -p guide-examples --example i08_attributes
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
struct Candidate {
    name: String,
    #[serde(rename = "yearsOfExperience")]
    years_of_experience: u8,
}

fn main() -> Result<(), serde_json::Error> {
    let candidate = Candidate {
        name: "Ada Lovelace".into(),
        years_of_experience: 5,
    };
    let json = serde_json::to_string(&candidate)?;
    let decoded: Candidate = serde_json::from_str(&json)?;
    assert_eq!(candidate, decoded);
    println!("{json}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_renamed_field() {
        let candidate = Candidate {
            name: "Alan Turing".into(),
            years_of_experience: 3,
        };
        let json = serde_json::to_string(&candidate).unwrap();
        assert!(json.contains("yearsOfExperience"));
    }
}
