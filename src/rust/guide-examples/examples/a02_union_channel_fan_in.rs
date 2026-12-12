// Demonstrates: Fan in different event types
// Guide: docs/pages/advanced/channels.md
// Run:   cargo run -p guide-examples --example a02_union_channel_fan_in

use tokio::sync::mpsc;

#[derive(Debug)]
enum CallFacet {
    Transcript(String),
    Score(u8),
}

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(4);
    let first = tx.clone();
    let a = tokio::spawn(async move {
        first
            .send(CallFacet::Transcript("hello".into()))
            .await
            .unwrap();
    });
    let b = tokio::spawn(async move {
        tx.send(CallFacet::Score(7)).await.unwrap();
    });
    while let Some(facet) = rx.recv().await {
        match facet {
            CallFacet::Transcript(text) => println!("Transcript: {text}"),
            CallFacet::Score(score) => println!("Score: {score}"),
        }
    }
    a.await.unwrap();
    b.await.unwrap();
}
