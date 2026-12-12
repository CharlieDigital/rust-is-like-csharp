# Extension Traits and Methods

C# **extension methods** let you add familiar method-call syntax to a type without changing its source. They are handy for types from the standard library or a third-party package. Traditional extensions are static methods with a `this` receiver; callers bring their namespace into scope to use them.

C# 14 introduced [extension blocks](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/extension), which also work in C# 15. An `extension(T)` block can declare methods and properties that appear as instance or static members of the extended type. These are still extensions, not changes to the original type.

::: tip Idiomatic Rust: Use an extension trait
Define a local trait, implement it for the foreign type, and bring that trait into scope at the call site. Rust's orphan rules prevent an implementation when both the trait and the type are foreign, so a local trait supplies the required home. Traits add methods, not C#-style extension properties; use a method for that behavior.
:::

## A first extension trait

Define the trait in your crate, implement it for `str`, and bring the trait into scope where you call it.

<CodeSplitter>
<template #left>

```rust{1}
trait StringExt {
    fn shout(&self) -> String;
}
impl StringExt for str {
    fn shout(&self) -> String {
        self.to_uppercase() + "!"
    }
}
let message = "Ada".shout();
```

</template>
<template #right>

```csharp{1}
static class StringExtensions {
  extension(string text) {
    public string Shout() =>
      text.ToUpperInvariant() + "!";
  }
}
var message = "Ada".Shout();
```

</template>
</CodeSplitter>

::: tip Idiomatic Rust: Use a local trait
A local trait can add methods to a foreign type. Import that trait at the call site so method lookup can find it.
:::

## The orphan rule

Rust restricts where trait implementations can live. This keeps independently written crates from defining conflicting implementations for the same trait and type.

<CodeSplitter>
<template #left>

```rust{1}
struct Email(String);
impl std::fmt::Display for Email {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    )
        -> std::fmt::Result
    {
        f.write_str(&self.0)
    }
}
```

</template>
<template #right>

```csharp{1}
readonly record struct Email(string Value) {
  public override string ToString() => Value;
}
```

</template>
</CodeSplitter>

::: warning Orphan rule
For `impl Trait for Type`, the trait or a type involved must be local, subject to Rust’s coherence rules. You cannot implement a foreign trait for a foreign type such as `Display` for `String`; wrap it in a local newtype instead.
:::

## Bringing a trait into scope

A trait method becomes available through method syntax when the relevant trait is in scope. This is easy to miss when moving code into a new module.

<CodeSplitter>
<template #left>

```rust{1}
use crate::StringExt;
let message = "Ada".shout();
```

</template>
<template #right>

```csharp{1}
using MyApp.Extensions;
var message = "Ada".Shout();
```

</template>
</CodeSplitter>

The import in Rust names the trait, not a static container class. The implementation still belongs to the trait and receiver type.

## Generic extension methods

An extension trait can provide a default method in terms of methods already required by a supertrait.

<CodeSplitter>
<template #left>

```rust{1}
trait CountExt: Iterator + Sized {
    fn count_items(self) -> usize {
        self.count()
    }
}
impl<I: Iterator> CountExt for I {}
let count = [1, 2].into_iter().count_items();
```

</template>
<template #right>

```csharp{1}
static class SequenceExtensions {
  extension<T>(IEnumerable<T> source) {
    public int CountItems() => source.Count();
  }
}
```

</template>
</CodeSplitter>

This blanket implementation applies to all sized iterator types. The method consumes the iterator, just as `count` does.

## Disambiguating a call

Two traits may offer methods with the same name. Fully qualified syntax makes the intended implementation explicit.

<CodeSplitter>
<template #left>

```rust{1}
trait Label { fn label(&self) -> &str; }
struct Person;
impl Label for Person {
    fn label(&self) -> &str { "person" }
}
let label = Label::label(&Person);
```

</template>
<template #right>

```csharp{1}
interface ILabel { string Label(); }
class Person : ILabel {
  public string Label() => "person";
}
var label = ((ILabel)new Person()).Label();
```

</template>
</CodeSplitter>

The explicit Rust call is also useful in generic code when method lookup has multiple candidates.

## Extension blocks in C#

C# extension blocks group extension members by receiver type. They are declared in a non-generic static class; see the [Microsoft guide](https://learn.microsoft.com/en-us/dotnet/csharp/programming-guide/classes-and-structs/extension-methods).

Rust traits can also express bounds on generic functions, which is a different role from adding convenient call syntax. See the [Rust trait documentation](https://doc.rust-lang.org/book/ch10-02-traits.html) and the [runnable example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/i03_extension_traits.rs).

## A newtype with validation

A wrapper can enforce a rule at construction time. Keep its field private if callers must not bypass that rule.

```rust
pub struct Email(String);

impl Email {
    pub fn new(value: String) -> Option<Self> {
        if value.contains('@') {
            Some(Self(value))
        } else {
            None
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
```

This example only checks for an `@`; it is not a complete email validator. Its point is that a local wrapper gives the type a place to own its invariant.

::: tip Idiomatic Rust: Make failure explicit
Return `Result` with a useful error type when callers need to know why validation failed. `Option` is enough when the distinction is unimportant.
:::

## Extension traits and bounds

A generic function can ask for a capability by putting a trait in its bounds. The function can then use that trait’s methods.

```rust
trait Describe {
    fn describe(&self) -> String;
}

fn print_description<T: Describe>(value: &T) {
    println!("{}", value.describe());
}
```

This is closer to a C# interface constraint than to an extension method alone. The trait defines a contract that an implementation must satisfy.

A blanket implementation can make a method available to many types. Keep its bounds narrow enough that it will not block implementations you may need later.

## Method lookup

A method call can involve automatic borrowing and dereferencing. That is why a method implemented for `str` can often be called on a `String`.

```rust
trait StringExt {
    fn bracketed(&self) -> String;
}

impl StringExt for str {
    fn bracketed(&self) -> String {
        format!("[{self}]")
    }
}

let name = String::from("Ada");
assert_eq!(name.bracketed(), "[Ada]");
```

The trait still needs to be in scope in the module that calls the method. If another trait introduces a conflicting method, use fully qualified syntax.

C# extension methods are resolved at compile time too. The available imports and the receiver’s compile-time type affect which extension is selected.

## Receiver choices

Choose a receiver that states what a method needs. `&self` reads a value, `&mut self` can change it, and `self` takes ownership.

```rust
trait Trimmed {
    fn trimmed(&self) -> &str;
}

impl Trimmed for str {
    fn trimmed(&self) -> &str {
        self.trim()
    }
}

let input = String::from(" Ada ");
let result = input.trimmed();
assert_eq!(result, "Ada");
```

The returned slice borrows from `input`. It must not outlive the string that owns those bytes.

A method returning an owned `String` can instead create a value independent of the input. That can require an allocation.
