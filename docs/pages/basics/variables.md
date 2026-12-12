# Variables

Rust and C# both infer local types at compile time, so a declaration often needs no explicit type. Rust uses `let` for an immutable binding and `let mut` when that binding must change. C# locals declared with `var` or an explicit type are normally mutable; `var` still gives the local a fixed static type.

Both languages have `const` for compile-time constants, but a Rust `static` names an allocation with a static lifetime. C# also has `readonly` fields, which can be initialized at runtime and cannot be reassigned afterward. Neither `readonly` nor an immutable binding automatically makes every referenced value immutable.

Rust also permits *shadowing*: a new `let` can reuse a name, even for a value of a different type. C# generally requires a different local name in an overlapping scope. These choices affect how a conversion or a piece of shared state reads, even when the resulting values are the same.

## Inferred types

A Rust `let` binding has a fixed type, just like a C# local declared with `var`. Inference does not make either language dynamically typed.

<CodeSplitter>
  <template #left>

```rust{1}
let count = 3;
// count = 4; // compile error
```

  </template>
  <template #right>

```csharp
var count = 3;
count = 4;
```

  </template>
</CodeSplitter>

Rust rejects reassignment because the binding is immutable, not because inference chose `i32`. In C#, `var` is shorthand for the inferred type.

## Mutable bindings

Add `mut` when a local needs a new value. The declaration shows which locals can change.

<CodeSplitter>
  <template #left>

```rust
let mut count = 3;
count += 1;
println!("{count}");
```

  </template>
  <template #right>

```csharp
var count = 3;
count += 1;
Console.WriteLine(count);
```

  </template>
</CodeSplitter>

`mut` applies to the binding. It does not mean that every value reachable through it has unrestricted mutation; borrowing rules still apply.

## Explicit types

A type annotation follows the name in Rust. C# puts the type before the name.

<CodeSplitter>
  <template #left>

```rust
let count: i32 = 3;
let name: &str = "Ada";
```

  </template>
  <template #right>

```csharp
int count = 3;
string name = "Ada";
```

  </template>
</CodeSplitter>

Annotations are useful at boundaries and when inference needs help. Rust integer literals default to `i32` when context does not select another type.

## Constants

A Rust constant needs a type and a compile-time value. It is not a mutable local, and it can be declared outside a function.

<CodeSplitter>
  <template #left>

```rust
const MAX_RETRIES: u32 = 3;
let attempts = MAX_RETRIES;
```

  </template>
  <template #right>

```csharp
const uint MaxRetries = 3;
var attempts = MaxRetries;
```

  </template>
</CodeSplitter>

Both languages substitute constant values at use sites. Public C# constants can be embedded in consuming assemblies, so changing one may require rebuilding consumers.

## Static values

A Rust `static` denotes a single allocation with static lifetime. A C# `static readonly` field is initialized at runtime and cannot be reassigned after initialization.

<CodeSplitter>
  <template #left>

```rust
static GREETING: &str = "Hello";
println!("{GREETING}");
```

  </template>
  <template #right>

```csharp
static readonly string Greeting = "Hello";
```

  </template>
</CodeSplitter>

A shared Rust `static` must have a `Sync` type. Avoid `static mut` for shared state; use safe synchronization primitives such as `Mutex` or atomics instead. C# `readonly` also does not make a referenced object deeply immutable.

## Shadowing

Rust lets a new `let` shadow a previous binding, even with a different type. This is useful when converting input at the edge.

<CodeSplitter>
  <template #left>

```rust
let count = "42";
let count: u32 = count.parse().unwrap();
```

  </template>
  <template #right>

```csharp
var countText = "42";
var count = uint.Parse(countText);
```

  </template>
</CodeSplitter>

The second Rust binding is a new variable, not an assignment. C# generally prohibits redeclaring a local with the same name in an overlapping local scope.

## Scope

Both languages use blocks to limit local scope. A shadow inside a Rust block ends with that block.

<CodeSplitter>
  <template #left>

```rust
let count = 1;
{
    let count = count + 1;
    println!("{count}");
}
println!("{count}");
```

  </template>
  <template #right>

```csharp
var count = 1;
{
  var next = count + 1;
  Console.WriteLine(next);
}
Console.WriteLine(count);
```

  </template>
</CodeSplitter>

The Rust output is `2` then `1`. The outer binding was never changed.

## Naming

Rust uses `snake_case` for locals and functions, and `SCREAMING_SNAKE_CASE` for constants. C# convention uses `camelCase` for locals and `PascalCase` for public members and constants.

<CodeSplitter>
  <template #left>

```rust
const MAX_ITEMS: usize = 10;
let item_count = 2;
```

  </template>
  <template #right>

```csharp
const int MaxItems = 10;
var itemCount = 2;
```

  </template>
</CodeSplitter>

Type names use `PascalCase` in both languages. Following local conventions makes a port easier for the next reader.

## Runnable example

Run the [Rust example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b01_variables.rs) with `cargo run -p guide-examples --example b01_variables`.
