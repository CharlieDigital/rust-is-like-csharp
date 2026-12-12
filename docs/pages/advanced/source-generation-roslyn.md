# Proc Macros vs Roslyn Source Generators

Code generation can replace repetitive implementations with code produced during a build. It is useful for serializers, mappings, and APIs that follow a convention: change the declaration, rebuild, and the generated implementation follows. Rust and C# both support this workflow, but their generators see different information.

Rust procedural macros receive and return `TokenStream` syntax. Derive macros generate implementations for a type, attribute macros transform annotated items, and function-like macros accept their own input syntax. A macro can parse those tokens, but it does not get the compiler's semantic type information or a resolved model of the entire program.

C# Roslyn incremental source generators work with a compilation and can inspect symbols and semantic type information across it. They add source files to the compilation and can cache intermediate results between runs. That broader view makes it possible to generate code based on resolved types, while Rust commonly expresses the same contract through traits and explicit macro input.

## Deriving an Implementation

Rust's `derive` macro receives the annotated type and emits items, commonly trait implementations. A C# source generator can find declarations in the compilation and add generated C# files to that compilation.

<CodeSplitter>
  <template #left>

```rust{1}
#[derive(Debug, serde::Serialize)]
struct Person {
    name: String,
}
```

  </template>
  <template #right>

```csharp{1-3}
[JsonSerializable(typeof(Person))]
partial class AppJsonContext
    : JsonSerializerContext { }
```

  </template>
</CodeSplitter>

Serde's derive generates an implementation of `Serialize` for `Person`. The .NET JSON source generator produces a context containing metadata for `Person`. The two examples have different APIs, but both avoid writing repetitive serialization code by hand.

The C# generated sources are part of the compilation and are visible to IDE tooling. They can also be emitted as `.g.cs` files for inspection by setting `EmitCompilerGeneratedFiles` in the project. That switch is for writing files to disk; the generator contributes source to the compilation even without it.

## Different Macro Forms

A Rust derive is attached to a struct, enum, or union. An attribute procedural macro receives an attributed item and can replace it with generated items. Function-like procedural macros use an invocation such as `some_macro!(...)`.

<CodeSplitter>
  <template #left>

```rust{1,4}
#[my_attribute]
fn handler() { }

let query = my_query!("select 1");
```

  </template>
  <template #right>

```csharp{1-2}
[GenerateHandler]
partial class Handler { }
```

  </template>
</CodeSplitter>

These names are illustrative; they require a corresponding macro crate or generator. Rust procedural macros must be defined in a separate `proc-macro` crate. They operate on token streams, and libraries such as `syn` and `quote` make parsing and output easier.

A Roslyn generator adds source files to a compilation. It cannot rewrite an existing user's source file in place. Partial types and methods give generated and handwritten C# code a way to cooperate.

## Incremental Generators

An incremental generator describes a pipeline of inputs and transformations. Roslyn can cache results when those inputs do not change, reducing repeated work in the IDE and during builds. Generator authors still need to choose inputs carefully: a transformation that depends on the entire compilation can invalidate more work than one that depends on a specific syntax node.

On the Rust side, macro expansion is part of compilation. Cargo tracks crate dependencies and rebuilds affected units, but that is not the same API as Roslyn's incremental generator pipeline. Avoid promising that either system skips all work on every small edit.

## Build Scripts

`build.rs` is another Rust build-time tool. Cargo runs it before compiling the package. It can generate a file in `OUT_DIR`, compile native code, or provide configuration to the compiler.

```rust
// build.rs
use std::{env, fs, path::PathBuf};

fn main() -> std::io::Result<()> {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::write(out.join("generated.rs"),
        "pub const VERSION: &str = \"1\";\n")?;
    println!("cargo::rerun-if-changed=build.rs");
    Ok(())
}
```

The crate can include the file with `include!(concat!(env!("OUT_DIR"), "/generated.rs"));`. Generated text must be valid Rust at the inclusion site. Use Cargo's rerun directives to describe relevant inputs; otherwise rebuild behavior may surprise you.

A build script runs on the build host, which may differ from the target in a cross build. Inspect Cargo's target environment variables rather than assuming the host's architecture is the output architecture. Do not write generated files into the source tree when `OUT_DIR` is the right place.

## Inspecting Output

[`cargo expand`](https://github.com/dtolnay/cargo-expand) shows expanded Rust code. It is a separate tool, not a built-in Cargo command. Expanded output can be large, but it is useful when a derive generates an unexpected bound or an error points into a macro.

```bash
cargo install cargo-expand
cargo expand
```

For C#, enable compiler-generated file output in a project when you want to inspect the generated `.g.cs` files:

```xml
<PropertyGroup>
  <EmitCompilerGeneratedFiles>true</EmitCompilerGeneratedFiles>
  <CompilerGeneratedFilesOutputPath>
    $(BaseIntermediateOutputPath)generated
  </CompilerGeneratedFilesOutputPath>
</PropertyGroup>
```

Keep generated files under an intermediate output directory so they are not accidentally compiled twice. The exact generated code is an implementation detail of the generator version, so review the public behavior as well as the output.

## Diagnostics and Trust

A good generator reports errors at the user's declaration, with enough context to fix the input. A procedural macro can emit compiler errors for unsupported input. A Roslyn generator can report diagnostics tied to a source location.

Both kinds of build-time code run as part of development and CI. Treat a macro crate or generator package as a build dependency with the same review and update care as other code in the build. Neither mechanism should require a network call during an ordinary reproducible build.

## Choosing a Tool

Use a derive when an implementation follows directly from a Rust type's fields. An attribute macro fits when the item itself needs a transformation. A build script fits generated files or native build steps whose inputs exist outside the annotated Rust item.

In C#, an incremental source generator fits code derived from declarations in the compilation. Runtime reflection remains useful when the types are only known after the application starts. Source generation moves work earlier, but it cannot discover a plugin that was not part of the build unless there is a separate runtime registration mechanism.

## Further Reading

- [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)
- [Cargo build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html)
- [Roslyn source generators](https://learn.microsoft.com/en-us/dotnet/csharp/roslyn-sdk/source-generators-overview)
- [System.Text.Json source generation](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/source-generation)

## Debugging the Boundary

When generated code fails to compile, first inspect the declaration that drives generation. An unsupported field type, a missing trait implementation, or an inaccessible C# member can produce an error in generated output even though the fix belongs in handwritten code.

Next, inspect the output. For Rust, expand the smallest affected module or item that reproduces the problem. For C#, look at the generated file and the generator diagnostics. Compare the generated member's signature with the declaration the caller expects.

Finally, keep a small example in the generator's own test suite. A snapshot of generated code can make changes easy to review, while a compile test checks that the output works with the compiler. The two checks answer different questions.

## Schema-Driven Generation

Sometimes the input is a schema rather than a type declaration. An OpenAPI document, protocol definition, or database schema can feed a separate command that writes source files. That command can be run before compilation or integrated into a build.

The choice of when to generate matters. Checked-in output is easy to review and lets consumers build without running the generator, but it can drift from its input. Build-time output stays close to its input, but requires the generator and its dependencies on every build machine.

Record the generator version and provide a repeatable command either way. If generated code is committed, a CI check can regenerate it and compare the result. If it is not committed, keep it in the build output directory and make the inputs explicit.

## Generated API Design

Generated code is still an API that people have to use. Give generated types predictable names, make errors actionable, and document the source of the generated members. A smaller generated surface is often easier to maintain than one that exposes every detail of the input.

A generator should also handle invalid inputs deliberately. Failing with a message at the source declaration is much more useful than emitting a syntactically invalid file and leaving the caller to interpret a compiler error several steps later.
