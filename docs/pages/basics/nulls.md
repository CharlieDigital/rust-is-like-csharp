# Option vs Nulls

Rust references cannot be `null`, and safe code cannot dereference a null raw pointer. A function that might not find a value can return `Option<T>`, an enum with `Some(T)` and `None` variants. The compiler requires code to account for absence before accessing the contained value, whether through a `match`, a default, or another `Option` method.

C# has a longer history with `null` references. Nullable reference types add annotations such as `string?` and compiler warnings that track possible null values; they do not introduce a different runtime reference type or prevent every null dereference. For value types, `int?` is shorthand for `Nullable<int>`, a distinct value type that can represent absence.

::: tip Idiomatic Rust: represent absence with `Option`
Return `Option<T>` when a value may be missing, then handle `Some(value)` and `None` explicitly. Use `Result<T, E>` instead when the caller needs a reason for failure.
:::

## Making absence explicit

<CodeSplitter>
  <template #left>

```rust{1-2}
let name: Option<&str> = Some("Ada");
let missing: Option<&str> = None;
assert!(name.is_some());
assert!(missing.is_none());
```

  </template>
  <template #right>

```csharp{1-2}
string? name = "Ada";
string? missing = null;
Console.WriteLine(name is not null);
Console.WriteLine(missing is null);
```

  </template>
</CodeSplitter>

`Option<T>` is an enum with two variants: `Some(T)` and `None`. You cannot accidentally pass an `Option<&str>` where an `&str` is required. You must handle the absent case first.

In C#, `int?` is a `Nullable<int>` value. For reference types, `string?` is a compiler annotation on the same runtime type as `string`. With nullable reference types enabled, the compiler warns about unsafe dereferences; it does not prevent every null from arriving at runtime.

::: tip Idiomatic Rust: Model absence with Option
Use `Option<T>` when a result may be missing. Match its variants or use the methods below instead of inventing a sentinel value like an empty string.
:::

## Matching both cases

<CodeSplitter>
  <template #left>

```rust{2-5}
let name = Some("Ada");
match name {
    Some(value) => println!("{value}"),
    None => println!("Unknown"),
}
```

  </template>
  <template #right>

```csharp
string? name = "Ada";
if (name is not null) {
  Console.WriteLine(name);
} else {
  Console.WriteLine("Unknown");
}
```

  </template>
</CodeSplitter>

Rust checks that the `match` covers both variants. That check matters when the missing case is not exceptional: a lookup can legitimately find no user.

## Defaults

<CodeSplitter>
  <template #left>

```rust{2}
let name: Option<&str> = None;
let display = name.unwrap_or("Unknown");
assert_eq!(display, "Unknown");
```

  </template>
  <template #right>

```csharp{2}
string? name = null;
var display = name ?? "Unknown";
Console.WriteLine(display);
```

  </template>
</CodeSplitter>

`unwrap_or` evaluates its argument eagerly. Use `unwrap_or_else` when computing the fallback is expensive or has side effects. C#'s `??` evaluates the right side only when the left side is null.

`unwrap()` is different: it panics on `None`. Reserve it for cases where failure is truly a bug, or for a small example where the value is visibly present.

## Transforming a value

<CodeSplitter>
  <template #left>

```rust{2}
let name = Some("Ada");
let length = name.map(str::len);
assert_eq!(length, Some(3));
```

  </template>
  <template #right>

```csharp{2}
string? name = "Ada";
int? length = name?.Length;
Console.WriteLine(length);
```

  </template>
</CodeSplitter>

`map` runs the closure only for `Some`. It preserves `None`, so you can transform a possible value without writing a full `match` each time.

If the transformation itself returns an `Option`, use `and_then` to avoid nesting `Option<Option<T>>`. In C#, a chain of `?.` operators can express a similar traversal.

## Returning early

<CodeSplitter>
  <template #left>

```rust{2}
fn first_char(s: &str) -> Option<char> {
    let first = s.chars().next()?;
    Some(first.to_ascii_uppercase())
}
```

  </template>
  <template #right>

```csharp
char? FirstChar(string s) {
  if (s.Length == 0) return null;
  return char.ToUpperInvariant(s[0]);
}
```

  </template>
</CodeSplitter>

The `?` operator returns `None` from this function when the iterator has no first character. When the value is `Some`, it extracts the character and continues. The enclosing function must return a compatible type.

The examples differ for non-ASCII text: Rust's `char` is a Unicode scalar value, while C#'s `char` is a UTF-16 code unit. See [strings](./strings.md) for the details.

## A named early exit

<CodeSplitter>
  <template #left>

```rust{2-4}
let name = Some("Ada");
let Some(value) = name else {
    return;
};
println!("Hello, {value}");
```

  </template>
  <template #right>

```csharp
string? name = "Ada";
if (name is not { } value) {
  return;
}
Console.WriteLine($"Hello, {value}");
```

  </template>
</CodeSplitter>

`let...else` keeps the successful value in the surrounding scope. Its `else` branch must leave the current scope, for example with `return`, `break`, or `continue`.

When only one branch needs work, `if let Some(value) = name` is another useful option. Use `match` when both cases deserve an explicit treatment.

## Borrowing an optional value

<CodeSplitter>
  <template #left>

```rust{2}
let name = Some(String::from("Ada"));
let length = name.as_ref().map(String::len);
println!("{name:?}: {length:?}");
```

  </template>
  <template #right>

```csharp
string? name = "Ada";
int? length = name?.Length;
Console.WriteLine($"{name}: {length}");
```

  </template>
</CodeSplitter>

`map` takes ownership of its receiver. Here `as_ref()` turns `&Option<String>` into `Option<&String>`, so the original `String` is still available afterwards.

That distinction does not arise in the same form with C# reference variables. In Rust, deciding whether to move or borrow the value is part of the API.

## Option is not an error message

A missing value and a failed operation are different things. `Option<T>` tells the caller that a value may not exist; `Result<T, E>` can also explain *why* an operation failed. Read [error handling](./error-handling.md) for that distinction.

You can turn an option into a result with `ok_or` or `ok_or_else` when the absence needs an error. Conversely, `Result::ok()` discards the error and returns an option. Only discard it when the caller really does not need the reason.

## Try it

Run the [Option example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b03_option_nulls.rs) from the repository root:

```sh
cargo run -p guide-examples --example b03_option_nulls
```

Try changing the sample name to `None`. The fallback and early return will take different paths, and the compiler will still require you to account for absence.
