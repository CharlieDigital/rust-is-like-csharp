# Attributes and Macros

Rust and C# both place annotations above declarations: Rust uses `#[...]`, while C# uses `[...]`. The similar syntax can mark a type for serialization, associate a route with a handler, or give a tool information about a declaration. What happens after that annotation is read is quite different.

Rust attributes direct compilation. Compiler directives such as `#[cfg]` select code, `#[derive]` invokes derive macros, and attribute macros can transform annotated items into Rust code. These mechanisms operate at compile time; the attributes do not become general-purpose runtime metadata. Their effects and any code they generate can remain in the binary.

C# attributes are normally stored as assembly metadata that code can inspect at runtime through reflection. ASP.NET Core uses them for routing and other endpoint metadata, System.Text.Json uses them to configure serialization, and EF Core can use them to configure models. An attribute alone does not perform those jobs: a framework or other consumer must interpret it.

Roslyn analyzers and source generators can also inspect attributes during compilation and produce diagnostics or code. That gives C# both compile-time tooling and runtime metadata, while Rust usually expresses runtime behavior through generated implementations, traits, or explicit registration.

## Derive implementations

A derive macro generates implementations for a type. A C# record generates useful members too, but it is a language feature rather than an attribute.

<CodeSplitter>
<template #left>

```rust{1}
#[derive(Debug, Clone, PartialEq)]
struct Candidate {
    name: String,
}
```

</template>
<template #right>

```csharp{1}
public record Candidate(string Name);
```

</template>
</CodeSplitter>

## Serialization names

Serde reads its helper attribute while generating serialization code. System.Text.Json reads its own attribute when it builds serialization behavior.

<CodeSplitter>
<template #left>

```rust{1}
#[derive(serde::Serialize)]
struct Candidate {
    #[serde(rename = "fullName")]
    name: String,
}
```

</template>
<template #right>

```csharp{1}
public record Candidate(
  [property: JsonPropertyName("fullName")]
  string Name
);
```

</template>
</CodeSplitter>

## Conditional compilation

Rust removes code that fails a `cfg` predicate. C# also supports conditional compilation, with a different syntax.

<CodeSplitter>
<template #left>

```rust{1}
#[cfg(target_os = "linux")]
fn platform() -> &'static str {
    "Linux"
}
```

</template>
<template #right>

```csharp{1}
#if LINUX
string Platform() => "Linux";
#endif
```

</template>
</CodeSplitter>

## Routes and generated code

Actix route attributes are procedural macros. ASP.NET Core route attributes contribute metadata interpreted by the framework. The Actix app uses this pattern for its routes.

<CodeSplitter>
<template #left>

```rust{1}
#[get("/health")]
async fn health() -> &'static str {
    "ok"
}
```

</template>
<template #right>

```csharp{1}
[HttpGet("health")]
public string Health() => "ok";
```

</template>
</CodeSplitter>

## Runtime inspection

C# can read attributes through reflection at runtime. Roslyn analyzers and source generators can also inspect declarations during compilation. Rust procedural macros operate on tokens during compilation; Rust has no equivalent general-purpose runtime reflection facility.

::: tip Idiomatic Rust: choose explicit behavior
Use traits, enums, or a registry when code needs runtime behavior. Derive macros can generate implementations while the compiler still checks the types.
:::

Run the companion example with `cargo run -p guide-examples --example i08_attributes`. It derives Serde implementations and checks the JSON field name.

## Derive is code generation

`#[derive(Debug)]` asks a derive macro to implement the `Debug` trait. You can then print the value with `{:?}`. `Clone` and `PartialEq` generate different trait implementations.

A derive works only when its requirements are met. For example, deriving `Clone` for a struct normally requires its fields to implement `Clone` too. Compiler errors point out the missing trait bound.

```rust
#[derive(Debug, Clone, PartialEq)]
struct Position {
    title: String,
}

let position = Position { title: "Engineer".into() };
assert_eq!(position, position.clone());
```

C# records synthesize equality and other members as part of the language. C# attributes can attach information to a class, but attaching one alone does not automatically add arbitrary methods.

## Writing a C# attribute

A custom attribute is a class derived from `Attribute`. `AttributeUsage` specifies where it can appear and whether it can appear more than once.

```csharp
[AttributeUsage(AttributeTargets.Class)]
public sealed class AuditedAttribute : Attribute {
  public string Owner { get; }
  public AuditedAttribute(string owner) {
    Owner = owner;
  }
}

[Audited("Didi Cheng")]
public class CandidateService { }
```

A runtime consumer can call `GetCustomAttributes` to inspect the metadata. The attribute does nothing by itself: the consumer decides what it means. Reflection has runtime cost and may need extra attention in trimmed or native AOT applications.

## Writing a procedural macro

Rust procedural macros are functions in a separate `proc-macro` crate. A derive macro receives tokens for a declaration and returns tokens for additional items. An attribute macro receives its arguments and the annotated item, then returns replacement tokens.

```rust
use proc_macro::TokenStream;

#[proc_macro_derive(MyMarker)]
pub fn my_marker(input: TokenStream) -> TokenStream {
    // Parse the input and generate an implementation.
    let _ = input;
    TokenStream::new()
}
```

This skeleton emits nothing. A useful macro must parse the input, produce valid Rust, and report errors for unsupported input. Libraries such as `syn` and `quote` help with those jobs.

A macro can run arbitrary build-time code, so treat dependencies on procedural macro crates like other build dependencies. Generated code is checked by the compiler, but confusing diagnostics can still make a macro hard to use.

## Conditional compilation in practice

`#[cfg(test)]` includes the annotated module when compiling tests. The companion example puts its serialization test in such a module.

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn arithmetic() {
        assert_eq!(2 + 2, 4);
    }
}
```

`cfg` can also select a target operating system or an opt-in Cargo feature. Code excluded by a predicate is not type-checked in that build, so run CI for the platforms and feature combinations you support.

C# `#if` selects source based on compilation symbols. Unlike a runtime `if`, either language's conditional compilation can remove declarations before the program runs.

## Choosing a mechanism

Use a Rust derive when a trait implementation follows a repeatable pattern. Use a normal function or trait when a reader should be able to follow the behavior without expanding generated code.

In C#, runtime attributes suit metadata consumers such as serializers and frameworks. Roslyn analyzers can report compile-time diagnostics, and source generators can add code during compilation. These mechanisms can work together, but a runtime attribute is not itself a procedural macro.

::: tip Idiomatic Rust: explicit registration
Rust has no general runtime reflection equivalent to C# attributes. For runtime lookup, use an enum, a trait object, or an explicitly constructed registry; a derive macro can generate the registration code when that saves repetition.
:::

The companion example uses Serde's `rename` helper to select the JSON key `yearsOfExperience`. Run it, then run its test with `cargo test -p guide-examples --example i08_attributes`.
