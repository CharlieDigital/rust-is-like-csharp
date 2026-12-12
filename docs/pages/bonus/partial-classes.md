# Partial Classes

C# can split a `partial class` across declarations, often in separate files. The compiler combines those declarations into one type, allowing handwritten members to sit alongside code produced by a Roslyn source generator without editing generated files. Partial methods and partial properties can also separate a declaration from its implementation, subject to their language rules.

Rust needs no special keyword to divide behavior: a type can have multiple `impl Type` blocks, including blocks in different modules or files within the defining crate. That makes it practical to group methods by responsibility or put generated implementations beside handwritten ones. Module visibility still controls which items each block can access, and Rust's coherence rules still apply to trait implementations.

::: tip Idiomatic Rust: split behavior, not fields
Declare a struct and all its fields once, then put related methods in separate `impl` blocks. A procedural macro can generate another implementation without splitting the struct declaration itself.
:::

## One Type Definition

<CodeSplitter>
  <template #left>

```rust{1}
struct Person {
    name: String,
}

impl Person {
    fn new(name: &str) -> Self {
        Self { name: name.into() }
    }
}
```

  </template>
  <template #right>

```csharp{1}
partial class Person {
  private string name;

  public Person(string name) {
    this.name = name;
  }
}
```

  </template>
</CodeSplitter>

The C# declaration must use `partial` on each piece. All pieces belong to the same type in the same compilation; they share private members.

Rust has a single definition for `Person`. Adding another `struct Person` does not contribute fields to it. The constructor above initializes the complete value.

## Separate Behavior

<CodeSplitter>
  <template #left>

```rust
mod greeting {
    use super::Person;

    impl Person {
        pub fn greet(&self) {
            println!("Hello, {}", self.name);
        }
    }
}
```

  </template>
  <template #right>

```csharp
partial class Person {
  public void Greet() {
    Console.WriteLine($"Hello, {name}");
  }
}
```

  </template>
</CodeSplitter>

This Rust module is a child of the module defining `Person`, so it can access the private field. Rust privacy is module-based; moving an `impl` elsewhere may require a visibility change or an accessor.

The two `impl` blocks still describe one type. There is no runtime registration step and no second object. In C#, the compiler combines the partial declarations before producing the assembly.

An inherent `impl Person` must be in the crate that defines `Person`. You cannot add inherent methods to someone else's type in your crate. Use a local extension trait or a wrapper type instead.

For trait implementations, the orphan rules also restrict which combinations of trait and type a crate can implement. A local trait or local type is generally needed, with additional restrictions for generic implementations. See the [Rust reference on coherence](https://doc.rust-lang.org/reference/items/implementations.html#trait-implementation-coherence).

## Generated Code

C# source generators can emit a partial declaration that shares a type with handwritten code. For example, a JSON serialization context can be declared by hand while the generator supplies its implementation.

```csharp
using System.Text.Json.Serialization;

record Car(int Seats);

[JsonSerializable(typeof(Car))]
partial class CarContext : JsonSerializerContext;
```

Rust procedural macros can generate items or implementations during compilation. A derive macro receives a type definition and can emit implementations for that type. It does not merge separately declared struct fields.

```rust
#[derive(Debug, Clone)]
struct Car {
    seats: u8,
}
```

Here the derive macros generate trait implementations. They do not change the field list. Consult a macro's documentation to see what it generates and what bounds it requires.

## Including Source

Rust's `include!` inserts parsed source at the invocation site. It can be useful for generated items in a build output directory:

```rust
include!(concat!(env!("OUT_DIR"), "/generated.rs"));
```

A build script must create that file before compilation. Keep generated output in `OUT_DIR` and put handwritten behavior in ordinary modules or `impl` blocks. `include!` is not a partial struct feature; the included source still has to form valid Rust syntax.

## Partial Methods and Alternatives

C# partial members can separate a declaration from its implementation. Their rules depend on the member signature; see [partial members](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/keywords/partial-member).

For an optional behavior in Rust, consider an `Option` containing a callback, or a trait implemented by a collaborator. Pick a trait when callers should supply different implementations. Use an ordinary private method when the behavior belongs to the type and has only one implementation.

A trait implementation is not a partial method declaration: it must satisfy the trait's required items. A default trait method can provide shared behavior, but its visibility and dispatch follow trait rules.

## Run the Example

The [multiple impls example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/e02_multiple_impls.rs) declares `Person` once and adds `greet` from a child module.

```shell
cargo run -p guide-examples --example e02_multiple_impls
```

Try moving the greeting module into its own file while keeping it a child module. The type stays in the same crate, and the `impl` continues to belong to that type.

## Where Should Methods Live?

Group methods by responsibility when a type has enough behavior to justify multiple modules. Keep the definition and its invariants easy to find; splitting every method into its own file makes ordinary navigation harder.

A child module can see private items in its parent, as the example demonstrates. Public methods in an `impl` still depend on the visibility of the containing type and module. Use `pub(crate)` when code should be available inside the crate without becoming public API.
