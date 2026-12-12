# Enums

Rust `enum`s are algebraic data types: each value is one of a fixed set of variants, and each variant can carry its own data. Variants can represent a simple status, a message with text, or an error with details. Methods can be defined on the enum, and `match` checks that code handles every possible variant.

A traditional C# `enum` is a distinct integral type with named constants. It is useful for statuses and bit flags, but its members cannot carry different payloads, and a cast can produce a value with no named member. C# record hierarchies can model data-bearing alternatives; ordinary hierarchies do not give the same exhaustiveness guarantees as a Rust enum.

The dedicated [unions and closed hierarchies page](./unions-and-closed-hierarchies.md) covers C# alternatives, including preview features. For Rust, `Option<T>` and `Result<T, E>` show how often enums appear in everyday APIs.

## Integer-like enums

A fieldless Rust enum can assign explicit discriminants. `repr(u32)` fixes its underlying representation for cases where that matters.

<CodeSplitter>
  <template #left>

```rust{1}
#[repr(u32)]
enum Status {
    Queued = 1,
    Done = 2,
}
let code = Status::Done as u32;
```

  </template>
  <template #right>

```csharp
enum Status : uint {
  Queued = 1,
  Done = 2
}
var code = (uint)Status.Done;
```

  </template>
</CodeSplitter>

Rust variants use `PascalCase`, as do C# enum members. Explicit representation alone does not make arbitrary integers valid Rust enum values.

## Validating values

C# allows a cast from an integer even if no member has that value. Rust must validate untrusted integers before constructing a variant.

<CodeSplitter>
  <template #left>

```rust
fn status(code: u32) -> Option<Status> {
    match code {
        1 => Some(Status::Queued),
        2 => Some(Status::Done),
        _ => None,
    }
}
```

  </template>
  <template #right>

```csharp
var status = (Status)99;
var valid = Enum.IsDefined(status);
```

  </template>
</CodeSplitter>

Never transmute untrusted integers into a Rust enum. An invalid discriminant violates Rust validity rules; an explicit match handles unknown values safely.

## Variants with data

Each Rust variant can carry a different shape of data. A `match` can unpack it and the compiler checks that every case is covered.

<CodeSplitter>
  <template #left>

```rust
enum Message {
    Quit,
    Text(String),
    Move { x: i32, y: i32 },
}
let msg = Message::Text("Hi".into());
```

  </template>
  <template #right>

```csharp
abstract record Message;
record Quit : Message;
record Text(string Value) : Message;
record Move(int X, int Y) : Message;
```

  </template>
</CodeSplitter>

A C# class hierarchy can represent these cases, but an ordinary hierarchy is not inherently closed. Rust enums express the complete set directly.

## Matching

Match on the variant and bind the data you need. Rust requires exhaustive matching, including when new variants are added.

<CodeSplitter>
  <template #left>

```rust
let description = match msg {
    Message::Quit => "quit".to_owned(),
    Message::Text(text) => text,
    Message::Move { x, y } => {
        format!("{x}, {y}")
    }
};
```

  </template>
  <template #right>

```csharp
var description = msg switch {
  Quit => "quit",
  Text t => t.Value,
  Move m => $"{m.X}, {m.Y}",
  _ => throw new InvalidOperationException()
};
```

  </template>
</CodeSplitter>

This Rust match consumes `msg`. Match on `&msg` to borrow its contents instead.

## Flags

C# uses `[Flags]` with bitwise operators for independent choices. A Rust enum represents one variant at a time, so use a bitflags type for combinations.

<CodeSplitter>
  <template #left>

```rust
const READ: u8 = 1;
const WRITE: u8 = 2;
let access = READ | WRITE;
let can_read = access & READ != 0;
```

  </template>
  <template #right>

```csharp
[Flags]
enum Access {
  Read = 1,
  Write = 2
}
var access = Access.Read | Access.Write;
```

  </template>
</CodeSplitter>

A crate such as `bitflags` supplies a named type and operations for larger flag sets. `[Flags]` describes the intended use in C#; it does not itself prevent invalid combinations.

## Options and results

Rust uses algebraic enums throughout its standard library. `Option<T>` represents a value that may be absent, and `Result<T, E>` represents success or failure.

<CodeSplitter>
  <template #left>

```rust
let found: Option<i32> = Some(42);
let value = found.unwrap_or(0);
```

  </template>
  <template #right>

```csharp
int? found = 42;
int value = found ?? 0;
```

  </template>
</CodeSplitter>

::: tip Idiomatic Rust: model absence explicitly
Use `Option<T>` instead of a null reference. Match on `Some(value)` and `None`, or use methods such as `unwrap_or` when a default is appropriate.
:::

## C# union preview

C# is exploring union types as another way to model alternatives. See the official [union documentation](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/union).

<CodeSplitter>
  <template #left>

```rust
enum Outcome {
    Success(u32),
    Failure(String),
}
```

  </template>
  <template #right>

```csharp
// A record hierarchy works today.
abstract record Outcome;
record Success(uint Value) : Outcome;
record Failure(string Error) : Outcome;
```

  </template>
</CodeSplitter>

::: warning C# 15 union preview
The C# `union` feature is in preview and its syntax and behavior may change. Check the linked Microsoft documentation and your compiler version before relying on it.
:::

## Runnable example

Run the [Rust example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b05_enums.rs) with `cargo run -p guide-examples --example b05_enums`.
