// Demonstrates: common collections and borrowed slices
// Guide: docs/pages/basics/collections.md#grow-a-list
// Run:   cargo run -p guide-examples --example b06_collections
use std::collections::{HashMap, HashSet, VecDeque};

fn total(values: &[i32]) -> i32 {
    values.iter().sum()
}
fn main() {
    let mut values = vec![1, 2];
    values.push(3);
    assert_eq!(total(&values), 6);
    assert_eq!(values.get(9), None);
    let mut counts = HashMap::new();
    *counts.entry("Ada").or_insert(0) += 1;
    assert_eq!(counts.get("Ada"), Some(&1));
    let names = HashSet::from(["Ada", "Alan", "Ada"]);
    assert_eq!(names.len(), 2);
    let mut queue = VecDeque::from(["Ada", "Alan"]);
    assert_eq!(queue.pop_front(), Some("Ada"));
    assert_eq!(values.pop(), Some(3));
}
