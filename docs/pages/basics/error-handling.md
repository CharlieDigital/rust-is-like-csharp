# Error Handling

Rust and C# take different routes through recoverable failure. Rust puts the possibility of failure in a function's return type with `Result<T, E>`, so callers must handle the result or pass the error along. The `?` operator makes that propagation concise; libraries often use `thiserror` to define error types and `anyhow` to add context in applications. A `panic!` signals a failure outside this ordinary recovery path.

C# uses structured exception handling: code throws an exception, and a matching `catch` can handle it while `finally` runs cleanup. Exception types form a hierarchy rooted in `System.Exception`, but the compiler does not require callers to declare or catch them. C# code can also use a result type for expected domain failures.

::: tip Idiomatic Rust: Recoverable errors
Return `Result` for failures a caller can handle, and use `?` to propagate them. Reserve `panic!` for situations where continuing is inappropriate.
:::

## Return a result

A result holds either a value or an error.

<CodeSplitter>
  <template #left>

```rust{1}
fn parse(s: &str) -> Result<i32,
    std::num::ParseIntError> {
    s.parse()
}
```

  </template>
  <template #right>

```csharp{1}
static int Parse(string s) {
  return int.Parse(s);
}
```

  </template>
</CodeSplitter>

The caller sees `Result` in the signature. C# can throw `FormatException`.

## Inspect failure

Match both outcomes explicitly.

<CodeSplitter>
  <template #left>

```rust
match "42".parse::<i32>() {
    Ok(n) => println!("{n}"),
    Err(e) => eprintln!("{e}"),
}
```

  </template>
  <template #right>

```csharp
try {
  Console.WriteLine(int.Parse("42"));
} catch (FormatException e) {
  Console.Error.WriteLine(e.Message);
}
```

  </template>
</CodeSplitter>

The compiler requires both cases unless a wildcard covers one.

## Propagate with question mark

Use `?` when the caller should decide how to handle failure.

<CodeSplitter>
  <template #left>

```rust
fn read_number() -> Result<i32,
    Box<dyn std::error::Error>> {
    let text =
        std::fs::read_to_string("n.txt")?;
    Ok(text.trim().parse()?)
}
```

  </template>
  <template #right>

```csharp
static int ReadNumber() {
  var text = File.ReadAllText("n.txt");
  return int.Parse(text.Trim());
}
```

  </template>
</CodeSplitter>

`?` returns early on `Err`, converting the error when a suitable `From` implementation exists.

## Add a typed error

A library can offer variants that callers can match.

<CodeSplitter>
  <template #left>

```rust
#[derive(Debug, thiserror::Error)]
enum LookupError {
    #[error("missing user: {0}")]
    Missing(String),
}
```

  </template>
  <template #right>

```csharp
class LookupException(string name)
  : Exception($"Missing user: {name}");
```

  </template>
</CodeSplitter>

`thiserror` derives standard error implementations for your own types.

## Add context

Application code often wants a convenient error chain.

<CodeSplitter>
  <template #left>

```rust
use anyhow::Context;
fn load() -> anyhow::Result<String> {
    std::fs::read_to_string("n.txt")
        .context("reading n.txt")
}
```

  </template>
  <template #right>

```csharp
static string Load() {
  try {
    return File.ReadAllText("n.txt");
  } catch (IOException e) {
    throw new Exception("reading n.txt", e);
  }
}
```

  </template>
</CodeSplitter>

`anyhow` is useful at application boundaries. Prefer typed errors when callers need to distinguish cases.

## Clean up

Rust drops owned values when they leave scope.

<CodeSplitter>
  <template #left>

```rust
{
    let file = std::fs::File::open("n.txt");
    drop(file);
}
```

  </template>
  <template #right>

```csharp
using var file = File.OpenRead("n.txt");
// Dispose runs at the end of the scope.
```

  </template>
</CodeSplitter>

`Drop` supports resource cleanup, including early returns. C# also has `finally` for code that must run after a try block.

::: tip Idiomatic Rust: panic is not an exception
`panic!` signals a bug or an unrecoverable condition; it is not a general replacement for C# exceptions. Use `Result` for expected failures. A panic may unwind or abort, depending on configuration, so do not rely on catching it for ordinary control flow.
:::

## Run the Example

Run the [error handling example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b07_error_handling.rs) with `cargo run -p guide-examples --example b07_error_handling`.

