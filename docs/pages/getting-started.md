# Getting Started

Let's install the tools and run one small program in each language. The examples use the same versions as this repository so that a command you copy here has a predictable starting point.

## Install the toolchains

[mise](https://mise.jdx.dev/) manages the versions for this repository. First install mise using the instructions for your operating system, then activate it in your shell. The [official installation guide](https://mise.jdx.dev/getting-started.html) covers shell activation and updates.

::: code-group

```sh [macOS]
brew install mise
mise activate zsh >> ~/.zshrc
# Restart your shell before continuing.
```

```sh [Linux]
curl https://mise.run | sh
~/.local/bin/mise activate bash >> ~/.bashrc
# Restart your shell before continuing.
```

```powershell [Windows]
winget install jdx.mise
# Activate mise for your PowerShell profile:
mise activate pwsh | Out-String | Invoke-Expression
```

:::

On Windows, the activation command above applies to the current session. Follow the mise shell setup instructions to make it persistent. You may also need the native build tools required by the Rust and .NET installers.
From the repository root, the committed `mise.toml` already selects these versions. If you are setting up a different directory, select the same versions there:

```sh
mise use rust@1.100 dotnet@11 node@24 yarn@4.19.0
mise install
```

`mise use` writes a configuration file in the current directory. In this repository, `mise install` alone reads the existing configuration. Node and Yarn are needed for the documentation site, not for the hello-world programs.

Check the installations:

```sh
rustc --version
cargo --version
dotnet --version
node --version
yarn --version
```

The .NET SDK includes the compiler and command-line tools. A runtime alone is not enough to build the examples. If a tool is missing, check shell activation and run `mise doctor`.

## Create a program

Cargo creates a package and its manifest. The .NET SDK creates a project file and a source file. Run these commands in a scratch directory rather than inside this repository's workspace:

::: code-group

```sh [Rust]
cargo new hello-rust
cd hello-rust
cargo run
```

```sh [C#]
dotnet new console -o hello-csharp
cd hello-csharp
dotnet run
```

:::

Both commands create a console program and print a greeting. Cargo keeps package metadata in `Cargo.toml`; a C# project normally uses a `.csproj` file.
Here are the source files with a name added:

<CodeSplitter>
  <template #left>

```rust{2-3}
fn main() {
    let name = "Ada Lovelace";
    println!("Hello, {name}!");
}
```

  </template>
  <template #right>

```csharp{1-2}
var name = "Ada Lovelace";
Console.WriteLine($"Hello, {name}!");
```

  </template>
</CodeSplitter>

C# supports top-level statements, so this program does not need an explicit `Main` method. The compiler generates the entry point. Rust's `main` function makes it visible in the source.

`println!` is a Rust macro; C# calls a static method on `Console`. The interpolated C# string starts with `$`, while Rust's formatting syntax is passed to the macro.

## Run the companion example

From the root of this repository, run:

```sh
cargo run -p guide-examples --example gs_hello
```

The [source for `gs_hello`](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/gs_hello.rs) lives in the guide examples package. `-p` selects the package within the workspace, and `--example` selects this program.
Change the name, run the command again, and watch Cargo rebuild the example. Cargo caches prior work, although changes to dependencies or build settings can require more compilation.

## File-based C# apps

A C# program can also live in a single `.cs` file without creating a project first. Save this as `app.cs`:

```csharp
Console.WriteLine("Hello, Ada Lovelace!");
```

Run it with:

```sh
dotnet run app.cs
```

For a file-based app with a package, put a `#:package` directive before the code. This example uses the official `Humanizer` package:

```csharp
#:package Humanizer@2.14.1

using Humanizer;
Console.WriteLine("hello-world".Humanize());
```

The first run restores the package. Later runs can reuse the package cache. Package versions and compatibility still matter, just as they do for Cargo dependencies.
A file-based app can also select an SDK. For example, this minimal web app uses the web SDK:

```csharp
#:sdk Microsoft.NET.Sdk.Web

var app = WebApplication.Create();
app.MapGet("/", () => "Hello, Ada!");
app.Run();
```

Run `dotnet run app.cs` and visit the address printed by the server. Stop it with Ctrl+C. See Microsoft's [file-based app documentation](https://learn.microsoft.com/en-us/dotnet/core/sdk/file-based-apps) for directives and SDK requirements.

::: warning SDK versions
The repository selects .NET 11. File-based apps and their available directives depend on the installed SDK; check the linked Microsoft documentation if your machine uses a different version.
:::

## Check and format code

Rust has separate commands for a fast check, formatting, and Clippy's lints. The following Rust lint command is intended for the root of this workspace:

::: code-group

```sh [Rust]
cargo check
cargo fmt
cargo clippy --workspace \
  --all-targets -- -D warnings
```

```sh [C#]
dotnet build
dotnet format
```

:::

`cargo check` checks the code without generating a finished executable. `cargo fmt` changes files; use `cargo fmt --all -- --check` when you only want to check formatting. Clippy's `-D warnings` makes warnings fail the command.

`dotnet build` restores dependencies as needed and compiles the project. `dotnet format` applies formatting and supported analyzer fixes; use `dotnet format --verify-no-changes` to check without writing changes. Run these from the appropriate project or solution directory.

::: tip Idiomatic Rust: Check before building
For a quick feedback loop, start with `cargo check`. It still performs Rust's type and borrow checks, but skips the code generation needed to run the program.
:::

## Run tests

::: code-group

```sh [Rust]
cargo test
cargo test --workspace
```

```sh [C#]
dotnet test
```

:::

`cargo test --workspace` runs tests for the workspace packages. `dotnet test` runs tests in the selected project or solution; a console project does not acquire tests merely because the command exists.

Tests complement the compiler. A program that type-checks can still calculate the wrong price or authorize the wrong user, so write tests for the behavior that matters.

## A small function

Functions make it easy to give a name to behavior you want to test. Here both versions return an integer:

<CodeSplitter>
  <template #left>

```rust{1-3}
fn double(value: i32) -> i32 {
    value * 2
}
```

  </template>
  <template #right>

```csharp{1-3}
int Double(int value) {
  return value * 2;
}
```

  </template>
</CodeSplitter>

Rust returns the final expression without a semicolon. C# uses `return` in this block-bodied function. The Rust `i32` and C# `int` both represent signed 32-bit integers.

## Local variables

The compiler infers the type in both of these snippets:

<CodeSplitter>
  <template #left>

```rust{1-2}
let mut count = 1;
count += 1;
```

  </template>
  <template #right>

```csharp{1-2}
var count = 1;
count += 1;
```

  </template>
</CodeSplitter>

Rust requires `mut` for reassignment. C# locals are mutable by default. In both cases, inference chooses a static type; it does not make the variable dynamically typed.

## A quick assertion

A small assertion can check a result while you experiment:

<CodeSplitter>
  <template #left>

```rust{1}
assert_eq!(double(2), 4);
```

  </template>
  <template #right>

```csharp{1}
Debug.Assert(Double(2) == 4);
```

  </template>
</CodeSplitter>

With `using System.Diagnostics;`, `Debug.Assert` is intended for debugging and may be omitted in non-debug builds. For a test suite, use a test framework and assertions that report failures to the test runner. Rust's `assert_eq!` panics on a mismatch.

## Explore the documentation

Rust's `cargo doc --open` generates and opens documentation for a package and its dependencies. The Rust standard library documentation is also available at [doc.rust-lang.org](https://doc.rust-lang.org/std/).
For C#, start with the [language documentation](https://learn.microsoft.com/en-us/dotnet/csharp/) and [.NET API browser](https://learn.microsoft.com/en-us/dotnet/api/). The SDK's `dotnet --help` and `dotnet <command> --help` are useful when you forget an option.

Continue with [Variables](./basics/variables.md) and keep a terminal nearby for experiments.
