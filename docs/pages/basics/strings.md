# Strings

Rust stores text as UTF-8 and separates an owned, growable `String` from a borrowed string slice, `&str`. A slice can refer to all or part of a string without taking ownership. Since UTF-8 code points can occupy different numbers of bytes, Rust does not allow direct integer indexing into a string; choose byte, character, or slice operations according to the task.

C# `string` is an immutable reference type whose text is stored as UTF-16 code units on the managed heap. Indexing returns a `char`, one code unit, which is not necessarily a complete Unicode character. `ReadOnlySpan<char>` can view a range of text without allocating a new string, while a `"..."u8` literal supplies UTF-8 bytes when an API needs that encoding.

Lengths and positions therefore need care when text crosses a language or API boundary. Neither a UTF-8 byte nor a UTF-16 code unit necessarily corresponds to a character a reader sees.

## Owned and borrowed

A string literal has type `&str`. Use `String` when you need an owned, growable buffer.

<CodeSplitter>
  <template #left>

```rust{1}
let literal: &str = "Ada";
let mut name = String::from(literal);
name.push_str(" Lovelace");
```

  </template>
  <template #right>

```csharp
string literal = "Ada";
string name = literal;
name += " Lovelace";
```

  </template>
</CodeSplitter>

Appending to a Rust `String` changes its buffer. C# concatenation creates a new string; for repeated edits, consider `StringBuilder`.

## Accepting text

A function accepting `&str` can borrow a literal or a `String`. It does not need to take ownership just to read text.

<CodeSplitter>
  <template #left>

```rust
fn greet(name: &str) {
    println!("Hello, {name}!");
}
let name = String::from("Ada");
greet(&name);
```

  </template>
  <template #right>

```csharp
void Greet(string name) {
  Console.WriteLine($"Hello, {name}!");
}
var name = "Ada";
Greet(name);
```

  </template>
</CodeSplitter>

Rust checks that the borrowed text remains valid for the call. C# passes a reference to the immutable string object.

## Formatting

`format!` creates an owned `String`; `println!` writes formatted output. C# uses interpolated strings with `$`.

<CodeSplitter>
  <template #left>

```rust
let name = "Ada";
let message = format!("Hello, {name}!");
```

  </template>
  <template #right>

```csharp
var name = "Ada";
var message = $"Hello, {name}!";
```

  </template>
</CodeSplitter>

Format specifiers support alignment and precision in both languages. Check culture requirements when formatting numbers for users or protocols.

## Raw literals

Rust raw strings use `r` and matching hash marks. C# raw literals use three or more double quotes.

<CodeSplitter>
  <template #left>

```rust
let json = r#"{"name":"Ada"}"#;
```

  </template>
  <template #right>

```csharp
var json = """{"name":"Ada"}""";
```

  </template>
</CodeSplitter>

Add more Rust hash marks if the contents contain the closing quote-and-hash sequence. Raw literals do not interpret backslash escapes.

## Length and characters

Rust `len()` counts UTF-8 bytes; C# `Length` counts UTF-16 code units. Neither is necessarily the number of characters a person sees.

<CodeSplitter>
  <template #left>

```rust
let text = "é👋";
assert_eq!(text.len(), 6);
assert_eq!(text.chars().count(), 2);
```

  </template>
  <template #right>

```csharp
var text = "é👋";
Console.WriteLine(text.Length); // 3
```

  </template>
</CodeSplitter>

Rust `chars()` yields Unicode scalar values. C# `EnumerateRunes()` provides scalar values. Combining marks and emoji sequences can still contain multiple scalars per visible grapheme.

## Indexing and slices

C# indexing returns a UTF-16 code unit. Rust refuses integer indexing on strings because a byte offset is not necessarily a character boundary.

<CodeSplitter>
  <template #left>

```rust
let text = "éclair";
let first = text.chars().next();
assert_eq!(first, Some('é'));
```

  </template>
  <template #right>

```csharp
var text = "éclair";
char first = text[0];
```

  </template>
</CodeSplitter>

::: tip Idiomatic Rust: iterate over characters
`text[0]` does not compile for `str`. Use `chars()` for Unicode scalar values, `bytes()` for bytes, or a grapheme library for user-perceived characters. A byte-range slice must land on UTF-8 boundaries; use `get` to handle invalid ranges without a panic.
:::

## Zero-Allocation Slices: `&str` vs `ReadOnlySpan<char>`

In Rust, `&str` is already a zero-allocation borrowed slice (pointer plus byte length). In C#, `string.Substring(...)` and `string.Split(...)` allocate new heap strings -- on hot paths, use [`ReadOnlySpan<char>`](https://learn.microsoft.com/en-us/dotnet/api/system.readonlyspan-1) instead to slice, trim, and split in place without allocating.

<CodeSplitter>
  <template #left>

```rust{2-4,6-8}
let full = "  Ada,Lovelace  ";
let trimmed: &str = full.trim();
let first: &str = &trimmed[..3];
assert_eq!(first, "Ada");

for part in trimmed.split(',') {
    println!("{part}");
}
```

  </template>
  <template #right>

```csharp{2-5,7-9}
var full = "  Ada,Lovelace  ";
ReadOnlySpan<char> trimmed =
  full.AsSpan().Trim();
ReadOnlySpan<char> first = trimmed[..3];
// first.SequenceEqual("Ada"), zero allocs

foreach (var r in trimmed.Split(',')) {
  Console.WriteLine(trimmed[r].ToString());
}
```

  </template>
</CodeSplitter>

::: info `ref struct` borrowing and UTF-8 `u8` spans
`ReadOnlySpan<T>` is a `ref struct`, so the C# compiler enforces stack-only lifetimes: it cannot be boxed, stored as a field on a normal class, or kept across an `await`. When a slice must cross `async` boundaries, use `ReadOnlyMemory<char>` (analogous to `Bytes` or `Arc<str>` in Rust). For protocol and JSON hot paths, C# also supports UTF-8 byte spans directly via `"Ada"u8` (`ReadOnlySpan<byte>`).
:::

## Common operations

Most ordinary text operations have counterparts in both languages. Rust returns iterators for many operations, so collect only when you need a collection.

<CodeSplitter>
  <template #left>

```rust
let pets = ["Tomi", "Puck"];
let joined = pets.join(", ");
let trimmed = " Ada ".trim();
```

  </template>
  <template #right>

```csharp
string[] pets = ["Tomi", "Puck"];
var joined = string.Join(", ", pets);
var trimmed = " Ada ".Trim();
```

  </template>
</CodeSplitter>

`trim` borrows a slice of the original Rust text. Case conversion can allocate and may require locale-specific handling beyond basic Unicode casing.

## Runnable example

Run the [Rust example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b04_strings.rs) with `cargo run -p guide-examples --example b04_strings`.
