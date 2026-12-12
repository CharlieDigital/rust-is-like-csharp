# Streams and Generators

C#'s `yield return` produces an `IEnumerable<T>` one item at a time. The compiler builds the state machine that pauses between values and resumes when the caller requests the next item. An async iterator combines `async` and `yield return` to produce an `IAsyncEnumerable<T>`, so each step can wait for asynchronous work.

Rust takes a different route. An `Iterator` can hold its own state and implement `next`, while adapters and `std::iter::from_fn` cover many sequences without a custom type. Both approaches produce values on demand instead of requiring a collection of every result. For asynchronous sequences, `futures::Stream` plays a similar role to an async enumerable.

::: tip Idiomatic Rust: iterators and streams
Stable Rust reserves `yield` but does not provide it as a general generator feature; the language feature has not been stabilized. Use iterator adapters or `from_fn` for synchronous sequences and `async_stream::stream!` for convenient async streams. The `yield` inside that macro is macro input, not a stable generator keyword.
:::

## A Sequence on Demand

An iterator's `next` method returns `Some(item)` while there is work to do and `None` at the end. C# hides the corresponding state machine behind the iterator method.

<CodeSplitter>
  <template #left>

```rust{2-5}
let mut n = 0;
let numbers = std::iter::from_fn(move || {
    n += 1;
    (n <= 3).then_some(n)
});
for number in numbers {
    println!("{number}");
}
```

  </template>
  <template #right>

```csharp{3}
IEnumerable<int> Numbers() {
  for (var n = 1; n <= 3; n++) {
    yield return n;
  }
}
foreach (var number in Numbers()) {
  Console.WriteLine(number);
}
```

  </template>
</CodeSplitter>

The closure owns `n` because of `move`. Each call advances its state. `from_fn` calls the closure again when the iterator is polled; once a closure returns `None`, write it so subsequent calls also return `None` if consumers depend on that behavior.

For this particular example, you can normally write `1..=3`. `from_fn` becomes useful when the next item requires state or an API call that does not already return an iterator.

## Writing an Iterator

A named type is useful when the state or the public API deserves a name. Implement `Iterator` and choose an `Item` type. The caller gets the normal adapters, including `map`, `filter`, and `take`.

```rust
struct Countdown {
    next: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == 0 {
            None
        } else {
            let value = self.next;
            self.next -= 1;
            Some(value)
        }
    }
}

let values: Vec<_> = Countdown { next: 3 }.collect();
assert_eq!(values, [3, 2, 1]);
```

The iterator owns its counter. An iterator can also borrow data, but its lifetime cannot outlive that data. `collect()` drives the entire iterator and stores its results, so it is no longer a streaming operation.

## Async Streams

An async stream can wait for an item without blocking the thread. In Rust the `Stream` trait is commonly used through `futures::StreamExt`. In C#, `IAsyncEnumerable<T>` works with `await foreach`.

<CodeSplitter>
  <template #left>

```rust{1,3-6,7-8}
use futures::StreamExt;

let events = async_stream::stream! {
    yield "started";
    yield "finished";
};
futures::pin_mut!(events);
while let Some(event) = events.next().await {
    println!("{event}");
}
```

  </template>
  <template #right>

```csharp{1-4,6}
async IAsyncEnumerable<string> Events() {
  yield return "started";
  await Task.Yield();
  yield return "finished";
}
await foreach (var item in Events()) {
  Console.WriteLine(item);
}
```

  </template>
</CodeSplitter>

The Rust macro can include `.await` between items. The stream is lazy: making it does not run the body to completion. Polling it drives the body until the next item or completion. The macro's generated stream may not be `Unpin`, so the example pins it before calling `next`.

C# async iterators can also await inside the method. Dispose an async enumerator when stopping early; `await foreach` does this for you. In Rust, dropping a stream drops its state and owned resources. Design cleanup that must itself await with care, since `Drop` cannot await.

## Errors Are Items

Rust often represents a fallible stream as `Stream<Item = Result<T, E>>`. The consumer decides how to handle each error. `async_stream::try_stream!` lets the stream body use `?` and emit successful values with `yield`.

```rust
use futures::{StreamExt, TryStreamExt};

let events = async_stream::try_stream! {
    let text = std::fs::read_to_string("event.txt")?;
    yield text;
};
futures::pin_mut!(events);
while let Some(text) = events.try_next().await? {
    println!("{text}");
}
Ok::<(), std::io::Error>(())
```

This example illustrates error propagation, but `std::fs::read_to_string` is synchronous. For a real async file operation, use the async runtime's file API or move blocking work off the runtime worker thread.

C# async iterators can throw while enumeration is in progress. The caller catches that exception around `await foreach`. In Rust, a `Result` in the item type makes the possibility visible in the signature; it does not force a particular policy for continuing after an error.

## Composition

Rust's synchronous iterators have `chain` for concatenation. Stream extensions offer a similar operation for streams. Neither operation requires a special equivalent of C#'s nested `foreach` and `yield return`.

```rust
let first = ["Ada", "Alan"];
let second = ["Charles"];
let names = first.into_iter().chain(second);
for name in names {
    println!("{name}");
}
```

`map` transforms items, `filter` selects them, and `take` puts a limit on consumption. The work happens as the consumer pulls. Side effects inside an adapter therefore may not happen at all if the consumer stops early.

## Streams and Channels

A channel moves values between tasks. A stream is an interface for asynchronously pulling a sequence. They can work together: a producer sends events to a receiver, and a consumer can adapt that receiver into a stream if stream combinators make the surrounding code easier to read.

Do not add a channel merely to get a stream. A stream built around the original source may have less buffering and a simpler shutdown story. Add a channel when separate tasks, bounded buffering, or explicit backpressure are part of the design.

## Cancellation

Stopping a `while let` loop drops the stream when it goes out of scope. Any state held by the stream is dropped as well. If the stream owns a channel receiver, producers can discover the closure on their next send.

For C#, pass a `CancellationToken` to long-running work and use the async enumeration cancellation support when appropriate. Cancellation only works when the implementation observes the token. The same principle applies in Rust: dropping a future or stream stops polling it, but work already handed to another task needs its own cancellation path.

## Try It

The [runnable example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a03_streams_generators.rs) shows both `from_fn` and an async stream.

```bash
cargo run -p guide-examples --example a03_streams_generators
```

## Reading an Iterator Signature

The associated `Item` type shows what `next` produces. `Iterator<Item = String>` owns each returned string. `Iterator<Item = &str>` instead yields borrowed text, so the source data must live long enough for those references to remain valid.

An `impl Iterator<Item = T>` return type hides the concrete chain of adapters from callers while keeping static dispatch. If a function must return different iterator types from different branches, an enum or a boxed trait object can provide a common return type.

The same distinction exists for streams. A concrete stream type may be awkward to name because async blocks and combinators create anonymous types. Returning `impl Stream<Item = T>` works when every branch has the same concrete type. A boxed stream trades allocation and dynamic dispatch for a simpler common type.

## When to Materialize

A `Vec<T>` is a good choice when the caller needs random access, multiple passes, or a stable snapshot. An iterator is useful when the caller can process items once and wants to stop early. The type describes that choice instead of hiding it in a comment.

The same trade-off applies to `List<T>` and `IEnumerable<T>` in C#. A lazy enumerable may run its query each time it is enumerated. Read the implementation before assuming two passes are cheap or produce the same results.

## Further Reading

- [Rust iterator trait](https://doc.rust-lang.org/std/iter/trait.Iterator.html)
- [async-stream crate](https://docs.rs/async-stream/latest/async_stream/)
- [futures StreamExt](https://docs.rs/futures/latest/futures/stream/trait.StreamExt.html)
- [C# iterator methods](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/statements/yield)

## Stream Lifetimes

A stream may borrow the input it reads. That is fine while the caller consumes it within the input's lifetime. If a spawned task needs to own the stream independently, move owned input into the task or share it with an appropriate ownership type.

```rust
let names = vec!["Ada", "Alan"];
let lengths = names.iter().map(|name| name.len());
assert_eq!(lengths.collect::<Vec<_>>(), [3, 4]);
```

Here the iterator borrows `names`; it does not clone the strings. Returning it from a function that owns and drops `names` would leave dangling references, so Rust rejects that design. Returning an owning iterator is one possible alternative.
