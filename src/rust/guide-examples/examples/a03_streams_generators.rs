// Demonstrates: Synchronous iterators and async streams
// Guide: docs/pages/advanced/generators-yield.md
// Run:   cargo run -p guide-examples --example a03_streams_generators

use futures::StreamExt;

#[tokio::main]
async fn main() {
    let mut next = 0;
    let numbers = std::iter::from_fn(move || {
        next += 1;
        (next <= 3).then_some(next)
    });
    for n in numbers {
        println!("{n}");
    }
    let stream = async_stream::stream! {
        for n in 1..=3 {
            yield n;
        }
    };
    futures::pin_mut!(stream);
    while let Some(n) = stream.next().await {
        println!("{n}");
    }
}
