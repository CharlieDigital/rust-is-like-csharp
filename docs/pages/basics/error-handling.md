# Error Handling

Rust makes recoverable failure part of the return type. C# commonly reports it with exceptions.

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

Use an error type that gives the caller enough information to decide what to do.

The question mark operator returns early on an error. Read it as a control-flow operation, not as a logging operation.

Add context at the boundary where you know what the operation was trying to do.

Do not discard an error unless you have decided that failure is acceptable.

Cleanup normally belongs in an owned value whose destructor releases the resource.

