# Comments

Comments explain intent; documentation comments also feed tools.

## Line and block comments

Both languages support familiar comment forms.

<CodeSplitter>
  <template #left>

```rust{1}
// Explain why this choice matters.
let limit = 10;
/* A block comment. */
```

  </template>
  <template #right>

```csharp{1}
// Explain why this choice matters.
int limit = 10;
/* A block comment. */
```

  </template>
</CodeSplitter>

Rust block comments can nest. Keep comments close to the code they explain.

## Document an item

Rust uses Markdown. C# uses XML documentation.

<CodeSplitter>
  <template #left>

```rust
/// Returns a greeting for `name`.
fn greet(name: &str) -> String {
    format!("Hello {name}")
}
```

  </template>
  <template #right>

```csharp
/// <summary>Greets a person.</summary>
static string Greet(string name) {
  return $"Hello {name}";
}
```

  </template>
</CodeSplitter>

Run `cargo doc --open` to build and open Rust API documentation.

## Document a module

An inner doc comment describes its enclosing item.

<CodeSplitter>
  <template #left>

```rust
//! Helpers for greeting people.

/// Returns a greeting.
pub fn greet() -> &'static str {
    "Hello"
}
```

  </template>
  <template #right>

```csharp
/// <summary>Greeting helpers.</summary>
public static class Greetings {
  public static string Greet() => "Hello";
}
```

  </template>
</CodeSplitter>

Put `//!` at the start of a crate or module. C# attaches XML docs to the declaration.

## Test an example

Rust documentation examples can run as tests.

<CodeSplitter>
  <template #left>

```rust
/// Adds one.
///
/// ```
/// assert_eq!(2 + 1, 3);
/// ```
pub fn add_one(n: i32) -> i32 { n + 1 }
```

  </template>
  <template #right>

```csharp
/// <summary>Adds one.</summary>
/// <example>AddOne(2) returns 3.</example>
static int AddOne(int n) => n + 1;
```

  </template>
</CodeSplitter>

Run `cargo test --doc` for library doctests. XML documentation examples are not automatically executed by the C# compiler.

A useful comment explains a decision that is not obvious from the code.

Keep examples short enough to read and complete enough to run.

Documentation tests help catch examples that no longer compile.

Document errors and panics when callers need to account for them.

Update the comment when the behavior changes.

