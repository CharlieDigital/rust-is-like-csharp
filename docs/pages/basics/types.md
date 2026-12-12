# Types

Rust's primitive types make representation explicit: `i32` and `u64` have fixed integer widths, `f64` is a floating-point type, and `usize` has the target pointer width. Values have value semantics and are stored inline by default; a local value may live on the stack, but its location depends on how it is used. Rust checks types at compile time and generally does not retain CLR-style runtime metadata for reflection.

C# runs on the CLR and distinguishes value types, including `int` and custom `struct`s, from reference types such as `class` instances. A value can also live inside a heap object or be boxed, so its type alone does not dictate its location. For financial calculations, C# `decimal` offers base-10 arithmetic; Rust needs a library or a scaled integer for comparable work.

C# retains runtime type metadata and provides `object` for values of any type and `dynamic` for operations resolved at runtime. Rust instead usually expresses shared behavior through generics or traits.

::: tip Idiomatic Rust: use traits for shared behavior
Define a trait and accept `impl Trait` when an API needs behavior from different types.
:::

## Integers

Rust spells the width in the name: `i32` is signed and `u64` is unsigned. C# `int` is signed 32-bit and `ulong` is unsigned 64-bit.

<CodeSplitter>
  <template #left>

```rust{1}
let age: i32 = 36;
let id: u64 = 42;
let size: usize = 3;
```

  </template>
  <template #right>

```csharp
int age = 36;
ulong id = 42;
int size = 3;
```

  </template>
</CodeSplitter>

`usize` has the target pointer width and is used for indexing and collection lengths. Do not assume it is always 64 bits or use it as a fixed-width wire format.

## Overflow

Rust integer arithmetic can overflow. Debug builds normally check arithmetic overflow; optimized builds normally wrap unless overflow checks are enabled.

<CodeSplitter>
  <template #left>

```rust
let max = u8::MAX;
assert_eq!(max.checked_add(1), None);
assert_eq!(max.wrapping_add(1), 0);
```

  </template>
  <template #right>

```csharp
byte max = byte.MaxValue;
int next = max + 1;
// checked((byte)next) throws
```

  </template>
</CodeSplitter>

Use explicit `checked_add`, `wrapping_add`, or `saturating_add` to express the intended behavior. C# has `checked` and `unchecked` contexts; smaller integer operands are promoted to `int`.

## Floating point and decimal

Rust defaults floating-point literals to `f64`, like C# `double`. Binary floating point cannot exactly represent many decimal fractions.

<CodeSplitter>
  <template #left>

```rust
let total: f64 = 0.1 + 0.2;
println!("{total}");
```

  </template>
  <template #right>

```csharp
double total = 0.1 + 0.2;
decimal money = 0.1m + 0.2m;
```

  </template>
</CodeSplitter>

C# `decimal` is a base-10 type suited to many financial calculations. Rust has no built-in decimal equivalent; use a decimal library or a carefully chosen scaled integer and define rounding rules.

## Boolean and character

Both languages have `bool`, and neither implicitly converts integers to booleans. Rust `char` is a Unicode scalar value; C# `char` is one UTF-16 code unit.

<CodeSplitter>
  <template #left>

```rust
let ready: bool = true;
let letter: char = 'é';
```

  </template>
  <template #right>

```csharp
bool ready = true;
char letter = 'é';
```

  </template>
</CodeSplitter>

A Rust `char` occupies four bytes. A supplementary Unicode character fits in one Rust `char`, but needs a surrogate pair in a C# string.

## Strings and ownership

Rust has owned `String` and borrowed `&str`. C# `string` is an immutable reference type; its variable holds a reference to a string object.

<CodeSplitter>
  <template #left>

```rust
let owned = String::from("Ada");
let borrowed: &str = &owned;
```

  </template>
  <template #right>

```csharp
string name = "Ada";
string alias = name;
```

  </template>
</CodeSplitter>

A Rust borrow cannot outlive its owner. Rust `String` can grow when its binding is mutable; see [Strings](./strings.md).

## Value and reference types

C# distinguishes value types such as structs from reference types such as classes. Rust values can live inline or behind references and owning pointers; the type and operation determine whether a value is copied or moved.

<CodeSplitter>
  <template #left>

```rust
let first = String::from("Ada");
let second = first;
// first was moved
```

  </template>
  <template #right>

```csharp
var first = "Ada";
var second = first;
// both refer to the same string
```

  </template>
</CodeSplitter>

Rust types implementing `Copy`, such as `i32`, are copied implicitly. `String` is not `Copy`; use `clone()` when an independent copy is needed.

## Newtypes

A one-field tuple struct gives an existing representation a distinct Rust type. A C# `record struct` can serve a similar purpose.

<CodeSplitter>
  <template #left>

```rust
struct UserId(u64);
let id = UserId(42);
println!("{}", id.0);
```

  </template>
  <template #right>

```csharp
readonly record struct UserId(ulong Value);
// var id = new UserId(42);
```

  </template>
</CodeSplitter>

A `UserId` cannot accidentally be passed where a plain `u64` is required. Unlike a type alias, it creates a separate type and can have its own methods and trait implementations.

## Runnable example

Run the [Rust example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b02_types.rs) with `cargo run -p guide-examples --example b02_types`.
