// Demonstrates: fieldless and data-carrying enums.
// Guide: docs/pages/basics/enums.md#integer-like-enums
// Run:   cargo run -p guide-examples --example b05_enums

#[repr(u32)]
enum Status {
    Queued = 1,
    Done = 2,
}

enum Message {
    Quit,
    Text(String),
    Move { x: i32, y: i32 },
}

fn main() {
    let statuses = [Status::Queued, Status::Done];
    for status in statuses {
        println!("status {}", status as u32);
    }
    let messages = [
        Message::Quit,
        Message::Text("Hi".into()),
        Message::Move { x: 1, y: 2 },
    ];
    for message in messages {
        match message {
            Message::Quit => println!("quit"),
            Message::Text(text) => println!("{text}"),
            Message::Move { x, y } => println!("{x}, {y}"),
        }
    }
}
