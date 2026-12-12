# How Do I Set up Formatters & Linters?

Formatting should disappear from code review, while suspicious patterns should trigger useful warnings. Rust includes `rustfmt` and Clippy as official toolchain components. Run `cargo fmt` to format a project and `cargo clippy -- -D warnings` to treat Clippy warnings as errors. The tools have different jobs: formatting changes layout, while lints flag code that may deserve attention.

For C#, [`dotnet format`](https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-format) applies formatting and analyzer fixes using project settings, including `.editorconfig`. Roslyn analyzers report style and code-quality issues during builds, and `TreatWarningsAsErrors` can make warnings fail a build. [CSharpier](https://csharpier.com/) offers a more opinionated formatter with fewer layout choices.

Pick a formatter and run it consistently in the editor and in CI. Keep lint policy explicit too: a warning that blocks a build should point to something the team intends to fix.

## Format on the Command Line

Rust's formatter is `rustfmt`, normally invoked through Cargo:

```shell
cargo fmt --all
cargo fmt --all -- --check
```

The first command writes formatted files in the workspace. The second reports differences and exits unsuccessfully if formatting would change anything. Run the check in CI.

For C#, install [CSharpier](https://csharpier.com/docs/CLI) as a local .NET tool and restore the manifest on each machine:

```shell
dotnet new tool-manifest
dotnet tool install csharpier
dotnet tool restore
dotnet csharpier format .
dotnet csharpier check .
```

Commit the tool manifest so the team uses the same version. The format command changes files; check is suited to CI.

<CodeSplitter>
  <template #left>

```rust{1}
fn greet(name: &str) -> String {
    format!("Hello, {name}")
}
```

  </template>
  <template #right>

```csharp{1}
static string Greet(string name) {
  return $"Hello, {name}";
}
```

  </template>
</CodeSplitter>

The tools format the syntax of each language. They do not decide whether a greeting is correct or whether a function needs a test.

## Configure Formatters and C# Style

A `rustfmt.toml` records Rust formatting options. `.editorconfig` records C# indentation and analyzer severity.

<CodeSplitter>
<template #left>

```toml
edition = "2024"
max_width = 100
```

</template>
<template #right>

```ini
root = true

[*.cs]
indent_style = space
indent_size = 2
dotnet_diagnostic.IDE0005.severity = warning
```

</template>
</CodeSplitter>

Cargo normally passes each package's edition to rustfmt. Some options require nightly; check the [configuration reference](https://rust-lang.github.io/rustfmt/). Run `cargo fmt --all -- --check` at the workspace root.

Roslyn analyzers and editors consume `.editorconfig`. CSharpier has its own formatting choices and does not follow every `dotnet format` rule. Choose one formatter for each file.

<CodeSplitter>
  <template #left>

```rust
let names = ["Ada", "Alan"];
for name in names {
    println!("{name}");
}
```

  </template>
  <template #right>

```csharp
string[] names = ["Ada", "Alan"];
foreach (var name in names) {
  Console.WriteLine(name);
}
```

  </template>
</CodeSplitter>

Both examples have a loop, but their formatters apply their own language conventions. Review the result before making a style setting a team rule.

## Run Clippy

Clippy checks Rust code for common mistakes and patterns worth reconsidering:

```shell
cargo clippy --workspace --all-targets -- -D warnings
```

`--workspace` includes workspace members. `--all-targets` includes targets such as tests and examples. The final `-D warnings` makes warnings fail the command, including compiler warnings.

Start without treating all warnings as errors if a legacy project has a long backlog. Fix or explain individual warnings before making the stricter command a shared gate.

A workspace can declare lint policy in its root manifest:

```toml
[workspace.lints.clippy]
unwrap_used = "warn"
```

Each member that should inherit that policy opts in:

```toml
[lints]
workspace = true
```

A lint is guidance, not proof of a bug. A narrowly scoped `#[allow(clippy::...)]` with a reason is easier to review than a broad suppression.

## Roslyn Analyzers

The C# compiler and Roslyn analyzers report diagnostics during a build. A project can request style analysis and treat warnings as errors:

```xml
<PropertyGroup>
  <EnforceCodeStyleInBuild>true</EnforceCodeStyleInBuild>
  <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
</PropertyGroup>
```

These switches affect build diagnostics, not only formatting. Configure the rules that matter to the project in `.editorconfig`, and review warnings before making the build strict. See [Microsoft's analyzer configuration](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/configuration-options).

<CodeSplitter>
  <template #left>

```rust
fn length(name: &str) -> usize {
    name.len()
}
```

  </template>
  <template #right>

```csharp
static int Length(string name) {
  return name.Length;
}
```

  </template>
</CodeSplitter>

The Rust function returns a UTF-8 byte count. The C# function returns a count of UTF-16 code units. Neither formatter nor linter can infer that the intended requirement was a count of user-visible characters.

## Editor and CI

Install rust-analyzer in your editor for diagnostics and completion, then enable format on save using rustfmt. Use the CSharpier editor integration for C# files. Editor settings help locally; CI catches changes made with another editor or script.

This repository names its checks with `mise`:

```shell
mise run rs:fmt
mise run rs:clippy
mise run cs:build
```

The Rust format task runs the check form, not the command that rewrites files. The Clippy task uses the workspace and all targets. Run tests separately with `mise run rs:test`; linting does not exercise behavior.

Pin tool versions through the project's toolchain configuration and keep CI aligned. Run the same checks before opening a review, especially after changing code generated by a tool.
