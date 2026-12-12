// Demonstrates: ranges, iterator adapters, and loop control
// Guide: docs/pages/basics/iteration.md#for-each-item
// Run:   cargo run -p guide-examples --example b09_iteration
fn main() {
    let names = ["Ada", "Alan"];
    for (index, name) in names.iter().enumerate() {
        println!("{index}: {name}");
    }
    assert_eq!(names.iter().zip(0..10).count(), 2);
    assert_eq!((0..=10).sum::<i32>(), 55);
    let mut items = vec![1, 2];
    while let Some(item) = items.pop() {
        println!("{item}");
    }
    let result = 'outer: loop {
        for n in 0..10 {
            if n == 3 {
                break 'outer n;
            }
        }
    };
    assert_eq!(result, 3);
}
