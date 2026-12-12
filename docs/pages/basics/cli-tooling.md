# CLI and Tooling

Cargo handles the daily Rust project workflow. The .NET SDK offers much of the same workflow through `dotnet`. Rust also separates toolchain management into rustup.

## Create a project

Both commands create a directory with a starter app.

<CodeSplitter>
  <template #left>

```shell
cargo new greeting
cd greeting
```

  </template>
  <template #right>

```shell
dotnet new console -o greeting
cd greeting
```

  </template>
</CodeSplitter>

## Build and run

`cargo check` skips final code generation for fast feedback. A release build enables optimizations.

<CodeSplitter>
  <template #left>

```shell
cargo check
cargo build --release
cargo run
```

  </template>
  <template #right>

```shell
dotnet build
dotnet build -c Release
dotnet run
```

  </template>
</CodeSplitter>

## Run tests

Cargo discovers unit and integration tests using Rust conventions. .NET test projects use a test framework and test runner.

<CodeSplitter>
  <template #left>

```shell
cargo test
cargo test greeting
```

  </template>
  <template #right>

```shell
dotnet test
dotnet test --filter Greeting
```

  </template>
</CodeSplitter>

## Format and lint

Rustfmt formats source; Clippy reports extra diagnostics. Install missing components with rustup. .NET formatting and analyzers use project configuration.

<CodeSplitter>
  <template #left>

```shell
cargo fmt --all -- --check
cargo clippy -- -D warnings
```

  </template>
  <template #right>

```shell
dotnet format --verify-no-changes
dotnet build
```

  </template>
</CodeSplitter>

## Add dependencies

Cargo uses crates.io by default. NuGet packages are added to a .NET project.

<CodeSplitter>
  <template #left>

```shell
cargo add serde
cargo update
```

  </template>
  <template #right>

```shell
dotnet package add Serilog
dotnet restore
```

  </template>
</CodeSplitter>

## Toolchains

Rustup installs and selects Rust toolchains. The .NET SDK can be selected with a `global.json` file.

<CodeSplitter>
  <template #left>

```shell
rustup show
rustup update stable
```

  </template>
  <template #right>

```shell
dotnet --list-sdks
dotnet --version
```

  </template>
</CodeSplitter>

## Repository tools

[mise](https://mise.jdx.dev/) can pin Rust, Node, and .NET versions in one repository and run named tasks. After trusting the configuration, run `mise install` and then a task such as `mise run rs:test`.

Mise and rustup have different responsibilities: mise can select installed tool versions and run tasks, while rustup manages Rust toolchains and components. Follow the repository’s configuration when both are present.

## Command map

| Task | Rust | .NET |
| --- | --- | --- |
| Create | `cargo new` | `dotnet new` |
| Build | `cargo build` | `dotnet build` |
| Run | `cargo run` | `dotnet run` |
| Test | `cargo test` | `dotnet test` |
| Format | `cargo fmt` | `dotnet format` |
| Add package | `cargo add` | `dotnet package add` |
| Toolchain | `rustup` | SDK installer |

These commands are similar entry points, not identical build pipelines. Check each tool’s options before copying CI settings between ecosystems.

