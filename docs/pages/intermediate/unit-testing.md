# Unit Testing

Rust puts testing close to the code. Mark a function with `#[test]` and run `cargo test`; unit tests commonly live beside the implementation in a `#[cfg(test)] mod tests`. Integration tests go in the crate's `tests/` directory and exercise its public API, while documentation examples can run as doc-tests. The built-in test runner is a useful starting point before adding any dependencies.

The ecosystem adds options for larger suites and parameterized cases: `cargo-nextest` is an alternative test runner, and `rstest` supplies fixtures and case-based tests. The companion `testing-example` crate demonstrates ordinary tests, Tokio async tests, rstest cases, and a documentation test.

.NET usually keeps tests in a separate test project and runs them with `dotnet test`. Teams can choose TUnit, xUnit, NUnit, or MSTest, alongside rich assertion and mocking libraries. The examples on this page use TUnit; the test-project boundary is a practical difference when moving between the two ecosystems.

## Running tests

From the repository root, run the testing crate with Cargo. TUnit tests run through the .NET test tooling configured by the C# project.

<CodeSplitter>
<template #left>

```rust{1}
// cargo test -p testing-example
#[test]
fn arithmetic() {
    assert_eq!(2 + 2, 4);
}
```

</template>
<template #right>

```csharp{1}
// dotnet test
[Test]
public async Task Arithmetic() {
  await Assert.That(2 + 2).IsEqualTo(4);
}
```

</template>
</CodeSplitter>

Cargo compiles and runs the crate’s unit tests and documentation tests. Test output is normally captured and shown for failures.

## A test module

The companion crate keeps unit tests beside the code they exercise. `cfg(test)` compiles the module for test builds.

<CodeSplitter>
<template #left>

```rust{1}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_is_visible() {
        let name = "Ada Lovelace";
        assert_eq!(name, "Ada Lovelace");
    }
}
```

</template>
<template #right>

```csharp{1}
public class CandidateTests {
  [Test]
  public async Task NameIsVisible() {
    var name = "Ada Lovelace";
    await Assert.That(name)
      .IsEqualTo("Ada Lovelace");
  }
}
```

</template>
</CodeSplitter>

`use super::*` gives the nested Rust module access to names in its parent. Unit tests can also exercise private items in that module.

## Testing the hiring domain

The companion crate checks whether a candidate meets a position’s experience requirement.

<CodeSplitter>
<template #left>

```rust{1}
let candidate = Candidate {
    name: "Ada".into(),
    years_of_experience: 5,
};
let position = Position::new("Engineer", 3);
assert!(candidate.qualifies_for(&position));
```

</template>
<template #right>

```csharp{1}
var candidate = new Candidate("Ada", 5);
var position = new Position("Engineer", 3);
await Assert.That(
  candidate.QualifiesFor(position)
).IsTrue();
```

</template>
</CodeSplitter>

The Rust assertion takes a boolean. `assert_eq!` is useful when both actual and expected values should appear in the failure output.

## Parameterized cases

The crate uses `rstest` to generate a test for each case. TUnit has an `Arguments` attribute for passing values to a test.

<CodeSplitter>
<template #left>

```rust{1}
#[rstest]
#[case(2, 3, false)]
#[case(3, 3, true)]
#[case(4, 3, true)]
fn qualifies(
    #[case] years: u8,
    #[case] minimum: u8,
    #[case] expected: bool,
) {
    assert_eq!(years >= minimum, expected);
}
```

</template>
<template #right>

```csharp{1}
[Test]
[Arguments(2, 3, false)]
[Arguments(3, 3, true)]
[Arguments(4, 3, true)]
public async Task Qualifies(
  int years, int minimum, bool expected) {
  await Assert.That(years >= minimum)
    .IsEqualTo(expected);
}
```

</template>
</CodeSplitter>

The real Rust test constructs a `Candidate` and a `Position` for each row. The boundary cases show the rule more clearly than a single happy path.

## Async tests

The `#[tokio::test]` attribute creates a runtime for the async test. A normal `#[test]` does not itself run an async function.

<CodeSplitter>
<template #left>

```rust{1}
#[tokio::test]
async fn async_check() {
    let result = async { true }.await;
    assert!(result);
}
```

</template>
<template #right>

```csharp{1}
[Test]
public async Task AsyncCheck() {
  var result = await Task.FromResult(true);
  await Assert.That(result).IsTrue();
}
```

</template>
</CodeSplitter>

The companion async test awaits a qualification check. For real asynchronous I/O, await the operation under test before making the assertion.

## Expected failures

The companion crate checks that a blank position title panics with a specific message.

<CodeSplitter>
<template #left>

```rust{1}
#[test]
#[should_panic(
    expected = "title must not be empty"
)]
fn rejects_blank_title() {
    Position::new("  ", 0);
}
```

</template>
<template #right>

```csharp{1}
[Test]
public async Task RejectsBlankTitle() {
  await Assert.That(() =>
    new Position("  ", 0)
  ).Throws<ArgumentException>();
}
```

</template>
</CodeSplitter>

::: tip Idiomatic Rust: Return `Result` for recoverable errors
A panic indicates a broken assumption or an unrecoverable failure. For invalid input callers should handle, prefer a `Result` and test its `Err` variant.
:::

## Documentation tests

Rust code blocks in public documentation can be compiled and run by Cargo. The companion `display_name` method has a doctest.

<CodeSplitter>
<template #left>

```rust{1}
/// ```
/// use testing_example::Candidate;
/// let c = Candidate {
///     name: "Ada".into(),
///     years_of_experience: 5,
/// };
/// assert_eq!(c.display_name(), "Ada");
/// ```
fn example() {}
```

</template>
<template #right>

```csharp{1}
/// <summary>Returns the name.</summary>
public string DisplayName() => Name;
```

</template>
</CodeSplitter>

A doctest is compiled as a separate crate, so it uses the public API. C# XML documentation describes the method but is not itself a test runner.

## Test organization

Use unit tests for small behaviors and integration tests under a crate’s `tests/` directory for public APIs. Integration test files compile as separate crates, like doctests.

A test that returns `Result<(), E>` can use `?` for fallible setup. Prefer assertions about observable behavior over checks that repeat the implementation.

See the [companion crate](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/testing-example/src/lib.rs), the [Rust test guide](https://doc.rust-lang.org/book/ch11-00-testing.html), and the [TUnit documentation](https://tunit.dev/).

## Running a focused test

Cargo accepts a name filter after `cargo test`. This is handy while working on one behavior.

```shell
cargo test -p testing-example candidate_displays_name
```

To run only documentation tests, use `cargo test -p testing-example --doc`. To show captured output from successful tests, pass the test runner option after `--`.

```shell
cargo test -p testing-example -- --nocapture
```

Tests may run in parallel. Avoid relying on a particular execution order, and isolate shared files or other mutable resources.

## Asserting results

`assert!` checks a boolean expression. `assert_eq!` and `assert_ne!` compare values and print useful diagnostics when the comparison fails.

```rust
let actual = Some(3);
let expected = Some(3);

assert!(actual.is_some());
assert_eq!(actual, expected);
assert_ne!(actual, None);
```

The compared values need the appropriate equality and debug implementations for the equality assertions. Domain structs can often derive `PartialEq` and `Debug`.

For variants, `matches!` keeps the assertion focused on the shape of the value.

```rust
let result: Result<i32, &str> = Err("invalid");
assert!(matches!(result, Err("invalid")));
```

## Tests that return errors

A Rust test may return a `Result`. This allows fallible setup to use `?` and reports an error as a test failure.

```rust
#[test]
fn parses_a_number() -> Result<(), std::num::ParseIntError> {
    let value: i32 = "42".parse()?;
    assert_eq!(value, 42);
    Ok(())
}
```

This is useful when a test needs several fallible setup steps. A failure should still tell the reader which behavior was expected.

For a test of the error path itself, inspect the returned `Err` instead of propagating it away.

## Test doubles and boundaries

Small units are easiest to test when their dependencies have a clear boundary. A trait can describe the operation the unit needs, while a test supplies a small in-memory implementation.

Avoid copying an entire production service into a fake. Model the behavior the test needs and assert the outcome visible to the caller.

An integration test has a different job: it can exercise the wiring between real components. Keep external state isolated so one test does not change another test’s input.

::: tip Idiomatic Rust: Use traits at a boundary
A local trait can describe a dependency that production and test types both implement. A generic parameter or a trait object can carry that dependency into the code under test.
:::

TUnit also supports test data and lifecycle tools. Consult its documentation for the version used by your project before choosing a fixture scope.
