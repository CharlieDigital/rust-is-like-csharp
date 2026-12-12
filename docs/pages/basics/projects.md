# Crates vs Projects

Cargo organizes Rust code into packages and crates. A package's `Cargo.toml` declares dependencies and settings; its crates are compilation units, such as a library or executable. A workspace groups packages under shared configuration and typically shares a `Cargo.lock` dependency resolution. Feature flags select optional capabilities, and [crates.io](https://crates.io/) hosts packages published by the Rust community.

In .NET, a solution (`.slnx` or `.sln`) groups projects, while an SDK-style `.csproj` describes a project's dependencies and build settings. NuGet supplies packages, and `Directory.Packages.props` can centralize their versions across projects. A project can also target multiple frameworks, producing builds for each target.

For smaller tools, [.NET file-based apps](https://learn.microsoft.com/en-us/dotnet/core/sdk/file-based-apps) can run a single C# file without a project file. A `#:package` directive declares a NuGet dependency directly in that file.

## Create a package

Cargo creates a manifest and a source tree. The .NET SDK creates a project file and source. The default source files are entry points, not a requirement that everything lives in one file.

<CodeSplitter>
  <template #left>

```rust{1}
// cargo new greeting
fn main() {
    println!("Hello, Ada");
}
```

  </template>
  <template #right>

```csharp{1}
// dotnet new console
Console.WriteLine("Hello, Ada");
```

  </template>
</CodeSplitter>

## Manifests

`Cargo.toml` declares the package and dependency requirements. A `.csproj` uses MSBuild XML and declares a target framework. This example pins the framework family, while the installed SDK supplies the actual tooling.

<CodeSplitter>
  <template #left>

```rust{1}
[package]
name = "greeting"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = "1"
```

  </template>
  <template #right>

```csharp{1}
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net11.0</TargetFramework>
  </PropertyGroup>
</Project>
```

  </template>
</CodeSplitter>

## Dependencies

Cargo downloads published packages from [crates.io](https://crates.io/) by default. .NET projects commonly restore packages from [NuGet](https://www.nuget.org/). Both support private sources and local project dependencies.

`cargo add serde` updates the manifest. `dotnet package add` adds a package reference to a project. A dependency declaration is not the same as importing a name into a source file.

## Lock files

`Cargo.lock` records resolved versions so subsequent builds can use the same dependency graph. Commit it for applications and workspaces when reproducible builds matter. A published library’s lock file does not lock versions for its consumers.

NuGet can also produce a lock file when configured. A project reference or version range alone is not a complete record of every transitive version.

## Workspaces

A Cargo workspace groups packages under one root manifest. Members share a lock file and output directory by default. Each member remains a package with its own manifest.

<CodeSplitter>
<template #left>

```toml
[workspace]
members = ["app", "core"]
resolver = "3"
```

</template>
<template #right>

```xml
<Solution>
  <Project Path="app/app.csproj" />
  <Project Path="core/core.csproj" />
</Solution>
```

</template>
</CodeSplitter>

A `.slnx` solution groups .NET projects for tools and builds. It does not itself turn those projects into a single assembly. References between projects still belong in their project files.

## Features

Cargo features enable optional code and dependencies at compile time. Features are additive: when dependency paths request different features of the same package, Cargo generally combines them. Design features so enabling another one does not disable existing behavior.

```toml
[features]
default = []
json = ["dep:serde_json"]

[dependencies]
serde_json = { version = "1", optional = true }
```

Use `cargo build --features json` to enable this feature. In .NET, conditional compilation symbols and MSBuild properties can select code, but they do not have identical dependency-resolution semantics.

## Targets and output

`src/lib.rs` is the default library root; `src/main.rs` is the default binary root. Additional binaries can live under `src/bin/`. Cargo examples and tests have their own conventional directories.

.NET builds assemblies and can publish self-contained applications. Cargo generally produces native binaries. A build artifact’s size and deployment needs depend on configuration and dependencies.

## Useful commands

Run `cargo check` for fast compiler feedback, `cargo test` for tests, and `cargo build --release` for an optimized build. In a workspace, `-p` selects a package.

Use `dotnet build`, `dotnet test`, and `dotnet publish` for the corresponding .NET workflow. Check the resulting artifacts before treating build and publish as interchangeable.


## Library and binary crates

A library crate exposes an API to other crates.
A binary crate has a `main` function and produces an executable.
A single package can contain both.

For example, put reusable parsing code in `src/lib.rs`.
Keep command-line argument handling in `src/main.rs`.
The binary can import the library using the package's crate name.
Cargo converts hyphens in a package name to underscores in Rust paths.

This split makes the library easy to test without launching a process.
It also gives another application a way to reuse the code.

## Local dependencies

A workspace member can depend on another member by path.
The dependent package still declares that dependency in its own manifest.
A workspace membership alone does not create a dependency edge.

<CodeSplitter>
<template #left>

```toml
[dependencies]
core_lib = { path = "../core_lib" }
```

</template>
<template #right>

```xml
<ItemGroup>
  <ProjectReference
    Include="../core_lib/core_lib.csproj" />
</ItemGroup>
```

</template>
</CodeSplitter>

The .NET equivalent is a project reference.
Building the consuming project builds referenced projects as needed.
For a published package, select a version and registry that consumers can access.

## Dependency kinds

A normal Cargo dependency is available to the package's regular targets.
A dev-dependency is intended for tests, examples, and benchmarks.
A build-dependency is available to the build script.
These scopes help readers see why a package is needed.

```toml
[dev-dependencies]
pretty_assertions = "1"
```

NuGet has its own asset and transitive dependency controls.
Check those controls before assuming they map one-to-one to Cargo scopes.

## Feature selection

To disable a dependency's default features, set `default-features = false`.
Then list the features your application needs.
Another dependency can still request features on the same package.
Inspect the resolved graph with `cargo tree -e features`.

Features are compile-time choices.
They are not a substitute for runtime configuration.
A setting that changes per request belongs in application data, for example.

## Locking in CI

Use `cargo build --locked` when CI must reject lockfile changes.
Use `cargo update` intentionally to refresh resolved versions.
Review the lockfile diff along with the manifest change.

A lockfile records resolution, not the entire build environment.
Pin the toolchain and account for native dependencies as well.
A different compiler version or target can change the resulting binary.

## Target selection

`cargo build --workspace` builds workspace members.
`cargo test -p greeting` selects one package.
`cargo run --bin greeting` selects a binary target.
Use `cargo metadata` when tooling needs the package graph.

.NET commands also accept project and solution paths.
The solution is a convenient entry point for a multi-project build.
The individual project remains the unit that declares its references.

## Publishing

`cargo package` checks and prepares a package for publication.
`cargo publish` uploads it to the configured registry.
Read the package contents before publishing credentials or local files by mistake.

For .NET, `dotnet pack` creates a NuGet package.
Publishing a NuGet package is a separate operation.
Both ecosystems have naming, versioning, and registry rules to review.
