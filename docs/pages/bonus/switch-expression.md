# Match vs Switch Expression

Rust's `match` is a central control-flow expression: it chooses an arm, can destructure the input, and produces a value. The compiler checks that patterns cover every possible value, which makes matching an enum especially useful when a new variant is added. Guards add conditions to an arm, although a guard alone does not count toward exhaustive coverage.

C# switch expressions also select a value through patterns. Relational, property, list, and positional patterns let an arm describe both the shape and contents of an input. A discard arm can handle remaining cases, but it can also hide a case that deserves an explicit result. Unlike Rust's mandatory exhaustiveness for `match`, C# generally reports a warning for a nonexhaustive switch expression.

::: warning C# 15 preview: unions and closed hierarchies
[C# 15 adds exhaustiveness analysis](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15) for union case types and closed type hierarchies. These features are preview features; check the compiler and language version before using them.
:::

## A Value From Every Arm

<CodeSplitter>
  <template #left>

```rust{1}
enum Vehicle { Car, Suv, Minivan }

let seats = match vehicle {
    Vehicle::Car => 4,
    Vehicle::Suv => 5,
    Vehicle::Minivan => 7,
};
```

  </template>
  <template #right>

```csharp{1}
enum Vehicle { Car, Suv, Minivan }

var seats = vehicle switch {
  Vehicle.Car => 4,
  Vehicle.Suv => 5,
  Vehicle.Minivan => 7,
  _ => throw new ArgumentException()
};
```

  </template>
</CodeSplitter>

The Rust enum is a closed set of variants. Add a variant and the compiler points to matches that need another arm. The example assumes a `vehicle` value is already in scope.

C# enums can contain values that have no named member, such as `(Vehicle)42`. The discard arm handles those values. An incomplete C# switch expression generally produces a compiler warning, and can throw at runtime if no arm matches.

The selected Rust arm evaluates to the value of its expression. All arms must have compatible types. A block can do more work before its final expression:

```rust
let message = match seats {
    0 => "empty",
    _ => {
        println!("Seats: {seats}");
        "ready"
    }
};
```

There is no semicolon after `"ready"`: adding one makes the block return `()` instead of a string slice.

## Ranges, Alternatives, and Guards

<CodeSplitter>
  <template #left>

```rust
let label = match n {
    0 => "zero".to_owned(),
    value @ 1..=5 => format!("small: {value}"),
    6 | 7 => "six or seven".to_owned(),
    value if value > 7 => "large".to_owned(),
    _ => "negative".to_owned(),
};
```

  </template>
  <template #right>

```csharp
var label = n switch {
  0 => "zero",
  >= 1 and <= 5 => $"small: {n}",
  6 or 7 => "six or seven",
  > 7 => "large",
  _ => "negative"
};
```

  </template>
</CodeSplitter>

This is the same sequence used in the runnable Rust example below. Rust's `1..=5` includes both endpoints. `6 | 7` accepts either value. C# uses `or` and relational patterns for this comparison.

`value @ 1..=5` both checks the range and binds the matched value. The binding is useful when an arm needs the value after testing its shape. C# can use the input variable directly here.

A guard adds a condition after a pattern. `value if value > 7` matches only when the condition is true. Guards do not convince Rust's exhaustiveness checker that every remaining number is covered, so the final `_` arm still matters.

## Arm Order Matters

Both languages consider arms in order. Put a broad case before a narrower one and the narrower case cannot be reached. Rust reports unreachable patterns; C# also diagnoses subsumed switch arms.

<CodeSplitter>
<template #left>

```rust
let category = match 3 {
    1..=5 => "small",
    _ => "other",
};
```

</template>
<template #right>

```csharp
var category = 3 switch {
  >= 1 and <= 5 => "small",
  _ => "other"
};
```

</template>
</CodeSplitter>

Use `_` when the remaining values really share behavior. For an enum that you own, spelling out every variant lets the compiler remind you to revisit the match when the enum grows.

## Destructuring Data

Rust enum variants can carry data, so the pattern can extract it and decide what to do in one place:

<CodeSplitter>
<template #left>

```rust
enum Reply {
    Found(String),
    Missing,
}
fn describe(reply: Reply) -> String {
    match reply {
        Reply::Found(name) => name,
        Reply::Missing => "unknown".into(),
    }
}
```

</template>
<template #right>

```csharp
abstract record Reply;
record Found(string Name) : Reply;
record Missing : Reply;
static string Describe(Reply reply) =>
  reply switch {
    Found(var name) => name,
    Missing => "unknown",
    _ => throw new ArgumentException()
  };
```

</template>
</CodeSplitter>

Matching an owned value can move its fields. Match `&reply` when the caller needs to keep it; bindings then borrow the contents. This distinction matters with `String`, even when the printed result looks the same.

C# property patterns and type patterns can extract information from objects too. A class hierarchy is open to new derived types, so a fallback arm remains useful.

## Matching Tuples

Patterns compose. A tuple pattern can inspect two values without nesting a second match:

<CodeSplitter>
<template #left>

```rust
let vehicle = match (passengers, bags) {
    (p, b) if p > 6 && b > 8 => "Minivan",
    (p, b) if p > 4 && b > 4 => "Suv",
    _ => "Car",
};
```

</template>
<template #right>

```csharp
var vehicle = (passengers, bags) switch {
  (> 6, > 8) => "Minivan",
  (> 4, > 4) => "Suv",
  _ => "Car"
};
```

</template>
</CodeSplitter>

The guard can refer to both bindings. The first arm wins when both guards would pass. In C#, a tuple switch can use relational patterns such as `(> 6, > 8)`.

## Run the Example

The [match example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/e01_match_expression.rs) runs the numeric patterns with `0`, `3`, and `8`.

```shell
cargo run -p guide-examples --example e01_match_expression
```

Try `6`, `7`, and a negative number too. The output shows which arm wins for each input.

## Matching Options and Results

`Option` and `Result` are enums, so the same exhaustiveness rules apply to missing values and errors:

<CodeSplitter>
<template #left>

```rust
fn display(name: Option<&str>) -> &str {
    match name {
        Some(value) => value,
        None => "anonymous",
    }
}
```

</template>
<template #right>

```csharp
static string Display(string? name) =>
  name switch {
    string value => value,
    null => "anonymous"
  };
```

</template>
</CodeSplitter>

::: tip Idiomatic Rust: optional values
Rust uses `Option` for a value that may be absent. C# uses a nullable reference here.
:::

This function returns a borrowed string slice. The returned value either borrows from the argument or refers to a string literal. The compiler checks that the borrow remains valid.

For a result, distinguish success and failure explicitly:

```rust
fn label(result: Result<u32, &str>) -> String {
    match result {
        Ok(count) => format!("Count: {count}"),
        Err(message) => format!("Error: {message}"),
    }
}
```

When a function should pass an error to its caller instead of handling it, `?` is often shorter than a match. Use a match when the branches need different local behavior.

## A Note on Fallbacks

A wildcard is useful at an input boundary where arbitrary integers or strings can arrive. It can also hide a newly added enum variant if it appears in an internal match.

Choose the fallback deliberately. Returning a default may be right for display text, while an invalid input might need an error. In C#, a discard arm that throws makes an invalid enum value visible to the caller.

For a Rust enum from another crate marked `#[non_exhaustive]`, downstream matches require a wildcard. The author reserves the ability to add variants without breaking those matches.

The two languages also differ in how patterns bind names. Rust's match can move an owned field, while a C# type pattern binds an object reference. Check ownership before using a Rust value again after matching it.
