# Channels

[`System.Threading.Channels`](https://learn.microsoft.com/en-us/dotnet/core/extensions/channels) gives .NET a typed, asynchronous producer-consumer queue. Use `Channel.CreateBounded` to limit queued work or `Channel.CreateUnbounded` when producers should not wait for capacity. Writers send items and readers consume them, making channels useful for high-throughput pipelines without hand-written queue synchronization.

Tokio offers several channel shapes for async Rust: `tokio::sync::mpsc` sends from multiple producers to one receiver, `broadcast` distributes values to multiple receivers, and `oneshot` delivers a single value. `tokio::select!` can wait on competing operations, such as a message and a shutdown signal. Sending an owned value transfers ownership, so the sender cannot keep using that value as shared mutable state; Rust's type system also checks thread safety when values cross threads.

A bounded queue provides *backpressure*: when it fills, an async send waits for room. Choose its capacity and shutdown behavior as part of the pipeline design.

## A Bounded Queue

The Rust example creates a channel with room for two messages. The producer runs as a Tokio task while the receiver drains the queue.

<CodeSplitter>
  <template #left>

```rust{1-2,5,9-10}
let (tx, mut rx) =
    tokio::sync::mpsc::channel(2);

let task = tokio::spawn(async move {
    tx.send("Ada").await.unwrap();
    tx.send("Alan").await.unwrap();
});

while let Some(name) = rx.recv().await {
    println!("{name}");
}
task.await.unwrap();
```

  </template>
  <template #right>

```csharp{1,5,9}
var channel = Channel.CreateBounded<string>(2);

var task = Task.Run(async () => {
  await channel.Writer.WriteAsync("Ada");
  await channel.Writer.WriteAsync("Alan");
  channel.Writer.Complete();
});

await foreach (var name in
    channel.Reader.ReadAllAsync()) {
  Console.WriteLine(name);
}
await task;
```

  </template>
</CodeSplitter>

The C# snippet needs `using System.Threading.Channels;`. The Rust snippet runs inside an async context with Tokio enabled. In either language, start the producer and consumer concurrently. Sending more than the capacity before starting the consumer can leave the producer waiting forever.

The end-of-stream contract is different. In C#, a writer calls `Complete()` or `TryComplete()`. In Rust, `recv().await` returns `None` once *all* senders have been dropped and the buffer has been drained.

The sender moves into the task. When that task finishes, its sender drops. If you keep another clone in the original scope, the receiver cannot infer that the work is done and it keeps waiting.

::: warning Handle errors at the boundary
The snippets use `unwrap()` to keep the comparison short. `send` returns an error when the receiver is gone. In an application, decide whether that means cancellation, a failed worker, or a condition to report. A successful send means the value entered the channel, not that the receiver processed it.
:::

## Separate the Ends

A sender can be cloned and passed to independent producers. The receiver stays with the single task responsible for reading. The types make the direction of data flow visible in the function signature.

<CodeSplitter>
  <template #left>

```rust{2,7}
async fn produce(
    tx: tokio::sync::mpsc::Sender<String>,
) {
    let _ = tx.send("Tomi".into()).await;
}

async fn consume(mut rx: Receiver<String>) {
    while let Some(item) = rx.recv().await {
        println!("{item}");
    }
}
```

  </template>
  <template #right>

```csharp{1-2,5-7}
async Task Produce(ChannelWriter<string> tx) {
  await tx.WriteAsync("Tomi");
}

async Task Consume(ChannelReader<string> rx) {
  await foreach (var item in
      rx.ReadAllAsync()) {
    Console.WriteLine(item);
  }
}
```

  </template>
</CodeSplitter>

On the Rust side, import `tokio::sync::mpsc::Receiver`. Tokio's receiver is single-consumer; it is not a drop-in multi-consumer work queue. If multiple workers need to process jobs, introduce a dispatcher or choose a queue designed for multiple consumers.

In .NET, completing a shared writer while other producers are still writing will reject their writes. A coordinator can await all producers and then complete the writer, optionally passing an exception to signal failure.

## Fan In Different Facets

Suppose several tasks analyze a call. One produces a transcript and another produces a score. A Rust enum can carry both shapes on one channel, and a single consumer can match each variant.

<CodeSplitter>
  <template #left>

```rust{1-4,11-15}
enum CallFacet {
    Transcript(String),
    Score(u8),
}

let (tx, mut rx) = mpsc::channel(8);
let transcript_tx = tx.clone();
let score_tx = tx.clone();
drop(tx);

while let Some(facet) = rx.recv().await {
    match facet {
        CallFacet::Transcript(t) => show(t),
        CallFacet::Score(s) => score(s),
    }
}
```

  </template>
  <template #right>

```csharp{1,5-10}
union CallFacet(Transcript, Score);

var channel =
  Channel.CreateBounded<CallFacet>(8);
await foreach (var facet in
    channel.Reader.ReadAllAsync()) {
  switch (facet.Value) {
    case Transcript t: Show(t); break;
    case Score s: SaveScore(s); break;
  }
}
```

  </template>
</CodeSplitter>

The snippets omit task creation and the domain-specific functions. In a complete program, move `transcript_tx` and `score_tx` into producer tasks and await them. The channel closes after both tasks drop their senders. Dropping the original sender before the receive loop matters: otherwise the loop can wait on a sender that will never send.

::: warning C# union preview
C# 15 union types are a preview feature. Syntax and behavior may change; check the [Microsoft Learn proposal](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/union) and your compiler version. Rust enums have supported variants with data since Rust 1.0.
:::

Ordering is per channel send, not a promise that transcript work finishes before scoring work. Include a call ID in each message if the consumer handles more than one call. If the consumer must join related facets, it can keep a map keyed by that ID and define what to do when one facet never arrives.

## More Than One Flavor

Tokio has several channel types because a queue is not always the desired contract:

- `mpsc`: each message goes to the one receiver. Use it for a work stream with one owner.
- `broadcast`: each active subscriber can receive each message. A slow subscriber can lag behind the bounded buffer and receives a lag error; handle that error rather than assuming delivery.
- `watch`: keeps the latest value. Receivers can observe changes, but intermediate values may be overwritten. It is useful for configuration or current state.
- `oneshot`: sends at most one value from one sender to one receiver. It is handy for returning a response to a task.

A `watch` channel is not an event log. If a value changes twice before a receiver wakes up, the receiver may only observe the latest value. A `broadcast` channel is not durable storage either: late subscribers do not receive messages sent before they subscribed.

## A Request and Reply

A common actor pattern uses an `mpsc` channel for requests and a `oneshot` sender inside each request for the reply. The worker owns its state, so callers do not need to lock that state directly.

```rust
use tokio::sync::{mpsc, oneshot};

struct Request {
    name: String,
    reply: oneshot::Sender<String>,
}

async fn worker(mut rx: mpsc::Receiver<Request>) {
    while let Some(request) = rx.recv().await {
        let greeting = format!("Hello, {}", request.name);
        // The caller may have stopped waiting.
        let _ = request.reply.send(greeting);
    }
}

async fn greet(tx: &mpsc::Sender<Request>) -> Option<String> {
    let (reply, response) = oneshot::channel();
    tx.send(Request { name: "Ada".into(), reply })
        .await
        .ok()?;
    response.await.ok()
}
```

This example returns `None` both when the worker is gone and when it drops the reply. Real code may want distinct errors so the caller can decide what to retry.

## Cancellation and Shutdown

Dropping a receiver prevents further sends. In a service, make shutdown explicit: stop accepting new work, wait for producers, let the receiver drain, and await the consumer task. If shutdown must be immediate, cancel the tasks and decide what to do with items still in the queue.

A bounded buffer limits the number of queued *items*, not necessarily the number of bytes. If messages contain large payloads, a small capacity can still use more memory than expected. Measure the size and workload before picking a capacity.

There is no automatic fairness guarantee for work across independent producers beyond the channel's documented behavior. Do not infer a business ordering from task scheduling. Add sequence numbers or coordinate producers if ordering is part of the contract.

## Try It

The [basic channel example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a01_basic_channel.rs) sends three jobs through a bounded queue. The [fan-in example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a02_union_channel_fan_in.rs) sends different enum variants from separate tasks and drains them in one loop.

```bash
cargo run -p guide-examples --example a01_basic_channel
cargo run -p guide-examples --example a02_union_channel_fan_in
```

## Reading the Send Result

The error from `send` contains the value that could not be delivered. That can matter if the producer needs to persist or retry it instead of losing ownership of the message.

```rust
if let Err(error) = tx.send(job).await {
    let unsent_job = error.0;
    eprintln!("consumer stopped: {unsent_job:?}");
}
```

The receiver closing does not tell the producer *why* it closed. Use a separate cancellation token or an application-specific response when the reason matters. A channel moves values; it does not replace the surrounding protocol.

## Choosing Capacity

Start with a small bounded queue and look at how long producers wait. A consistently full queue can mean the consumer is slower than the producers. A large queue may hide that mismatch for a while, but it cannot fix it.

An unbounded queue removes the wait for capacity, which can be convenient for small, predictable bursts. It also gives a fast producer room to use up memory if the consumer falls behind. That trade-off deserves an explicit decision.

## Ownership of Messages

Sending a Rust value transfers ownership into the channel. The producer cannot keep using that value unless it sent a clone or shared ownership explicitly. This is useful for a worker that should own and mutate a job without coordination.

C# sends a reference for a reference type. If the producer changes the same object after writing it, the reader may observe those changes. Immutable records are a practical way to make the intended contract clear on that side.

A Rust value also needs the appropriate `Send` bounds when it crosses threads in a spawned task. A value confined to a local task has different constraints. Let the compiler point to the value that cannot cross the boundary, then decide whether to own, clone, or confine it.

## Error Propagation

A Rust receiver returning `None` says that senders are gone and buffered items are drained. It does not carry an exception from a failed task. Keep the producer's `JoinHandle` and inspect its result if the consumer must learn whether the producer panicked.

The C# channel can complete with an exception, which readers can observe. Alternatively, both languages can model expected failures as messages. For example, an enum can contain either a completed result or a domain error, while task failure remains a separate concern.

## Further Reading

- [Tokio channels tutorial](https://tokio.rs/tokio/tutorial/channels)
- [Tokio broadcast](https://docs.rs/tokio/latest/tokio/sync/broadcast/)
- [Tokio watch](https://docs.rs/tokio/latest/tokio/sync/watch/)
- [Tokio oneshot](https://docs.rs/tokio/latest/tokio/sync/oneshot/)
- [.NET channels](https://learn.microsoft.com/en-us/dotnet/core/extensions/channels)

## A Watch Channel

A `watch` channel starts with an initial value. Each receiver can wait for a change and then read the latest value.

```rust
use tokio::sync::watch;

let (tx, mut rx) = watch::channel(0_u32);
tx.send(1).unwrap();
rx.changed().await.unwrap();
let current = *rx.borrow_and_update();
assert_eq!(current, 1);
```

Keep the borrow short. The value returned by `borrow_and_update` holds a read lock, so holding it across an `.await` can prevent a sender from making progress. If a receiver needs the value for longer, clone the data it needs and release the borrow first.

`changed()` returns an error once the channel is closed and the current value has already been seen. A receiver can still read the last value after senders drop. This makes `watch` useful for a current configuration, but it does not guarantee that every intermediate update is processed.

## Testing Shutdown

A small test can catch a sender accidentally kept alive. Drop all senders, drain the receiver, and assert that the next receive returns `None`.

```rust
#[tokio::test]
async fn drains_before_closing() {
    let (tx, mut rx) = tokio::sync::mpsc::channel(1);
    tx.send(42).await.unwrap();
    drop(tx);
    assert_eq!(rx.recv().await, Some(42));
    assert_eq!(rx.recv().await, None);
}
```

For a real service, test a failed producer and cancellation too. A test timeout can help catch a hung shutdown, but it should not be used as the mechanism that normally stops the application.

## Shared State: `Mutex<T>` vs `lock`

When channels aren't the right fit and threads must share mutable state, notice how the two type systems differ. A Rust `Mutex<T>` *owns* the value it guards, so the compiler rejects any access to `T` that hasn't acquired the lock. C#'s `lock` (using `System.Threading.Lock` in modern .NET) guards a code block by convention; the compiler cannot stop another method from touching the field outside the `lock`.

<CodeSplitter>
  <template #left>

```rust{3,5-6}
use std::sync::Mutex;

let count = Mutex::new(0_u32);
{
    let mut guard = count.lock().unwrap();
    *guard += 1;
} // lock released when guard drops
```

  </template>
  <template #right>

```csharp{1,4-6}
var gate = new Lock();
var count = 0;

lock (gate) {
  count += 1;
} // lock released at block exit
```

  </template>
</CodeSplitter>

See Microsoft's [Synchronization](https://microsoft.github.io/rust-for-dotnet-devs/latest/threading/synchronization.html) chapter for a deeper look at threading primitives across both runtimes.
