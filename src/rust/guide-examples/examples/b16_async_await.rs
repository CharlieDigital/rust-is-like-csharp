// Demonstrates: Tokio futures, joining, selection, and spawning.
// Guide: docs/pages/basics/async-await.md#run-the-example
// Run:   cargo run -p guide-examples --example b16_async_await

async fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

#[tokio::main]
async fn main() {
    let future = greet("Ada");
    println!("{}", future.await);
    let (a, b) = tokio::join!(greet("Ada"), greet("Alan"));
    println!("{a}; {b}");
    tokio::select! {
        value = greet("Didi") => println!("{value}"),
    }
    let name = String::from("Tomi");
    let task = tokio::spawn(async move { greet(&name).await });
    println!("{}", task.await.expect("task failed"));
}
