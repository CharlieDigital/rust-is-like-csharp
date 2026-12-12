// Demonstrates: Match expressions and patterns
// Guide: docs/pages/bonus/switch-expression.md
// Run:   cargo run -p guide-examples --example e01_match_expression

fn main() {
    for n in [0, 3, 8] {
        let label = match n {
            0 => "zero".to_owned(),
            value @ 1..=5 => format!("small: {value}"),
            6 | 7 => "six or seven".to_owned(),
            value if value > 7 => "large".to_owned(),
            _ => "negative".to_owned(),
        };
        println!("{label}");
    }
}
