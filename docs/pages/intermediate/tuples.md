# Tuples

A tuple groups a fixed number of values, possibly of different types, into one value. Rust tuples use positional, unnamed fields such as `.0` and `.1`, and can be destructured into local bindings. A tuple struct also has positional fields, but gives the type a distinct name. These values are stored inline, often on the stack, without an allocation just for the tuple; their elements can still own heap data.

C# tuples use the struct-based `ValueTuple` types and also support destructuring. Their fields can have names, as in `(string Name, int Age)`, so a method can return a small result whose field names appear to callers and in IDE IntelliSense. The names are carried in metadata for C# tooling, while the underlying fields remain positional.

Use a tuple for a small, short-lived grouping or a return value. In Rust, a named struct often reads better when each field needs a durable name; a tuple struct is useful when a distinct type matters more than field names.

## Creating and accessing

Rust uses numeric fields. C# can give tuple elements names at the point where the tuple type is declared.

<CodeSplitter>
<template #left>

```rust{1}
let candidate = ("Ada", 5);
assert_eq!(candidate.0, "Ada");
assert_eq!(candidate.1, 5);
```

</template>
<template #right>

```csharp{1}
(string Name, int Years) candidate =
  ("Ada", 5);
var name = candidate.Name;
```

</template>
</CodeSplitter>

The tuple type includes the types and order of its elements. Rust tuple fields start at zero.

## Destructuring

A pattern binds each element to a local name. This works in a `let` binding, a function parameter, and a `match` arm.

<CodeSplitter>
<template #left>

```rust{1}
let candidate = ("Ada", 5);
let (name, years) = candidate;
assert_eq!(name, "Ada");
```

</template>
<template #right>

```csharp{1}
var candidate = (Name: "Ada", Years: 5);
var (name, years) = candidate;
```

</template>
</CodeSplitter>

Destructuring an owned tuple moves non-`Copy` fields unless the pattern borrows them. Borrow the tuple when the original values must remain available.

## Returning two values

A tuple is convenient for values that naturally travel together for a short distance.

<CodeSplitter>
<template #left>

```rust{1}
fn dimensions() -> (u32, u32) {
    (640, 480)
}
let (width, height) = dimensions();
```

</template>
<template #right>

```csharp{1}
(int Width, int Height) Dimensions() {
  return (640, 480);
}
var (width, height) = Dimensions();
```

</template>
</CodeSplitter>

The return type tells callers the number and type of results. In Rust, comments or local names carry the meaning of each position.

## Tuple structs

A tuple struct gives the group a distinct type. A single-field tuple struct is often called a newtype.

<CodeSplitter>
<template #left>

```rust{1}
struct Email(String);
let email = Email("ada@example.com".into());
assert_eq!(email.0, "ada@example.com");
```

</template>
<template #right>

```csharp{1}
readonly record struct Email(string Value);
var email = new Email("ada@example.com");
var value = email.Value;
```

</template>
</CodeSplitter>

`Email` and `String` are different types. A function accepting `Email` cannot accidentally receive any arbitrary `String` without an explicit conversion.

## Ignoring a field

Use `_` when a value is not needed. A rest pattern can omit several fields.

<CodeSplitter>
<template #left>

```rust{1}
let point = (10, 20, 30);
let (x, ..) = point;
assert_eq!(x, 10);
```

</template>
<template #right>

```csharp{1}
var point = (X: 10, Y: 20, Z: 30);
var (x, _, _) = point;
```

</template>
</CodeSplitter>

`_` does not bind a variable. If a value is moved into a pattern, the ownership rules still apply to fields that are bound.

## When to name the fields

A tuple such as `(String, u8)` is quick to return, but callers have to remember what each position means. A `Candidate` struct with `name` and `years_of_experience` fields makes that contract clearer.

Rust also has a unit type, `()`, which is a tuple with no elements. Functions with no explicit return type return unit.

Read the [tuple documentation](https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type) and run the [example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/i02_tuples.rs).

## Ownership in patterns

A tuple can hold owned values. Destructuring follows the same move and borrow rules as other Rust patterns.

```rust
let candidate = (String::from("Ada"), 5);

// Borrow the name rather than moving it.
let (ref name, years) = candidate;
println!("{name}: {years}");

// The original name remains available.
assert_eq!(candidate.0, "Ada");
```

The integer is copied because `i32` implements `Copy`. A `String` is not `Copy`, so binding it by value would move it out.

You can instead destructure a reference to the whole tuple. The resulting bindings then borrow its fields.

## Tuple types and aliases

A type alias gives a tuple type a shorter name, but does not create a distinct type.

```rust
type Dimensions = (u32, u32);

fn area(size: Dimensions) -> u32 {
    let (width, height) = size;
    width * height
}

assert_eq!(area((640, 480)), 307_200);
```

Any `(u32, u32)` can be passed as `Dimensions`. Use a struct when swapping width and height would be an easy mistake.

A newtype, by contrast, is distinct from its wrapped value. That distinction can carry validation or domain meaning across an API boundary.

## Tuples as keys

A tuple can be a map key when its fields implement the required equality and hashing traits. This is useful for a compound key without allocating a separate object.

```rust
use std::collections::HashMap;

let mut scores = HashMap::new();
scores.insert(("Ada", "Rust"), 10);
scores.insert(("Alan", "C#"), 9);

assert_eq!(scores.get(&("Ada", "Rust")), Some(&10));
```

The order is part of the key. `("Ada", "Rust")` and `("Rust", "Ada")` are different tuples.

A named struct can also be a key if it implements the relevant traits. Deriving `Hash`, `Eq`, and `PartialEq` is a common choice when its fields support them.

## Matching a tuple

Tuple patterns are useful when a decision depends on more than one value. Each arm describes a combination of fields.

```rust
let experience = 3;
let has_opening = true;

let decision = match (experience, has_opening) {
    (years, true) if years >= 3 => "interview",
    (_, false) => "wait",
    _ => "keep looking",
};

assert_eq!(decision, "interview");
```

A guard can add a condition to a pattern. The final arm covers the remaining combinations.

C# switch expressions can also match tuple patterns. Rust checks that the match covers every possible input.

## A tuple struct with more than one field

A tuple struct can hold multiple fields. Its name distinguishes it from other tuples with the same element types.

```rust
struct Point(i32, i32);

let origin = Point(0, 0);
let Point(x, y) = origin;
assert_eq!((x, y), (0, 0));
```

For a public API, named fields are often easier to discover than numeric positions. A tuple struct works well when the meaning is obvious from the type or when there is only one field.

## Empty and single-element tuples

The empty tuple `()` is the unit value. A single-element tuple needs a trailing comma: `(42,)`.

```rust
let single = (42,);
let grouped = (42);
assert_eq!(single.0, grouped);
```

Without the comma, parentheses only group the expression. The two values above have different types.
