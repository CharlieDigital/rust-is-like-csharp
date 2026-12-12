# async/await

Rust and C# both let us suspend work while an operation waits. Their starting points differ: a Rust future needs to be polled; calling a typical C# async method starts it immediately.

## A future is lazy

Calling an `async fn` creates a future. Nothing in its body runs until an executor polls it, usually because we `.await` it. C# runs an async method synchronously until its first incomplete await.

<CodeSplitter>
  <template #left>

```rust{1}
async fn greet() -> String {
    "Hello, Ada".to_owned()
}
let future = greet();
let greeting = future.await;
```

  </template>
  <template #right>

```csharp{1}
async Task<string> Greet() {
  await Task.Yield();
  return "Hello, Ada";
}
Task<string> task = Greet();
string greeting = await task;
```

  </template>
</CodeSplitter>

## Run an executor

The standard library defines `Future`, but does not ship a general async runtime. Tokio supplies a scheduler, timers, and async I/O. Add Tokio with the features your application needs.

<CodeSplitter>
  <template #left>

```rust{1}
#[tokio::main]
async fn main() {
    let name = greet().await;
    println!("{name}");
}
```

  </template>
  <template #right>

```csharp{1}
static async Task Main() {
  var name = await Greet();
  Console.WriteLine(name);
}
```

  </template>
</CodeSplitter>

## Wait for several operations

`join!` polls futures concurrently on the current task. They can overlap while waiting, but blocking work still blocks that task. `Task.WhenAll` waits for all supplied tasks.

<CodeSplitter>
  <template #left>

```rust{1-4}
let (ada, alan) = tokio::join!(
    greet("Ada"),
    greet("Alan"),
);
```

  </template>
  <template #right>

```csharp{1-4}
var names = await Task.WhenAll(
  Greet("Ada"),
  Greet("Alan")
);
```

  </template>
</CodeSplitter>

## Stop on an error

`try_join!` returns on the first error and drops the other futures. `Task.WhenAll` completes after all its tasks complete, including when some fault. Handle partial effects in either design.

<CodeSplitter>
  <template #left>

```rust{1-4}
let (a, b) = tokio::try_join!(
    fetch("Ada"),
    fetch("Alan"),
)?;
```

  </template>
  <template #right>

```csharp{1-4}
var results = await Task.WhenAll(
  Fetch("Ada"),
  Fetch("Alan")
);
```

  </template>
</CodeSplitter>

## Choose a ready branch

`select!` polls branches and runs one ready branch. It drops the other branch futures when it returns. `Task.WhenAny` returns the first completed task; the other tasks keep running unless separately cancelled.

<CodeSplitter>
  <template #left>

```rust{1-4}
tokio::select! {
    name = receive() => println!("{name}"),
    _ = timeout() => println!("timeout"),
}
```

  </template>
  <template #right>

```csharp{1-3}
var winner = await Task.WhenAny(
  receiveTask, timeoutTask
);
await winner;
```

  </template>
</CodeSplitter>

## Spawn a task

`tokio::spawn` schedules independent work. On the multi-thread runtime its future and output must be `Send + 'static`: the task may move between threads and cannot borrow a short-lived stack value. Move owned data into it.

<CodeSplitter>
  <template #left>

```rust{2-4}
let name = String::from("Ada");
let handle = tokio::spawn(async move {
    greet(&name).await
});
let greeting = handle.await?;
```

  </template>
  <template #right>

```csharp{2-4}
var name = "Ada";
Task<string> task = Task.Run(
  () => Greet(name)
);
var greeting = await task;
```

  </template>
</CodeSplitter>

A join handle reports a task panic or cancellation as a `JoinError`. Dropping the handle detaches the task; use `abort` when cancellation is intended. A spawned task that returns `Result` has both a join error and an operation error to handle.

::: tip Idiomatic Rust: locks and cancellation
Keep a synchronous mutex guard in a short scope before `.await`. Holding it while suspended can block other work or make a spawned future fail the `Send` bound. Use an async mutex when a guard really must span an await, and review contention.

Dropping a future cancels its remaining work, not effects already performed. In a `select!` loop, check each operation’s cancellation-safety documentation: a partially completed write, for example, may need explicit progress tracking.
:::

## Task and ValueTask

C# `Task<T>` represents an operation and can be awaited multiple times. `ValueTask<T>` can avoid allocations in some paths, but callers must follow its consumption rules. A Rust future is typically consumed by awaiting it; it is not a reusable task handle.

Avoid wrapping synchronous CPU work in an async function and expecting parallel execution. Tokio provides `spawn_blocking` for blocking work; bound the amount of work you submit.

::: warning Runtime Async availability
Earlier .NET 11 previews treated Runtime Async as a preview feature. [Microsoft’s current .NET 11 runtime documentation](https://learn.microsoft.com/en-us/dotnet/core/whats-new/dotnet-11/runtime) says `net11.0` no longer needs `EnablePreviewFeatures` for it; check the documentation for your SDK and opt-in settings.
:::

## Run the example

The example demonstrates lazy execution, joining operations, selecting a branch, and spawning owned data.

```shell
cargo run -p guide-examples --example b16_async_await
```

