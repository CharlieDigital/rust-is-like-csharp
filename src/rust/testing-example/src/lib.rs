//! A small hiring domain for examples of Rust's test tools.

#[derive(Debug, PartialEq, Eq)]
pub struct Candidate {
    pub name: String,
    pub years_of_experience: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Position {
    pub title: String,
    pub minimum_years: u8,
}

impl Candidate {
    pub fn qualifies_for(&self, position: &Position) -> bool {
        self.years_of_experience >= position.minimum_years
    }

    /// Returns the candidate's name.
    ///
    /// ```
    /// use testing_example::Candidate;
    /// let candidate = Candidate { name: "Ada".into(), years_of_experience: 5 };
    /// assert_eq!(candidate.display_name(), "Ada");
    /// ```
    pub fn display_name(&self) -> &str {
        &self.name
    }
}

impl Position {
    pub fn new(title: impl Into<String>, minimum_years: u8) -> Self {
        let title = title.into();
        assert!(!title.trim().is_empty(), "title must not be empty");
        Self {
            title,
            minimum_years,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn candidate_displays_name() {
        let candidate = Candidate {
            name: "Ada Lovelace".into(),
            years_of_experience: 5,
        };
        assert_eq!(candidate.display_name(), "Ada Lovelace");
    }

    #[tokio::test]
    async fn candidate_can_be_checked_in_an_async_test() {
        let candidate = Candidate {
            name: "Alan Turing".into(),
            years_of_experience: 3,
        };
        let position = Position::new("Engineer", 3);
        assert!(async { candidate.qualifies_for(&position) }.await);
    }

    #[test]
    #[should_panic(expected = "title must not be empty")]
    fn position_rejects_blank_title() {
        Position::new("  ", 0);
    }

    #[rstest]
    #[case(2, 3, false)]
    #[case(3, 3, true)]
    #[case(4, 3, true)]
    fn qualification_depends_on_experience(
        #[case] years: u8,
        #[case] minimum: u8,
        #[case] expected: bool,
    ) {
        let candidate = Candidate {
            name: "Ada".into(),
            years_of_experience: years,
        };
        assert_eq!(
            candidate.qualifies_for(&Position::new("Engineer", minimum)),
            expected
        );
    }
}
