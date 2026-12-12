// Demonstrates: Filtering, mapping, flattening, and folding iterators.
// Guide: docs/pages/intermediate/linq.md#filtering
// Run:   cargo run -p guide-examples --example i01_iterators_linq
fn main() {
    let teams = [vec!["Ada", "Alan"], vec!["Didi"]];
    let names: Vec<_> = teams
        .iter()
        .flat_map(|team| team.iter())
        .filter(|name| name.starts_with('A'))
        .map(|name| name.to_uppercase())
        .collect();
    let total = names.iter().fold(0, |sum, name| sum + name.len());
    assert_eq!(names, ["ADA", "ALAN"]);
    assert_eq!(total, 7);
    println!("{names:?}: {total} bytes");
}
