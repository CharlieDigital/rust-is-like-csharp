// Demonstrates: Implementing Iterator and using IntoIterator.
// Guide: docs/pages/intermediate/iterators-enumerables.md#a-custom-iterator
// Run:   cargo run -p guide-examples --example i04_iterators
struct Counter(u8);
impl Iterator for Counter {
    type Item = u8;
    fn next(&mut self) -> Option<Self::Item> {
        if self.0 == 3 {
            return None;
        }
        self.0 += 1;
        Some(self.0)
    }
}
fn main() {
    let values: Vec<_> = Counter(0).collect();
    let total: u8 = values.into_iter().sum();
    assert_eq!(total, 6);
    println!("{total}");
}
