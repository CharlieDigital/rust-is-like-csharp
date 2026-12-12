// Demonstrates: A bounded async channel
// Guide: docs/pages/advanced/channels.md
// Run:   cargo run -p guide-examples --example a01_basic_channel

#[tokio::main]
async fn main() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(2);
    let producer = tokio::spawn(async move {
        for job in ["one", "two", "three"] {
            tx.send(job).await.expect("receiver open");
        }
    });
    while let Some(job) = rx.recv().await {
        println!("{job}");
    }
    producer.await.expect("producer finished");
}
