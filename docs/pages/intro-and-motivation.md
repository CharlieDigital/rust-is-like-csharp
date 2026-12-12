# Intro and Motivation

::: info An AI-translated edition, built for humans
This guide is AI-translated from the human-written [TypeScript is Like C#](https://typescript-is-like-csharp.chrlschn.dev/). Its [git history](https://github.com/CharlieDigital/typescript-is-like-csharp/commits/main/) shows the original guide was written by hand. This edition is a **learning resource for humans**, and its comparisons are meant to be read and questioned.
:::

Rust has a lot to offer. Its type system catches mistakes before a program runs, its enums carry data, and `Option` and `Result` make absence and failure visible. It also produces native programs with predictable memory management.

So why write a guide to C# for Rust developers? Because different constraints make different tools attractive. A service that spends most of its time moving records between a database and HTTP clients has a different job from a low-latency engine or a device driver.

C# and .NET are worth knowing for that first kind of work. You can usually get a business API running quickly, keep the code straightforward, and use a large collection of first-party libraries. Rust remains an excellent choice when control over resources or compile-time concurrency guarantees is the point.

::: tip Official Microsoft Reference
Microsoft maintains [Rust for .NET Developers](https://microsoft.github.io/rust-for-dotnet-devs/latest/), an official companion book written from the opposite direction (C# to Rust). It is a helpful reference alongside this guide for deep dives on [memory management](https://microsoft.github.io/rust-for-dotnet-devs/latest/memory-management/index.html), [resource cleanup (`Drop` vs `IDisposable`)](https://microsoft.github.io/rust-for-dotnet-devs/latest/resource-management/index.html), and [synchronization](https://microsoft.github.io/rust-for-dotnet-devs/latest/threading/synchronization.html).
:::

## A familiar starting point

Both languages give names and types to values, infer local types, and support expressions that return values. Start with a small example:

<CodeSplitter>
  <template #left>

```rust{1-2}
let name = "Ada Lovelace";
let greeting = format!("Hello, {name}!");
println!("{greeting}");
```

  </template>
  <template #right>

```csharp{1-2}
var name = "Ada Lovelace";
var greeting = $"Hello, {name}!";
Console.WriteLine(greeting);
```

  </template>
</CodeSplitter>

C#'s `var` infers a static type. It does not make the variable dynamically typed. Unlike Rust's default bindings, a C# local can be reassigned.

The bigger differences appear around ownership and lifetime. Rust checks references at compile time; C# ordinarily uses garbage collection to manage object lifetimes. That removes some friction, but it also means allocations and garbage collection can affect latency.

## Modeling a missing value

<CodeSplitter>
  <template #left>

```rust{1-2}
let name: Option<&str> = None;
let display = name.unwrap_or("Unknown");
```

  </template>
  <template #right>

```csharp{1-2}
string? name = null;
var display = name ?? "Unknown";
```

  </template>
</CodeSplitter>

::: tip Idiomatic Rust: Use Option
Rust has no `null`. Use `Option<T>` and handle `Some` and `None` explicitly; see [Option vs Nulls](./basics/nulls.md). C# nullable reference annotations produce compiler warnings, while Rust requires the option to be handled before using its contents.
:::

C# also has nullable value types, pattern matching, and records. The shapes are familiar even when the underlying rules differ. This guide covers those differences rather than pretending the syntax is the whole story.

## The everyday feedback loop

A clean Cargo build compiles crate dependencies from source. That gives Rust room for monomorphization and optimization, but a large dependency graph can take time to build. `cargo check` skips code generation and is useful for fast feedback.

A .NET project typically restores precompiled NuGet assemblies and compiles application code to intermediate language (IL). Incremental `dotnet build` and `dotnet test` can make the edit and verify cycle quick. Actual times depend on the project, machine, cache, and build settings.

C# also avoids borrow-checker work for ordinary CRUD code. That is a productivity trade: Rust's rules buy compile-time memory safety and data-race protection through `Send` and `Sync`; C# relies on its managed runtime and other concurrency tools.

## Batteries included

ASP.NET Core provides Kestrel, dependency injection, logging, authentication, and OpenAPI support. EF Core adds an object-relational mapper and LINQ queries. These are first-party components across the .NET platform, not all part of the base class library itself.

Rust has excellent libraries for these jobs too, including Axum, Actix Web, SQLx, and Diesel. Cargo makes them easy to use, but choosing and integrating a stack is still work. See [Axum vs Minimal API](./intermediate/axum-vs-minimal-api.md), [Actix vs Controller API](./intermediate/actix-vs-controller-api.md), and [Databases and ORMs](./intermediate/databases-and-orms.md).

.NET also exposes runtime type metadata, which supports reflection and diagnostics. Rust favors static dispatch and compile-time techniques for many of the same jobs. Neither model makes the other unnecessary.

## What about performance?

Rust is a serious benchmark leader. It is a strong fit for systems programming, small standalone binaries, and workloads that need predictable tail latency without garbage-collection pauses. C# does not beat Rust on peak throughput in the example below.

Here is a [HttpArena](https://http-arena.com/) HTTP/1.1 snapshot captured on December 11, 2026. Baseline measures throughput at 4,096 connections; Latency-10K holds the load near 10,000 requests per second over 1,024 connections.

| Framework | Baseline req/s | Baseline RAM | 10K p99 | 10K RAM |
| --- | ---: | ---: | ---: | ---: |
| Actix | 2,905,625 | 384 MiB | 107 µs | 300 MiB |
| Axum | 1,080,638 | 192 MiB | 102 µs | 82 MiB |
| Carter | 1,307,998 | 409 MiB | 118 µs | 145 MiB |

Carter reaches about 1.3 million requests per second in the **baseline** test. The 145 MiB figure belongs to the separate Latency-10K test, where Carter serves 9,979 requests per second. They are not measurements from the same workload.

These results compare specific applications and settings, not the maximum speed of either language in every job. Measure your own request mix, database, deployment, and tail latency before choosing a stack.

## What this guide covers

This guide compares syntax side by side, then builds up to web APIs, data access, testing, and concurrency. Rust stays on the left of each comparison and C# stays on the right.

The comparisons favor practical backend work. They also call out where translating a C# pattern literally would make awkward Rust, or where a familiar Rust guarantee does not have a direct C# equivalent.

Start with [Getting Started](./getting-started.md) to install the tools and run a small program. If you are curious about AI-assisted development, read [C# for the AI Age](./csharp-for-the-ai-age.md) next.

## A note on the examples

A short snippet isolates one idea; it is not a complete application. The companion examples in this repository give you commands to run and a place to make changes.

When an example uses a third-party package, the surrounding text should make that dependency clear. Framework behavior and benchmark results can change, so check the linked documentation when you use a feature in production.

The comparisons offer a useful second vocabulary. You do not need to stop writing Rust to find a place for C# in your toolbox.

## Where Rust still stands out

Rust's ownership model is more than a hurdle to clear. It makes the relationship between data and the code using it explicit. That is particularly valuable when an API hands work to several threads or holds a reference into a buffer.

The compiler rejects data races in safe Rust when types respect the `Send` and `Sync` rules. C# has useful primitives for concurrent code, but shared mutable objects require care from the programmer. Garbage collection prevents a class of lifetime errors; it does not make a data race impossible.

Rust's `match` checks enum cases exhaustively, and a `Result` value makes recoverable failure visible in a function signature. C# has pattern matching and exceptions, but a method signature does not list the exceptions it can throw. See both approaches in [error handling](./basics/error-handling.md).

A native Rust binary can also be a convenient deployment unit. External system libraries and deployment targets still matter, so a single binary is not automatic for every project. .NET supports several deployment modes, including self-contained applications and Native AOT, each with its own tradeoffs.

## Where C# can save time

For a request handler that validates input, loads a row, and saves a change, the details of ownership may not be the interesting part of the problem. C#'s managed objects let you concentrate on the business rules, though you still need to watch allocations on hot paths.

The ASP.NET Core and EF Core tooling also share conventions and documentation. That does not eliminate decisions about schema design, transactions, authentication, or deployment. It does mean a team can start with an integrated set of defaults.

The .NET SDK handles building, testing, and running applications from one command-line tool. Cargo offers an equally recognizable entry point in Rust. Both ecosystems reward learning the standard tools before reaching for a custom script.

## How to read the comparisons

The two panes are deliberately small. A one-line mapping can hide important differences in allocation, lifetime, exception handling, or Unicode representation, so read the explanation as well as the code.

A C# `string` and a Rust `String` are both useful text types, for example, but their storage and borrowing models differ. Similarly, a Rust `char` is a Unicode scalar value and a C# `char` is a UTF-16 code unit. The [strings page](./basics/strings.md) works through those details.

The examples use current language features where they make the comparison clearer. Check your own SDK and target framework before using a feature in an existing application, particularly when it is marked as a preview.

## A fair comparison

No language removes the need to review code and run tests. Rust's compiler cannot prove a business rule is correct, and C#'s managed runtime cannot show whether a query updates the intended customer.

You can compare what each tool checks, what each runtime does, and how quickly a team gets useful feedback. Those are more useful questions than picking a winner before knowing the workload.
