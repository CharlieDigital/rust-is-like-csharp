# Generics

Generics let you write reusable types and functions while the compiler checks the concrete types involved. Rust constrains type parameters with trait bounds such as `where T: Display + Clone`; C# uses constraints such as `where T : IComparable<T>`. Both approaches catch incompatible operations before the program runs.

Rust generally *monomorphizes* generic code, generating specialized code for the concrete types used. Static dispatch has no runtime dispatch overhead, though specialization can increase binary size. When the concrete type must vary at runtime, a trait object such as `dyn Display` provides dynamic dispatch through a pointer.

C# generics are *reified*: the CLR retains constructed generic type information at runtime. The runtime generally shares generated code for reference type instantiations and specializes it for value types, avoiding the boxing that an `object`-based collection would require.

## Generic Types

Start with a container. Rust's standard library already has `Box<T>`, so this example uses `Holder<T>` instead.

<CodeSplitter>
  <template #left>

```rust{1-3}
struct Holder<T> {
    value: T,
}

let age = Holder { value: 31 };
let name = Holder { value: "Ada" };
```

  </template>
  <template #right>

```csharp{1-3}
class Holder<T>(T value) {
  public T Value { get; } = value;
}

var age = new Holder<int>(31);
var name = new Holder<string>("Ada");
```

  </template>
</CodeSplitter>

Rust infers the type arguments from the fields here. C# requires the type arguments when constructing this generic class. A generic method can often infer them from its arguments.

A Rust `impl` declares its type parameters before naming the type it implements. Those parameters apply to all methods in that block.

```rust
impl<T> Holder<T> {
    fn get(&self) -> &T {
        &self.value
    }
}
```

The returned reference borrows from the holder. It does not copy or move the value out. You can also write an implementation for a particular instantiation, such as `impl Holder<String>`.

## Bounds

A generic function cannot assume that every type can be displayed or cloned. Rust expresses those requirements with *trait bounds*. C# uses `where` constraints for interfaces, base types, constructors, and other restrictions.

<CodeSplitter>
  <template #left>

```rust{3}
use std::fmt::Display;

fn show_twice<T: Display + Clone>(value: T) {
    println!("{} {}", value, value.clone());
}
```

  </template>
  <template #right>

```csharp{2}
static void ShowTwice<T>(T value)
  where T : IFormattable, ICloneable {
  Console.WriteLine($"{value} {value.Clone()}");
}
```

  </template>
</CodeSplitter>

These constraints illustrate the syntax, not identical behavior. `Display` controls Rust's `{}` formatting. C# interpolation can format objects without an `IFormattable` constraint, and `ICloneable.Clone` returns `object`; Rust's `Clone::clone` returns `Self`.

For longer lists of bounds, a Rust `where` clause keeps the signature readable:

```rust
use std::fmt::Display;

fn describe<T>(value: &T) -> String
where
    T: Display + Clone,
{
    format!("{value}")
}
```

Bounds belong on the operation that needs them. If a method only borrows a value, don't require `Clone` just because another method happens to clone it.

## Generic Functions

Rust often infers a generic argument at the call site. When it cannot, specify it with the *turbofish*, `::<T>`.

<CodeSplitter>
  <template #left>

```rust{2-3}
let text = "42";
let age = text.parse::<u32>()?;
let count: u64 = text.parse()?;
```

  </template>
  <template #right>

```csharp{2-3}
var text = "42";
var age = uint.Parse(text);
var count = ulong.Parse(text);
```

  </template>
</CodeSplitter>

`parse` returns a `Result`, so `?` propagates a parse error from a function with a compatible return type. The C# `Parse` methods above throw on invalid input; `TryParse` offers a non-throwing alternative.

::: tip Idiomatic Rust: Return errors explicitly
Use `Result<T, E>` and `?` for recoverable failures. This makes the failure part of the function's return type.
:::

## `impl Trait`

For an argument, `impl Trait` is a concise way to accept a generic type with a bound:

```rust
use std::fmt::Display;

fn greet(name: impl Display) {
    println!("Hello, {name}");
}
```

This is static dispatch, like a named generic parameter. Two `impl Display` arguments may have different concrete types. If they must have the same type, name the parameter instead: `fn pair<T: Display>(a: T, b: T)`.

In return position, `impl Trait` hides one concrete return type from the caller. Each return path must resolve to the same concrete type. For alternatives, consider an enum or a trait object such as `Box<dyn Display>`.

## What Happens at Runtime?

Rust generally *monomorphizes* generic code: the compiler generates specialized code for the concrete types used. This can enable inlining, though many instantiations can increase compile time and binary size. Optimizations and code sharing can affect the final output.

C# generics are reified by the CLR: constructed generic types retain runtime type information. The runtime may share generated code for reference type instantiations and specialize value type instantiations. Reification does not mean every type argument gets a separate native code body.

Rust can also use `dyn Trait` for dynamic dispatch through a trait object. That is a separate choice from a generic bound and requires a dyn-compatible trait.

## Run the Example

The [generic holder example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b15_generics.rs) runs with `cargo run -p guide-examples --example b15_generics`.
