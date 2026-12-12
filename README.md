# Rust is Like C#

See: https://rust-is-like-csharp.chrlschn.dev

> **Disclosure:** This guide is an **AI-translated edition** of the original, human-written [TypeScript is Like C#](https://typescript-is-like-csharp.chrlschn.dev/) guide (whose [git history](https://github.com/CharlieDigital/typescript-is-like-csharp) shows it was written by hand).  It is built as a **learning resource for humans** coming from Rust who are evaluating C# and modern .NET (or C# developers mapping concepts back to idiomatic Rust).  All Rust and C# code examples in this repository compile, pass strict linting (`clippy -D warnings`), and run in CI.

## Editions

| Language | Guide | Repo | AI Translated |
| --- | --- | --- | --- |
| TypeScript | https://typescript-is-like-csharp.chrlschn.dev | https://github.com/CharlieDigital/typescript-is-like-csharp | No |
| Python | https://python-is-like-csharp.chrlschn.dev | https://github.com/CharlieDigital/python-is-like-csharp | Yes |
| Rust | https://rust-is-like-csharp.chrlschn.dev | https://github.com/CharlieDigital/rust-is-like-csharp | Yes |

## What's Inside

- Side-by-side comparisons of modern **Rust (2024 edition)** (**Cargo**, **Clippy**, **Tokio**, **Serde**, **Axum**, **Actix Web**, **Diesel**, **SQLx**, **utoipa**) and **C# 15 / .NET 11** (**Minimal APIs**, **Carter**, **EF Core 11**, **TUnit**, **Roslyn**).
- Explicit callouts whenever a C# pattern is *not* idiomatic Rust (like class inheritance, runtime reflection, or exceptions), paired with the idiomatic Rust alternative (traits, `Result`/`Option`, derive macros).
- Honest trade-offs backed by live [HttpArena](https://http-arena.com/) numbers (TechEmpower is retired): Rust leads on peak throughput and minimal RAM; C# trades a modest slice of that for fast incremental builds, garbage-collected ergonomics, first-party batteries included, and EF Core.
- Runnable companion code for every example: Rust Cargo workspace under `src/rust/` and `.NET 11` file-based apps under `src/csharp/fileapps/`.

## Quick Start with `mise`

This repository uses [`mise`](https://mise.jdx.dev/) to pin toolchains (`.NET 11`, Rust `1.100`, Node `24`, Yarn `4`) and define repo tasks:

```shell
# Install pinned toolchains
mise trust && mise install

# Install docs dependencies and run the local dev server
mise run docs:install
mise run docs:dev
```

## Verifying Examples

```shell
# Run everything (Rust fmt/clippy/tests/examples + C# build/fileapps + VitePress build)
mise run verify

# Or run individual checks
mise run rs:fmt
mise run rs:clippy
mise run rs:test
mise run rs:examples
mise run cs:build
mise run cs:fileapps
mise run docs:build
```
