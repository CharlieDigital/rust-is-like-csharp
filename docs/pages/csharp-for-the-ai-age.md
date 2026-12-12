# C# for the AI Age

If an agent can write Rust and C#, does the choice of language still matter? I think it does, but not because an agent makes Rust's strengths disappear.

Rust already has strong static typing, algebraic enums, `Option`, `Result`, procedural macros, and compile-time memory and concurrency safety. Those features give humans and agents useful feedback. C# brings a different combination: a quick build loop, managed memory, a large platform, and tools that make common backend work pleasant.

The interesting question is how quickly a team can write, verify, review, and operate a change. Let's compare those loops without pretending that either compiler can verify a business requirement.

## Human Review is Still Useful

An agent can produce a large diff very quickly. Someone still needs to check that the change solves the right problem, handles errors, protects data, and does not make the next change harder.

For a team that already knows Rust, Rust is often the more readable choice. A team used to C# may find managed objects and familiar framework conventions easier to review. The language a reviewer knows matters more than a universal readability ranking.

Compare two ways to model a small response:

<CodeSplitter>
  <template #left>

```rust{1-4}
enum Lookup {
    Found(String),
    Missing,
}
```

  </template>
  <template #right>

```csharp{1-3}
abstract record Lookup;
record Found(string Name) : Lookup;
record Missing : Lookup;
```

  </template>
</CodeSplitter>

Rust's enum is a closed set of cases, and `match` checks exhaustiveness. The C# hierarchy above is open to further derived types and needs a fallback when matching. C# also has a [union proposal](https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/proposals/csharp-15.0/unions) intended to make this kind of model more direct.

::: warning Preview feature
C# 15 unions are a preview feature. Syntax and behavior can change. Check the linked Microsoft documentation and your SDK before using them. See [unions and closed hierarchies](./basics/unions-and-closed-hierarchies.md) for the comparison.
:::

::: tip Idiomatic Rust: Use an enum
For a fixed set of alternatives with data, use a Rust enum and an exhaustive `match`. A class hierarchy is not needed to model these cases.
:::

## The Agentic Inner Loop

The inner loop is the time between making a change and getting useful feedback. An agent can run commands faster than I can type them, but it still waits for the compiler, tests, and services. Faster feedback gives it more chances to correct a mistake within a given time.

I think of the loop in three steps. A type check and lint pass catch many local mistakes. A build checks the complete compilation path. Tests and a running application check behavior that types alone cannot express.

### Both languages have useful types

Rust and C# both reject many invalid operations at compile time. Neither needs a separate type annotation system to make ordinary code statically typed. That makes signatures a useful source of context when a human or agent reads unfamiliar code.

Rust's ownership checks add another kind of feedback. They rule out dangling references and data races in safe code, subject to the guarantees of any unsafe code involved. C#'s garbage collector manages object lifetimes, while concurrency correctness still needs careful design.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}
```

  </template>
  <template #right>

```csharp{1-3}
string Greeting(string name) {
  return $"Hello, {name}!";
}
```

  </template>
</CodeSplitter>

Both signatures describe input and output. Rust's `&str` additionally says that the function borrows text rather than taking ownership of a `String`. The C# reference is managed by the runtime; a nullable annotation would indicate that `null` is expected.

A type check cannot establish that this greeting is the one the customer requested. Tests and review still have work to do.

### Build speed changes the loop

A clean Cargo build normally compiles dependency crates from source. Code generation and linking can take time, especially for a large graph. Rust's incremental compilation and dependency cache help subsequent builds; `cargo check` avoids producing a finished binary and gives quicker type and borrow feedback.

NuGet typically restores precompiled `.dll` assemblies. `dotnet build` compiles application code to intermediate language (IL), and incremental builds can avoid repeating work. The runtime then compiles IL for execution, unless a deployment uses a different compilation mode such as Native AOT.

I would measure both clean and incremental builds for the actual repository. Machine speed, network access, dependency caches, generated code, and the size of the change all affect the result. A single timing from a laptop is not a language law.

For an agent working on a CRUD endpoint, avoiding a long build after each revision can make a real difference. On the other hand, a Rust check that catches an ownership bug before deployment is valuable feedback even when it takes longer.

### Tests still matter

A fast compile lets us find syntax and type errors early. It does not tell us that a migration preserved data, that authorization uses the right policy, or that a query returns the right rows.

Run a focused test while iterating, then broaden the checks before merging. Agents are good at running these commands, but only if the repository makes the commands and expected services clear.

A test that talks to a real database has a different cost from a unit test. Both can be useful; neither should be treated as a replacement for the other. Keep the fast path available without deleting the slower checks that catch integration mistakes.

## EF Core and LINQ

For business applications, [EF Core](https://learn.microsoft.com/en-us/ef/core/) is one of the strongest reasons to consider .NET. It combines entity mapping, change tracking, migrations, and database providers with LINQ queries.

```csharp
var candidates = await db.Candidates
  .Where(c => c.YearsOfExperience >= 5)
  .OrderBy(c => c.Name)
  .Select(c => new CandidateSummary(c.Id, c.Name))
  .ToListAsync(cancellationToken);
```

The C# compiler checks the property names and expression types against the model. EF Core translates supported expressions to SQL when the query executes. A valid C# expression is not a promise that a provider can translate it, or that the database schema matches the model.

The database still needs migrations, constraints, and integration tests. Inspect generated SQL and query plans for important paths. A typed query is a useful early check, not a substitute for testing against the database.

Rust has capable database tools too. SQLx can check queries against a database or cached metadata; Diesel provides a typed query DSL. The choice depends on how much SQL and mapping machinery the team wants to own. See [Databases and ORMs](./intermediate/databases-and-orms.md).

EF Core's change tracker can make a unit of work concise. It can also hide extra queries or retain more objects than intended. Knowing when to use no-tracking queries, explicit SQL, or a transaction remains part of the job.

## Roslyn Analyzers

[Roslyn analyzers](https://learn.microsoft.com/en-us/visualstudio/code-quality/roslyn-analyzers-overview) inspect C# code during builds and in the editor. Teams can write rules in C# to flag patterns that the type system alone does not express, and can provide code fixes alongside diagnostics.

Suppose a team wants every public endpoint to carry a specific authorization attribute. An analyzer can check a project's syntax and symbols and report a diagnostic as the endpoint is written. It cannot replace an integration test of the policy's actual behavior.

Rust has Clippy for a wide range of lints, and projects can use tools such as [Dylint](https://github.com/trailofbits/dylint) for custom lints. Custom compiler-integrated lints have their own toolchain and maintenance considerations. Neither ecosystem is without static analysis.

The useful agent loop is straightforward: write code, run the analyzer, read the diagnostic, and fix the code. A precise diagnostic is much easier to act on than a vague instruction in a long prompt.

### Generating code

C# source generators use Roslyn to add source during compilation. They can reduce repetitive code for logging, serialization, and other patterns. Generated code is still code that needs a contract and tests.

Rust has powerful procedural macros for deriving implementations and transforming syntax. They run at compile time and are central to many Rust libraries. I would not present source generation as a capability unique to C#.

::: tip Idiomatic Rust: Derive or use a macro
When repetitive implementation follows a Rust type, a derive macro can generate it at compile time. Prefer the language's traits and macros over trying to reproduce a C# partial class.
:::

Generated code can complicate a build or a diagnostic in either language. Keep the generated boundary understandable, and avoid writing a generator for code that is simpler to maintain by hand.

## CSharpRepl and a Running Process

[CSharpRepl](https://fuqua.io/CSharpRepl/) is a C# command-line REPL. It is useful for checking a small expression or exploring an API without setting up a full application.

It also has a specialized [live process injection technique](https://fuqua.io/blog/2026/06/injecting-a-csharp-repl-into-a-running-net-process/) for inspecting and manipulating a running .NET process. That can help diagnose state that is difficult to reproduce after a restart. This is a diagnostic capability, not something every ordinary REPL session does automatically.

Access to a live process is powerful. Use an appropriate environment and permissions, and remember that evaluating code can change application state. A debugger, logs, traces, and a reproducible test remain useful tools in both languages.

Rust developers have debuggers and profiling tools too. The tradeoff is different: managed runtime metadata and C# evaluation can make some live inspection convenient, while Rust's native execution and static guarantees support a different set of workflows.

## Platform and Dependencies

The .NET platform includes a substantial base library, and ASP.NET Core provides first-party components for Kestrel, dependency injection, logging, authentication, and OpenAPI. EF Core is a separate first-party package family. Together they cover much of a typical HTTP application's starting stack.

Rust's standard library is intentionally smaller. A service often selects an async runtime, HTTP framework, serialization library, and database tooling from crates.io. That gives teams choice, but it also creates integration and maintenance decisions.

A first-party package is not automatically safe, and a third-party crate is not automatically risky. Review dependency provenance, update policy, transitive dependencies, and advisories in either ecosystem. Fewer independent choices can make a dependency inventory easier to manage; it does not remove supply-chain risk.

Cargo and NuGet both have lock or resolution mechanisms and automated update tooling. Pin and audit what your application actually deploys. An agent should not add a package simply because it found a plausible name.

## Performance, Capacity, and Throughput

C# can be fast enough for a lot of backend work. Rust also has excellent throughput and often gives tighter control over allocations and tail latency. The outcome depends on the workload and implementation, so let's look at a concrete comparison.

![HttpArena language comparison, November 27, 2026 snapshot](../assets/http-arena-language-comparison.png)

The chart is a November 27 snapshot. The table below uses the [HttpArena](https://http-arena.com/) HTTP/1.1 results captured on **December 11, 2026**. Baseline uses 4,096 connections. Latency-10K uses a target of 10,000 requests per second and 1,024 connections.

| Framework | Language | Baseline req/s | Baseline p99 | Baseline RAM | 10K p99 | 10K RAM |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Actix | Rust | 2,905,625 | 2.46 ms | 384 MiB | 107 µs | 300 MiB |
| Axum | Rust | 1,080,638 | 6.68 ms | 192 MiB | 102 µs | 82 MiB |
| Fiber | Go | 2,676,194 | 3.41 ms | 358 MiB | 105 µs | 283 MiB |
| Carter | C# | 1,307,998 | 8.66 ms | 409 MiB | 118 µs | 145 MiB |
| Elysia | TypeScript | 1,446,994 | 8.58 ms | 1.9 GiB | 660 µs | 1.7 GiB |
| Spring Boot | Java | 259,473 | 16.10 ms | 2.5 GiB | 184 µs | 510 MiB |
| FastAPI | Python | 298,664 | 21.30 ms | 4.9 GiB | 590 µs | 4.9 GiB |

Actix leads this selection on baseline throughput. Carter reaches about 1.3 million requests per second in baseline; its 145 MiB measurement belongs to the separate Latency-10K run, which served 9,979 requests per second. Axum uses 82 MiB in that latency run, while Actix uses 300 MiB. The data does not support a blanket memory ranking for these implementations.

The benchmark is useful for identifying candidates, not for predicting your cloud bill. CPU limits, payloads, TLS, database waits, connection patterns, garbage collection, and deployment choices can all change the result. Measure the application you intend to run.

Rust's absence of a garbage collector avoids GC pauses, which can help predictable p99 latency. It does not promise identical latency under all load: scheduling, contention, allocation, and network behavior still matter. C# offers controls and deployment choices of its own, with managed memory as a different tradeoff.

## From Request to Database

A CRUD endpoint is a useful place to compare the amount of work around the business logic. In both stacks, the application needs routing, validation, data access, and an HTTP response. Here are sketches of the routing shape, leaving database setup out of view:

<CodeSplitter>
  <template #left>

```rust{3-5}
use axum::{Router, routing::get};

let app = Router::new().route(
    "/health", get(|| async { "ok" }),
);
```

  </template>
  <template #right>

```csharp{2}
var app = WebApplication.Create();
app.MapGet("/health", () => "ok");
app.Run();
```

  </template>
</CodeSplitter>

The Rust sketch uses the third-party Axum crate. The C# sketch uses ASP.NET Core's minimal API, available through the web SDK. Both still need configuration, tests, and a deployment target.

The interesting part of a real endpoint is usually not the route declaration. What happens when a record is missing? Who can edit it? Is the update atomic? An agent can produce plausible code for all three and still pick the wrong rule.

Give the agent an explicit contract. Include an example of an authorized request, a missing record, and a rejected update. Then check the implementation against those cases, including the status codes and database effects.

### Query translation is a boundary

LINQ expressions can execute in memory or become database queries, depending on the source and operations. For an EF Core query, the provider translates supported expressions when the query is executed. The distinction matters when an agent adds a method that the provider cannot translate.

```csharp
var query = db.Candidates
  .Where(c => c.PositionId == positionId)
  .OrderBy(c => c.Name);

var rows = await query.ToListAsync(ct);
```

Here `query` describes the query; `ToListAsync` executes it. If a developer materializes rows too early, later filtering may happen in memory and pull more data across the network. Inspect the SQL and test with representative data volumes.

Rust's SQL libraries have boundaries too. SQLx queries need to match the selected database and schema. A compile-time checked query is helpful, but migrations and permissions can still differ between environments.

### Errors need a contract

A client benefits from a stable error response regardless of implementation language. Rust often expresses recoverable errors in `Result`; C# applications commonly use exceptions and translate expected cases to HTTP results.

<CodeSplitter>
  <template #left>

```rust{1}
fn find(id: u32) -> Option<String> {
    (id == 1).then(|| "Ada".to_owned())
}
```

  </template>
  <template #right>

```csharp{1}
string? Find(uint id) {
  return id == 1 ? "Ada" : null;
}
```

  </template>
</CodeSplitter>

::: tip Idiomatic Rust: Make absence explicit
Return `Option<T>` for a missing value and `Result<T, E>` for a recoverable failure. A caller can match either type or propagate a compatible error with `?`.
:::

A missing row, a validation failure, and a database outage should not all become the same generic response. Decide which information belongs in the client response and which belongs in logs. Tests should cover the mapping.

### Review generated migrations

A migration can compile and still be destructive. Renaming a property might look like a drop and add, depending on the tooling and model. Read generated operations, test them on representative data, and plan a rollback or recovery path where appropriate.

An agent can draft the migration and its tests. A human who understands the data should review what happens to existing rows and application versions during deployment. That review is part of the inner loop for production work, even if it takes longer than a compiler pass.

## The Cost of a Change

Performance is only one part of operating a service. A team also pays for builds, code review, incident response, upgrades, onboarding, and the time needed to change business rules.

For a data-heavy API, I would start by asking how the team will model transactions and test migrations. If C# and EF Core remove routine wiring, that time can go into the actual product. If Rust's ownership or latency profile is a requirement, those benefits can justify a longer build loop.

Do not turn this into a rule that one language must own every service. A Rust data plane and a C# business API can communicate over a well-defined protocol. That does add operational boundaries, so split them when the benefit is real.

## Giving an Agent a Good Workspace

Document the build and test commands next to the code. Keep the fastest meaningful check easy to run, and explain which tests need a database or external credentials. The same advice applies to a human joining the project.

Make type and analyzer diagnostics actionable. A rule should explain what is wrong and how to fix it, rather than merely rejecting a pattern. A rule with too many false positives will eventually be ignored.

Give the agent examples of the patterns already used in the repository. A small working endpoint, migration, and test can be more useful than a long abstract style guide. Review the example periodically so it does not teach a deprecated pattern.

Keep secrets out of prompts, logs, and test fixtures. Give automated tools only the access needed for the task, and treat their changes like any other code review. Fast generation makes the feedback loop shorter; it does not remove responsibility for the result.

## Choosing for the Work

For systems programming, a small native binary, or a service with strict latency and memory requirements, I would take Rust's control and compiler checks seriously. It is already a strong choice for agent-assisted work.

For an application dominated by CRUD, a fast incremental build, managed object model, and first-party web and data tooling can make C# attractive. The balance depends on the team and the workload, not on which language an agent can type fastest.

Try the same representative task in both stacks. Record build time, test time, operational requirements, and review effort. Then use the results from *your* repository to guide the decision.

## Read More

- [Foundations of Agent Friendly Codebases](https://chrlschn.dev/blog/2026/09/foundations-of-agent-friendly-codebases/)
- [The Unexpected AI Stack: C# + .NET (Part 1; Intro)](https://chrlschn.dev/blog/2026/08/the-unexpected-ai-stack-csharp-dotnet-part-1/)
- [The Unexpected AI Stack: C# + .NET (Part 2; Scaffolding for AI, Aspire, CSharpRepl)](https://chrlschn.dev/blog/2026/08/the-unexpected-ai-stack-csharp-dotnet-part-2/)
- [The Unexpected AI Stack: C# + .NET (Part 3; OpenAPI, Wiring FE-BE, and CSharpRepl Skill)](https://chrlschn.dev/blog/2026/08/the-unexpected-ai-stack-csharp-dotnet-part-3/)
- [Axum vs Minimal API](./intermediate/axum-vs-minimal-api.md)
- [Actix vs Controller API](./intermediate/actix-vs-controller-api.md)
- [Databases and ORMs](./intermediate/databases-and-orms.md)
- [Getting Started](./getting-started.md)
