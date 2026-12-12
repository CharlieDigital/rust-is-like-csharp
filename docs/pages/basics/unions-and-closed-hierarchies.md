# Unions and Closed Hierarchies

Rust's `enum` has been a closed discriminated union since Rust 1.0. Each variant can carry data, and `match` checks that you handle the possibilities. If you already use `Option` and `Result`, you've been using this feature all along.

C# 15 adds [union types and closed hierarchies](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15) to the language. They solve related problems, but the syntax and runtime representation are not identical.

::: warning Preview and SDK compatibility
C# 15 unions and closed hierarchies were preview features in early .NET 11 SDKs. Microsoft's [current C# 15 documentation](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15) describes them as released features. Check the SDK version when using older preview builds.
:::

## Variants with Data

A Rust enum can mix unit, tuple, and struct variants. The variant name is part of the pattern, so you can tell which payload is present.

<CodeSplitter>
  <template #left>

```rust{1-5}
enum Pet {
    Cat(String),
    Dog { name: String },
    Unknown,
}
```

  </template>
  <template #right>

```csharp{1-4}
record Cat(string Name);
record Dog(string Name);
record Unknown;
union Pet(Cat, Dog, Unknown);
```

  </template>
</CodeSplitter>

The Rust `Cat` payload is a `String` directly inside the variant. The C# union lists separate case types. Neither declaration is the same thing as a C-style untagged union.

Construct a Rust variant with its enum name. A unit variant has no payload; a struct variant uses named fields.

```rust
let cat = Pet::Cat(String::from("Puck"));
let dog = Pet::Dog {
    name: String::from("Tomi"),
};
let unknown = Pet::Unknown;
```

A Rust enum value contains one active variant at a time. Its precise memory layout is generally not a stable ABI unless a suitable representation is specified. Do not assume that all enums have the same representation.

## Exhaustive Matching

A `match` expression selects an arm and can return a value. Rust rejects a match that omits a possible variant, unless a wildcard or another pattern covers it.

<CodeSplitter>
  <template #left>

```rust{2-4}
let label = match &pet {
    Pet::Cat(name) => name.as_str(),
    Pet::Dog { name } => name.as_str(),
    Pet::Unknown => "Unknown",
};
```

  </template>
  <template #right>

```csharp{2-4}
var label = pet switch {
  Cat cat => cat.Name,
  Dog dog => dog.Name,
  Unknown => "Unknown"
};
```

  </template>
</CodeSplitter>

Matching `&pet` borrows the payloads, so the original enum remains usable. Matching by value can move a `String` out of its variant. That matters when the value is needed after the match.

C# union switches are checked against the declared case types. See Microsoft's [union type reference](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/builtin-types/union) for the details of null and exhaustiveness.

A wildcard arm is useful when you intentionally want the same behavior for many cases. It also means a newly added variant may silently take that path. If each variant needs a deliberate decision, list them all.

### Guards

A guard adds a condition after a pattern. It does not make an otherwise uncovered variant exhaustive because the condition can be false.

<CodeSplitter>
  <template #left>

```rust{2-3}
match pet {
    Pet::Cat(name) if name == "Puck" => 1,
    Pet::Cat(_) => 2,
    Pet::Dog { .. } => 3,
    Pet::Unknown => 0,
}
```

  </template>
  <template #right>

```csharp{2-3}
var code = pet switch {
  Cat c when c.Name == "Puck" => 1,
  Cat => 2,
  Dog => 3,
  Unknown => 0
};
```

  </template>
</CodeSplitter>

The second `Cat` arm handles cats that fail the guard. Arm order matters: the first matching arm wins.

## `Option<T>`

Rust represents an optional value as `Option<T>`, with `Some(T)` and `None`. The compiler requires you to account for absence before using the inner value.

<CodeSplitter>
  <template #left>

```rust{2-3}
match name {
    Some(value) => println!("{value}"),
    None => println!("No name"),
}
```

  </template>
  <template #right>

```csharp{2-3}
if (name is string value) {
  Console.WriteLine(value);
} else {
  Console.WriteLine("No name");
}
```

  </template>
</CodeSplitter>

A nullable reference in C# is a reference plus a compiler annotation and flow analysis. `Option<T>` is an enum with explicit variants. Some Rust options receive a compact representation through compiler layout optimizations, but that is not a blanket rule for every `T`.

::: tip Idiomatic Rust: Model absence with `Option`
Use `Option<T>` when a value may be absent. Handle `None` with `match`, `if let`, a combinator, or `?` in a function that returns a compatible type.
:::

## `Result<T, E>`

`Result` is another generic enum. `Ok(T)` holds a successful value and `Err(E)` holds an error. The error type is part of the function signature.

<CodeSplitter>
  <template #left>

```rust{2-3}
match text.parse::<u32>() {
    Ok(age) => println!("{age}"),
    Err(error) => eprintln!("{error}"),
}
```

  </template>
  <template #right>

```csharp{2-3}
if (uint.TryParse(text, out var age)) {
  Console.WriteLine(age);
} else {
  Console.Error.WriteLine("Invalid age");
}
```

  </template>
</CodeSplitter>

These APIs differ: Rust's parse error carries details, while this `TryParse` overload reports success with a Boolean. C# also has exception-throwing APIs; Rust's usual path for recoverable failure is a `Result`.

::: tip Idiomatic Rust: Propagate a `Result`
Use `?` to return an error to the caller when the surrounding function returns a compatible `Result`. It is explicit in the return type and does not require an exception handler.
:::

## Methods on an Enum

An enum can have an `impl` block, so common operations live alongside the variants. The implementation can match on `self` and give each variant its own behavior.

<CodeSplitter>
  <template #left>

```rust{2-7}
impl Pet {
    fn name(&self) -> &str {
        match self {
            Self::Cat(name) => name,
            Self::Dog { name } => name,
            Self::Unknown => "Unknown",
        }
    }
}
```

  </template>
  <template #right>

```csharp{2-6}
union Pet(Cat, Dog, Unknown) {
  public string Name => this switch {
    Cat c => c.Name,
    Dog d => d.Name,
    Unknown => "Unknown"
  };
}
```

  </template>
</CodeSplitter>

The Rust method borrows `self` and returns a borrowed string slice. Its return value cannot outlive the borrowed enum when it points into a payload. The string literal for `Unknown` can also be used for that shorter lifetime.

## Closed Hierarchies

C#'s [`closed` modifier](https://learn.microsoft.com/en-us/dotnet/csharp/whats-new/csharp-15) restricts direct subclasses to the declaring assembly. This lets the compiler reason about the known hierarchy. The direct descendants must also obey the language's rules for closing the hierarchy.

<CodeSplitter>
  <template #left>

```rust{1-4}
enum Transport {
    Car { seats: u8 },
    Bicycle,
}
```

  </template>
  <template #right>

```csharp{1-3}
abstract closed class Transport {}
sealed class Car : Transport {}
sealed class Bicycle : Transport {}
```

  </template>
</CodeSplitter>

A Rust enum is one type with variants, not a base class with subclasses. A C# closed hierarchy can still use class inheritance, shared state, and virtual methods. Rust can put shared methods on the enum or delegate to data held in its variants.

::: tip Idiomatic Rust: Prefer an enum for closed cases
Rust has no class inheritance. Use an enum and `match` for a fixed set of alternatives, or a trait when downstream code should provide new implementations.
:::

## Generic Unions

Both languages can express generic cases. In Rust, the standard `Result<T, E>` is already a generic enum. A custom enum can carry different generic types in its variants:

```rust
enum Either<L, R> {
    Left(L),
    Right(R),
}
```

The compiler checks each match against both variants. `Either<String, u32>` and `Either<u32, String>` are different concrete types; their payload types are not interchangeable merely because the variant names match.

## Choosing a Model

Use an enum when the alternatives belong to one crate and callers should handle the complete set. Use a trait when independent code should supply new behavior. A `dyn Trait` value provides dynamic dispatch for a dyn-compatible trait; a generic bound provides static dispatch.

Adding a public enum variant can break exhaustive downstream matches. A library can use `#[non_exhaustive]` when it needs to reserve the ability to add variants, at the cost of requiring downstream code to include a fallback arm.

## Nested Patterns

A variant can contain another enum or a struct. Patterns can inspect those values without a separate nested `match`.

```rust
enum Message {
    ChangeColor { red: u8, green: u8, blue: u8 },
    Quit,
}

fn is_black(message: &Message) -> bool {
    matches!(
        message,
        Message::ChangeColor {
            red: 0,
            green: 0,
            blue: 0
        }
    )
}
```

`matches!` is a compact way to ask whether a pattern matches. It returns a Boolean and does not expose the pattern's bindings outside the macro. Use a regular `match` when you need to work with the captured data.

### Ignoring Fields

`..` ignores fields in a struct variant. `_` ignores an individual value. That distinction helps when a payload has several fields but only one affects the current decision.

```rust
fn is_quit(message: &Message) -> bool {
    match message {
        Message::Quit => true,
        Message::ChangeColor { .. } => false,
    }
}
```

This match lists each variant explicitly, even though it ignores the color fields. Adding a new variant will make the function fail to compile until it is handled.

### `if let` and `let ... else`

For a single interesting case, `if let` removes the extra match arm. The other cases simply continue after the block.

```rust
if let Some(name) = maybe_name {
    println!("Hello, {name}");
}
```

When the rest of a function requires a particular variant, `let ... else` can make the happy path flatter. Its `else` branch must diverge, for example by returning from the function.

```rust
fn greeting(name: Option<&str>) -> String {
    let Some(name) = name else {
        return String::from("Hello, stranger");
    };
    format!("Hello, {name}")
}
```

These forms do not make missing cases impossible. They make the fallback behavior explicit at the point where the variant is checked.

## Transforming Optional Values

`Option` has methods for common transformations. `map` applies a function to `Some` and leaves `None` unchanged.

```rust
let name = Some("Ada");
let length = name.map(str::len);
assert_eq!(length, Some(3));
```

Use `and_then` when the transformation itself returns an `Option`. It avoids an extra layer such as `Option<Option<T>>`.

```rust
let text = Some("31");
let age = text.and_then(|s| s.parse::<u32>().ok());
assert_eq!(age, Some(31));
```

Calling `.ok()` discards the parse error. That is appropriate only when the reason for failure does not matter. Keep the `Result` when a caller needs to distinguish malformed input from missing input.

### Defaults

`unwrap_or` supplies a fallback value. `unwrap_or_else` accepts a closure, so a more expensive fallback can be computed only when necessary.

```rust
let name: Option<&str> = None;
assert_eq!(name.unwrap_or("stranger"), "stranger");

let number: Option<u32> = None;
assert_eq!(number.unwrap_or_else(|| 20 + 22), 42);
```

Neither method changes the original option when it is a `Copy` value, as in these examples. With an owned non-`Copy` payload, consuming the option transfers ownership.

## Handling Errors Deliberately

`Result::map` transforms a success while preserving an error. `map_err` transforms the error instead. Both methods keep failure visible in the type.

```rust
let parsed = "31".parse::<u32>();
let next_year = parsed.map(|age| age + 1);
assert_eq!(next_year.unwrap(), 32);
```

This `unwrap` is acceptable in a small example with a known literal. For external input, return the error or handle it explicitly. `unwrap` panics on `Err`, so it is not a general substitute for error handling.

A function can attach context when mapping errors:

```rust
fn parse_age(text: &str) -> Result<u32, String> {
    text.parse::<u32>()
        .map_err(|error| format!("invalid age: {error}"))
}
```

For library APIs, a dedicated error type often gives callers a more useful way to inspect failure than a formatted string. The choice of error type is part of the public contract.

## Open and Closed Models

The point of an exhaustive enum is that a consumer can reason about every variant in the current definition. That is useful for protocol states, parsing results, and business rules with a known set of cases.

A trait object makes a different tradeoff. It lets a consumer call the trait's methods without knowing every concrete implementation. It does not provide a built-in exhaustive list of all implementors.

A C# interface is also an open contract. A closed hierarchy restricts inheritance according to its rules, while a C# union explicitly lists its case types. Choose based on who needs to extend the model and who needs to inspect all cases.

### Boundaries and Unknown Data

A closed enum models values that have already passed validation. Data arriving from JSON or another external source may contain a tag that the current program does not recognize.

Do not assume the input is valid simply because the internal enum is closed. Parse the external representation and return an error for an unknown tag, or model an explicit unknown case if preserving it is a requirement.

If a protocol evolves, decide whether an old client should reject new cases, preserve them, or use a fallback. That is a protocol decision as well as a type-design decision.

### Names and Payloads

Variant names describe the alternatives, while payload types describe the data available in each alternative. A `Message::Quit` value needs no dummy fields. A `Message::ChangeColor` value carries only the color components that belong to that case.

This representation avoids combinations such as a quit message with an unrelated color field. It does not validate the meaning of the components; constructors or parsing code still need to enforce domain rules.

## Run the Example

Run the [enum example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b13_unions_enums.rs) with `cargo run -p guide-examples --example b13_unions_enums`.
