# Structs, Traits, and Classes

C# offers a full object-oriented model with `class`, `record`, `struct`, and `interface` types. Classes support single inheritance, and primary constructors can put constructor parameters on a type declaration. The garbage collector manages memory, while `IDisposable` and `using` provide timely cleanup for resources such as file handles.

Rust instead combines a `struct` for data, an `impl` block for methods, and traits for shared behavior. It has no class inheritance, so composition and trait implementations provide the usual ways to build on existing behavior. Values are dropped when their owners go out of scope; a type can implement `Drop` when it needs custom cleanup.

::: tip Idiomatic Rust: Composition over inheritance
Put shared behavior in a trait and hold other values as fields in a struct. Implement the trait for each type that needs that behavior.
:::

## Basic Types

A struct declares its fields. An associated function commonly named `new` constructs a value, and methods take a form of `self` as their first parameter.

<CodeSplitter>
  <template #left>

```rust{1-4}
struct User {
    name: String,
    age: u32,
}
```

  </template>
  <template #right>

```csharp{1-4}
class User(string name, uint age) {
  public string Name { get; } = name;
  public uint Age { get; } = age;
}
```

  </template>
</CodeSplitter>

A C# class is a reference type. A Rust struct is a value; moving it transfers ownership, while borrowing it gives temporary access without transferring ownership. A Rust value may live on the stack, inside another value, or behind a pointer such as `Box<T>`.

## Constructors and Methods

Rust does not have a special constructor keyword. `new` is a convention for an associated function, and `Self` names the type being implemented.

<CodeSplitter>
  <template #left>

```rust{2-4}
impl User {
    fn new(name: String, age: u32) -> Self {
        Self { name, age }
    }

    fn name(&self) -> &str {
        &self.name
    }
}
```

  </template>
  <template #right>

```csharp{2-3}
class User(string name, uint age) {
  public string Name { get; } = name;
  public uint Age { get; } = age;
}

var user = new User("Ada", 31);
```

  </template>
</CodeSplitter>

Call the Rust constructor with `User::new(String::from("Ada"), 31)`. `&self` borrows the instance, so reading the name does not consume it. The returned reference is tied to the borrow of `self`.

Other common receivers are `&mut self`, which borrows the value exclusively for mutation, and `self`, which takes ownership. A consuming method can return a transformed value without leaving an invalid object behind.

<CodeSplitter>
  <template #left>

```rust{2-4}
impl User {
    fn birthday(&mut self) {
        self.age += 1;
    }
}
```

  </template>
  <template #right>

```csharp{2-4}
class User {
  public uint Age { get; private set; }
  public void Birthday() {
    Age++;
  }
}
```

  </template>
</CodeSplitter>

The Rust caller needs a mutable binding or another mutable reference to call `birthday`. C# controls mutation through accessibility and its type system, but it does not enforce Rust's exclusive borrow rule.

## Visibility

Rust fields and methods are private to their module by default. `pub` exposes an item, while `pub(crate)` restricts it to the crate. Making a struct public does not automatically make its fields public.

<CodeSplitter>
  <template #left>

```rust{1-4}
pub struct User {
    name: String,
    pub age: u32,
}
```

  </template>
  <template #right>

```csharp{1-4}
public class User {
  private string name = "Ada";
  public uint Age { get; set; }
}
```

  </template>
</CodeSplitter>

Private fields let a constructor maintain invariants. A method can expose a borrowed view, compute a value, or reject an invalid update. In C#, properties provide a convenient syntax for that boundary; Rust generally uses methods.

## Derived Behavior and Records

Rust derives implementations of common traits when all required fields support them. `Debug` is for developer-facing formatting, `Clone` makes an explicit copy, and `PartialEq` provides equality comparisons.

<CodeSplitter>
  <template #left>

```rust{1}
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    age: u32,
}
```

  </template>
  <template #right>

```csharp{1}
record User(string Name, uint Age);

var ada = new User("Ada", 31);
var older = ada with { Age = 32 };
```

  </template>
</CodeSplitter>

A C# record synthesizes value-oriented equality and supports `with` expressions. A derived Rust `Clone` clones each field according to that field's `Clone` implementation. That does not guarantee an independent deep copy: `Arc<T>::clone`, for example, shares the allocation.

Rust's derived `PartialEq` compares fields, and a type can implement it manually. Floating-point `NaN` explains why `PartialEq` is distinct from `Eq`: not every equality relation is reflexive.

## Traits and Interfaces

A trait declares behavior a type can implement. Like a C# interface, it can provide default method bodies. Rust trait implementations are separate from the type definition.

<CodeSplitter>
  <template #left>

```rust{1-3}
trait Notify {
    fn notify(&self) -> String;
}

impl Notify for User {
    fn notify(&self) -> String {
        format!("Hello, {}", self.name)
    }
}
```

  </template>
  <template #right>

```csharp{1-3}
interface INotify {
  string Notify();
}

class User(string name) : INotify {
  public string Notify() => $"Hello, {name}";
}
```

  </template>
</CodeSplitter>

Traits can also declare associated types and constants. Implementations must obey Rust's coherence rules: in general, the trait or a type involved must be local to the current crate. This prevents independent crates from providing conflicting implementations.

A trait method is available through method-call syntax when the trait is in scope, subject to normal visibility rules. Trait bounds tell generic code which operations it may use.

## Composition Instead of Inheritance

::: tip Idiomatic Rust: No class inheritance
Rust has no class inheritance. Put shared state in a field, delegate behavior to it, and use a trait for the contract. An enum works well when the set of alternatives is closed.
:::

<CodeSplitter>
  <template #left>

```rust{1-4}
struct Contact {
    name: String,
}
struct Employee {
    contact: Contact,
}
```

  </template>
  <template #right>

```csharp{1-4}
class Contact(string name) {
  public string Name { get; } = name;
}
class Employee(string name) : Contact(name) {
}
```

  </template>
</CodeSplitter>

An `Employee` is not automatically a `Contact` in Rust. Access its `contact` field, provide forwarding methods, or implement a shared trait. This makes delegation explicit and avoids a base-class layout dependency.

C# abstract classes can hold shared state, constructors, and abstract or virtual methods. A Rust trait supplies shared behavior, but it cannot contain instance fields. Put those fields in a composed struct.

## Static and Dynamic Dispatch

A generic parameter or `impl Trait` uses static dispatch. Rust generally monomorphizes the function for each concrete type used, allowing the compiler to optimize calls with knowledge of that type.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn send(item: &impl Notify) {
    println!("{}", item.notify());
}
```

  </template>
  <template #right>

```csharp{1-3}
static void Send<T>(T item)
  where T : INotify {
  Console.WriteLine(item.Notify());
}
```

  </template>
</CodeSplitter>

C# generics are reified by the CLR, which may share code across reference type instantiations and specialize value types. Rust's generated code may also be optimized or shared by later compiler stages. Neither language promises a particular final machine-code layout.

A trait object uses dynamic dispatch. A reference to `dyn Notify` carries a pointer to the value and metadata used to find its implementation's methods. The trait must be dyn-compatible.

<CodeSplitter>
  <template #left>

```rust{1-3}
fn send(item: &dyn Notify) {
    println!("{}", item.notify());
}
```

  </template>
  <template #right>

```csharp{1-3}
static void Send(INotify item) {
  Console.WriteLine(item.Notify());
}
```

  </template>
</CodeSplitter>

Use `Box<dyn Notify>` for an owned trait object when values of different concrete types need to live in one collection. A borrowed `&dyn Notify` does not allocate by itself. Dynamic dispatch can prevent some inlining, but it also avoids a separate generic instantiation for each caller type.

## Closed Alternatives

An enum stores one of a fixed set of variants. A `match` dispatches by variant and is checked for exhaustiveness. Unlike a trait object, adding another implementation from a downstream crate is not an option unless the enum itself is changed.

```rust
enum Transport {
    Car { seats: u8 },
    Bicycle,
}

impl Transport {
    fn seats(&self) -> u8 {
        match self {
            Self::Car { seats } => *seats,
            Self::Bicycle => 1,
        }
    }
}
```

Choose a trait when callers should supply new implementations. Choose an enum when you own the alternatives and want exhaustive handling. Composition works with either choice.

## Associated Functions and Constants

An associated function belongs to a type but has no `self` receiver. `User::new` is one example. Associated constants are useful for values shared by every instance.

```rust
struct RetryPolicy {
    attempts: u32,
}

impl RetryPolicy {
    const DEFAULT_ATTEMPTS: u32 = 3;

    fn standard() -> Self {
        Self {
            attempts: Self::DEFAULT_ATTEMPTS,
        }
    }
}
```

Use `RetryPolicy::standard()` to call the function. Rust does not insert a hidden receiver or run a constructor automatically when fields are initialized.

### Fallible Construction

A constructor can return `Result` when an invariant may fail. This keeps invalid values out of later code without throwing an exception for an expected input error.

```rust
struct Port(u16);

impl Port {
    fn new(value: u16) -> Result<Self, &'static str> {
        if value == 0 {
            return Err("port must be nonzero");
        }
        Ok(Self(value))
    }
}
```

The tuple struct keeps its field private within its module. Provide an accessor if callers need to read the number. In a real API, a dedicated error type can carry more context than a string.

::: tip Idiomatic Rust: Report construction failures
Return `Result<Self, E>` from a fallible constructor. Callers can handle the error or propagate it with `?`.
:::

## Trait Defaults

A default method can be built from required methods. An implementation may override it when the default is not suitable.

```rust
trait Named {
    fn name(&self) -> &str;

    fn greeting(&self) -> String {
        format!("Hello, {}", self.name())
    }
}
```

The default uses only the trait's public contract. It cannot reach arbitrary fields on implementors. This is one reason composition and small traits fit together well.

### Associated Types

An associated type names a type selected by the implementation. `Iterator` uses one for its item type:

```rust
struct Counter(u32);

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.0;
        self.0 += 1;
        Some(current)
    }
}
```

This example is an unbounded iterator until integer overflow becomes relevant. A production counter should decide how to handle its upper bound. The important part here is that the implementation selects `Item` once for `Counter`.

A generic trait parameter is useful when a type may implement the same trait for multiple parameter types. Associated types and generic parameters both express relationships, but they place the choice in different parts of the API.

## Ownership and Shared State

Deriving `Clone` does not turn a struct into a reference type. Calling `clone` produces another value according to the fields' implementations. A `String` is cloned into a separate owned string; an `Arc<T>` clone shares its allocation.

```rust
use std::sync::Arc;

let name = Arc::new(String::from("Ada"));
let another = Arc::clone(&name);
assert_eq!(name.as_str(), another.as_str());
```

`Arc` manages shared ownership across threads. It does not make arbitrary mutation safe; use an appropriate synchronization primitive when shared mutation is required. A C# reference assignment also shares the object, but garbage collection handles its lifetime.

### Copy Types

Small values made entirely of `Copy` fields can derive `Copy` as well as `Clone`. Assignment then copies the value instead of moving it.

```rust
#[derive(Clone, Copy, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

let first = Point { x: 1, y: 2 };
let second = first;
assert_eq!(first, second);
```

A type that owns a `String` cannot implement `Copy`. That restriction stops implicit duplication of resources that require explicit ownership management.

## API Boundaries

Public fields make construction convenient, but they also make field types part of the public API. Private fields plus constructors and accessors give the implementation room to change and provide a place for validation.

An `impl` block can appear in a different module from another block for the same local type. That is useful for organization, though all methods still belong to the same type. Rust has no C# partial class feature for combining class declarations.

::: tip Idiomatic Rust: Organize behavior with `impl`
Keep one struct definition and split methods into `impl` blocks where useful. Use modules for larger boundaries, and traits for behavior shared across types.
:::

## Equality and Identity

A derived `PartialEq` compares the values of fields. It does not ask whether two values occupy the same address. C# class equality defaults to reference identity unless a type changes that behavior; records provide value-oriented equality.

When a Rust type holds a handle to shared state, decide whether equality should compare the handle's target, the identity of the allocation, or some domain identifier. An explicit implementation can express that choice.

```rust
#[derive(PartialEq)]
struct UserId(u64);

let first = UserId(42);
let second = UserId(42);
assert!(first == second);
```

## Resource Cleanup: Drop vs IDisposable

Rust ties resource cleanup to ownership via the `Drop` trait (RAII): when a value goes out of scope, `drop` runs deterministically. C# relies on garbage collection for memory, so non-memory resources (database connections, file handles, locks) implement `IDisposable` (or `IAsyncDisposable`) and require an explicit `using` (or `await using`) declaration to guarantee deterministic cleanup at scope exit.

<CodeSplitter>
  <template #left>

```rust{5-9,12-14}
struct DbConn {
    server: String,
}

impl Drop for DbConn {
    fn drop(&mut self) {
        println!("Closing {}", self.server);
    }
}

fn query() {
    let _conn = DbConn {
        server: "db-a".into(),
    };
} // drop() runs automatically here
```

  </template>
  <template #right>

```csharp{1-2,8}
class DbConn(string server) : IDisposable {
  public void Dispose() {
    Console.WriteLine($"Closing {server}");
  }
}

void Query() {
  using var conn = new DbConn("db-a");
  // ...use conn...
} // Dispose() runs automatically here
```

  </template>
</CodeSplitter>

::: warning Don't forget `using` in C#
Omitting `using` in C# compiles without error (unless a Roslyn analyzer such as `CA2000` is enabled), leaving the resource open until the garbage collector runs a finalizer or the process exits. See Microsoft's [Resource Management](https://microsoft.github.io/rust-for-dotnet-devs/latest/resource-management/index.html) chapter for more detail.
:::

## Run the Example

Run the [structs and traits example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b12_structs_traits.rs) with `cargo run -p guide-examples --example b12_structs_traits`.
