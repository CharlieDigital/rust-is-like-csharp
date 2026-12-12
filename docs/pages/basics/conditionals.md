# Conditionals

Both languages require a Boolean condition: neither treats a number or string as implicitly true. C# uses `if` and `else` as statements, with the ternary `?:` operator when a choice must produce a value. Its `switch` statements and pattern-matching `switch` expressions can test constants, types, and properties.

Rust's `if` and `else` can produce a value directly, so there is no separate ternary operator. Its `match` expression also produces a value and requires exhaustive patterns, making the compiler check that every possible case is covered. When a full `match` would be too much, `if let` handles a selected pattern and `let ... else` handles the nonmatching case with a diverging branch. These forms are particularly useful with Rust's `Option` and `Result` enums.

## If expressions

Both branches return a value.

<CodeSplitter>
  <template #left>

```rust{1}
let age = 20;
let label = if age >= 18 {
    "adult"
} else {
    "minor"
};
```

  </template>
  <template #right>

```csharp{1}
int age = 20;
string label = age >= 18
  ? "adult" : "minor";
```

  </template>
</CodeSplitter>

The final expression in each Rust block has no semicolon.

## Match a value

Match is exhaustive.

<CodeSplitter>
  <template #left>

```rust
let n = 2;
let label = match n {
    1 => "one",
    2 => "two",
    _ => "other",
};
```

  </template>
  <template #right>

```csharp
int n = 2;
string label = n switch {
  1 => "one",
  2 => "two",
  _ => "other"
};
```

  </template>
</CodeSplitter>

The wildcard covers the remaining integers.

## Match an option

A pattern can bind its contents.

<CodeSplitter>
  <template #left>

```rust
let name = Some("Ada");
let greeting = match name {
    Some(n) => n,
    None => "guest",
};
```

  </template>
  <template #right>

```csharp
string? name = "Ada";
string greeting = name switch {
  string n => n,
  null => "guest"
};
```

  </template>
</CodeSplitter>

Rust `Option` has explicit variants. C# uses nullable references here.

## If let

Use this when one pattern matters.

<CodeSplitter>
  <template #left>

```rust
let name = Some("Ada");
if let Some(n) = name {
    println!("{n}");
}
```

  </template>
  <template #right>

```csharp
object name = "Ada";
if (name is string n) {
  Console.WriteLine(n);
}
```

  </template>
</CodeSplitter>

An `else` branch can handle the remaining cases.

## Let else

Leave the current scope if the pattern fails.

<CodeSplitter>
  <template #left>

```rust
fn greet(name: Option<&str>) {
    let Some(name) = name else {
        return;
    };
    println!("Hello {name}");
}
```

  </template>
  <template #right>

```csharp
static void Greet(string? name) {
  if (name is not string value) return;
  Console.WriteLine($"Hello {value}");
}
```

  </template>
</CodeSplitter>

The `else` block must diverge, for example with `return` or `break`.

## Guards

Add a condition after a pattern.

<CodeSplitter>
  <template #left>

```rust
let n = 4;
let label = match n {
    x if x > 0 => "positive",
    _ => "other",
};
```

  </template>
  <template #right>

```csharp
int n = 4;
string label = n switch {
  var x when x > 0 => "positive",
  _ => "other"
};
```

  </template>
</CodeSplitter>

A guard does not count as covering every value of its pattern.

::: tip Idiomatic Rust: model absence explicitly
Use `Option<T>` and match its variants where C# might use `null`. This makes the missing case visible in the type, and the compiler rejects non-exhaustive matches when a new variant is added.
:::

## Run the Example

Run the [conditionals example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b08_conditionals.rs) with `cargo run -p guide-examples --example b08_conditionals`.

