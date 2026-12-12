# Functions and Closures

Rust free functions and C# methods both accept typed parameters and return values, but their parameter rules tell different stories. A Rust parameter can take ownership with `T`, borrow immutably with `&T`, or borrow mutably with `&mut T`. The final expression in a Rust function can return a value without an explicit `return`.

C# organizes methods inside types and also supports local functions. Its `ref`, `in`, and `out` modifiers control how arguments are passed, while default and named parameters give callers more flexibility at the call site. Rust has no direct equivalent to C#'s optional or named arguments for ordinary functions.

Both languages support closures that capture their surroundings. C# lambdas can be used with delegates such as `Func<>` and `Action<>`; Rust describes how a closure can be called through the `Fn`, `FnMut`, and `FnOnce` traits. Captures and ownership matter when a closure outlives its original scope.

## Basics

Rust declares a function with `fn`. The return type follows `->`, and the final expression becomes the return value when it has no semicolon.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

let message = greet("Ada");
```

  </template>
  <template #right>

```csharp{1-3}
static string Greet(string name) {
  return $"Hello, {name}";
}

var message = Greet("Ada");
```

  </template>
</CodeSplitter>

A semicolon turns that final expression into a statement. Adding one after `format!(...)` would make the body return `()`, the unit type, instead of `String`. An explicit `return` is useful for early exits.

`&str` borrows text, so this function accepts string slices and references to owned `String` values without taking ownership. The returned `String` owns its contents.

### Statements and Expressions

An `if` is an expression in Rust when both branches produce compatible types. That makes a short function convenient to write without an explicit `return`.

<CodeSplitter>
  <template #left>

```rust{2-6}
fn label(age: u32) -> &'static str {
    if age >= 18 {
        "adult"
    } else {
        "minor"
    }
}
```

  </template>
  <template #right>

```csharp{2}
static string Label(uint age) {
  return age >= 18 ? "adult" : "minor";
}
```

  </template>
</CodeSplitter>

`'static` on these string literals means their contents remain available for the life of the program. It does not mean that every function returning a reference must return a static reference.

### Arguments and Returns

Arguments are passed by value in Rust. For a non-`Copy` value, that transfers ownership into the function. Passing a reference instead lets the caller retain ownership.

```rust
fn print_name(name: &str) {
    println!("{name}");
}

let name = String::from("Ada");
print_name(&name);
println!("Still mine: {name}");
```

An `&mut T` parameter allows exclusive mutable access for the duration of the borrow. C# has `ref`, `in`, and `out` parameters, but their rules and lifetime checks are different.

A function with no explicit return type returns `()`. C# uses `void` for a method that does not return a value. Rust's unit type is still a type and can appear in generic code.

## Closures

A closure uses vertical bars around its parameters. The compiler can infer their types from context. A block gives the closure room for multiple statements.

<CodeSplitter>
  <template #left>

```rust{1-3}
let greet = |name: &str| {
    format!("Hello, {name}")
};
println!("{}", greet("Ada"));
```

  </template>
  <template #right>

```csharp{1-3}
Func<string, string> greet = name => {
  return $"Hello, {name}";
};
Console.WriteLine(greet("Ada"));
```

  </template>
</CodeSplitter>

Each Rust closure expression has its own anonymous concrete type. The compiler knows that type, even though you cannot write its name in a function signature. Use a generic bound or a trait object when accepting one from a caller.

### Capturing the Environment

A closure can borrow values from its surrounding scope. Rust chooses how to capture each place based on how the closure uses it.

<CodeSplitter>
  <template #left>

```rust{2}
let prefix = String::from("Hello");
let greet = |name| format!("{prefix}, {name}");
println!("{}", greet("Ada"));
println!("{prefix}");
```

  </template>
  <template #right>

```csharp{2}
var prefix = "Hello";
Func<string, string> greet = name =>
  $"{prefix}, {name}";
Console.WriteLine(greet("Ada"));
```

  </template>
</CodeSplitter>

This Rust closure borrows `prefix` because it only reads it. It cannot outlive that borrow. C# captures variables in a closure environment whose lifetime is managed by the runtime; Rust checks the lifetime at compile time.

### `Fn`, `FnMut`, and `FnOnce`

These traits describe how a closure can be called, not three different closure syntaxes.

- `Fn` can be called through a shared reference. It is suitable for callbacks that do not require exclusive access to their captures.
- `FnMut` can be called through a mutable reference. It supports closures that mutate captured state.
- `FnOnce` can be called by consuming the closure. It includes closures that move a captured value out of their body.

Every closure implements `FnOnce`. A closure that can be called without consuming itself also implements `FnMut`; one that can be called through a shared reference also implements `Fn`. `Fn` does not promise pure behavior: interior mutability can still change state.

<CodeSplitter>
  <template #left>

```rust{2-4}
let mut count = 0;
let mut tick = || {
    count += 1;
};
tick();
tick();
```

  </template>
  <template #right>

```csharp{2-4}
var count = 0;
Action tick = () => {
  count++;
};
tick();
tick();
```

  </template>
</CodeSplitter>

The Rust closure needs mutable access to `count`, so its binding must be mutable when called. The borrow ends after its last use when the compiler can prove that is safe. These traits say nothing by themselves about thread safety; `Send` and `Sync` are separate requirements.

### `move`

A `move` closure takes ownership of captured values, or copies them when the captured value is `Copy`. This is useful when returning a closure or sending it to a thread.

<CodeSplitter>
  <template #left>

```rust{2}
let prefix = String::from("Hello");
let greet = move |name| {
    format!("{prefix}, {name}")
};
println!("{}", greet("Ada"));
```

  </template>
  <template #right>

```csharp{2}
var prefix = "Hello";
Func<string, string> greet = name =>
  $"{prefix}, {name}";
Console.WriteLine(greet("Ada"));
```

  </template>
</CodeSplitter>

After constructing the Rust closure, the original `prefix` binding cannot be used. `move` does *not* automatically make a closure `FnOnce` only. The body above merely reads the owned string, so it can still implement `Fn`.

Moving a reference into a closure does not extend the lifetime of the referenced value. For a spawned thread, move owned data into the closure when it needs to outlive the current scope.

## Higher-Order Functions

Functions can accept closures as arguments. Pick the least restrictive trait that fits how the function calls its callback. If it calls the callback repeatedly and permits captured mutation, `FnMut` is a good fit.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn apply_twice(mut f: impl FnMut()) {
    f();
    f();
}
```

  </template>
  <template #right>

```csharp{1-3}
static void ApplyTwice(Action action) {
  action();
  action();
}
```

  </template>
</CodeSplitter>

`impl FnMut()` is shorthand for a generic parameter with that bound. Rust normally specializes the generic function for each concrete closure type. This is static dispatch; a `&mut dyn FnMut()` provides dynamic dispatch when the indirection is useful.

A callback used only once can accept `impl FnOnce()`. That also accepts closures implementing `Fn` or `FnMut`, while allowing the caller to pass a closure that consumes a capture.

### Returning a Closure

Return-position `impl Fn` hides a single concrete closure type from callers:

```rust
fn multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |value| value * factor
}

let double = multiplier(2);
assert_eq!(double(21), 42);
```

The returned closure owns its copy of `factor`. Separate closure expressions have different concrete types, so branches that return different closures need another representation, such as an enum or `Box<dyn Fn(i32) -> i32>`.

A non-capturing closure can also coerce to a function pointer, `fn(i32) -> i32`. Function pointers cannot hold captured state. C# delegates can refer to methods or carry a closure target.

## Defaults, Named Arguments, and Overloads

C# supports default parameter values, named arguments, and overloads. Rust has no default function parameters, named arguments at call sites, or function overloading by parameter type.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn greet(name: &str, title: Option<&str>) {
    let title = title.unwrap_or("Friend");
    println!("Hello, {title} {name}");
}
greet("Ada", None);
```

  </template>
  <template #right>

```csharp{1-3}
static void Greet(
  string name, string title = "Friend") {
  Console.WriteLine($"Hello, {title} {name}");
}
Greet(name: "Ada");
```

  </template>
</CodeSplitter>

`Option<T>` makes absence explicit, but the caller still passes an argument. For several optional settings, an options struct with `Default` or a builder usually reads better than a long list of `None` values. Builders can validate combinations before producing the final value.

For accepting related input types, `impl Into<T>` can convert an argument into a chosen owned type. It is not arbitrary overload resolution, and it can introduce an allocation depending on the conversion. Separate, well-named functions are often clearer when operations have different behavior.

C# `params` can collect a variable number of arguments. In Rust, pass a slice (`&[T]`) or an iterator; a macro is another option when custom call syntax is worth the added complexity.

## Errors

Rust functions normally return `Result<T, E>` for recoverable errors. The `?` operator returns early on an error and converts it when an appropriate conversion exists.

::: tip Idiomatic Rust: Return errors explicitly
A `Result` in the signature tells the caller that the operation can fail. Use `match`, combinators, or `?` to handle it rather than relying on exceptions for routine failures.
:::

## Iterators and Callbacks

Iterator methods accept closures, so they are a natural place to see the call traits in practice. `map` transforms each item; `filter` keeps items whose predicate returns `true`.

```rust
let lengths: Vec<usize> = ["Ada", "Alan"]
    .iter()
    .map(|name| name.len())
    .collect();
assert_eq!(lengths, [3, 4]);
```

Iterators are lazy. Creating the pipeline does not traverse the array; `collect` consumes it and produces the vector. A `for` loop is often clearer when the job is a sequence of side effects.

### Closures and Threads

A thread can outlive the function that starts it. Move owned data into its closure, and join the thread when its result is needed:

```rust
let name = String::from("Ada");
let worker = std::thread::spawn(move || {
    format!("Hello, {name}")
});
let greeting = worker.join().unwrap();
assert_eq!(greeting, "Hello, Ada");
```

`spawn` requires a `Send + 'static` closure and result. `move` transfers the owned string here, but moving a short-lived reference would not make its referent live longer. `join` returns a `Result` because the thread can panic; production code can handle that error instead of calling `unwrap`.

### Calling a Function Pointer

A function item can coerce to a function pointer when its signature matches. This is useful for callbacks that do not need captured state.

```rust
fn increment(value: i32) -> i32 {
    value + 1
}
let operation: fn(i32) -> i32 = increment;
assert_eq!(operation(41), 42);
```

## Run the Example

Run the [functions example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b11_functions.rs) with `cargo run -p guide-examples --example b11_functions`.
