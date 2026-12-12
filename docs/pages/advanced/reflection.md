# Reflection

C# retains rich CLR metadata in assemblies. With `typeof` or `GetType()`, code can inspect types at runtime; `GetProperties()` and attributes expose details that frameworks can use for serialization, dependency injection, and other conventions. That flexibility is useful when the types involved are not known until the program runs.

Rust does not retain a comparable general-purpose reflection model. Field names and struct layouts are not exposed as a standard runtime metadata API, and the compiler need not preserve source-level details for inspection. `std::any::Any` and `TypeId` support concrete type identification and downcasting, but cannot enumerate fields or methods. In .NET, source generators also move some metadata-driven work to compile time, which helps applications targeting Native AOT.

::: warning Idiomatic Rust: no runtime reflection
Describe behavior with traits, use derive macros to generate implementations from a type's syntax, or register types explicitly when runtime lookup is needed. For example, a Serde derive generates serialization code instead of asking a struct for its fields at runtime.
:::

## Type Identity

Start with the narrow feature Rust does have. `Any` supports testing a concrete type and attempting a downcast. In C#, `GetType()` returns a `Type` with much richer metadata.

<CodeSplitter>
  <template #left>

```rust{1,4-6}
use std::any::Any;

fn print_string(value: &dyn Any) {
    if let Some(text) =
        value.downcast_ref::<String>() {
        println!("{text}");
    }
}
```

  </template>
  <template #right>

```csharp{2-4}
void PrintString(object value) {
  if (value.GetType() == typeof(string)) {
    Console.WriteLine(value);
  }
}
```

  </template>
</CodeSplitter>

`Any` applies to `'static` types, so a value containing a non-static borrowed reference generally cannot be used through `Any`. The borrowed reference to the `Any` value itself does not have to be `'static`.

A failed downcast returns `None`; it does not reveal which fields the value has. Prefer a trait when the caller needs a known behavior. Repeated downcasts through a long list of types are often a sign that an enum or a trait would make the design clearer.

## `TypeId`

`TypeId::of::<T>()` provides an opaque identity for a type. It is useful for a type-indexed map, but it is not a stable identifier to store in a database or send over a network. Its ordering and hashes may vary between Rust releases.

<CodeSplitter>
  <template #left>

```rust{4-5}
use std::any::{Any, TypeId};

fn is_string(value: &dyn Any) -> bool {
    value.type_id() == TypeId::of::<String>()
}
```

  </template>
  <template #right>

```csharp{2}
bool IsString(object value) {
  return value.GetType() == typeof(string);
}
```

  </template>
</CodeSplitter>

C# can then use the resulting `Type` to ask for constructors, properties, methods, and attributes. Rust's `TypeId` has no such member list. A debug type name from `std::any::type_name` is also not a stable serialization format or a reflection API.

## Inspecting Properties

A C# program can iterate through public properties of a type. Rust cannot ask an arbitrary struct for the names and values of its fields at runtime. It can expose the information intentionally through a trait.

<CodeSplitter>
  <template #left>

```rust{1-3,7-10}
trait Describe {
    fn describe(&self) -> String;
}
struct Person {
    name: String,
}
impl Describe for Person {
    fn describe(&self) -> String {
        format!("name: {}", self.name)
    }
}
```

  </template>
  <template #right>

```csharp{1-3}
foreach (var property in
    typeof(Person).GetProperties()) {
  Console.WriteLine(property.Name);
}
```

  </template>
</CodeSplitter>

The Rust implementation is explicit. That may feel repetitive, but it also defines which information is public and how it is formatted. If many types need the same implementation, a derive macro can generate it from the struct declaration.

## Attributes and Derive Macros

C# attributes can be retained as metadata and read with reflection. A Rust attribute may be consumed by a compiler or procedural macro during compilation. It does not automatically become runtime metadata that a program can enumerate.

<CodeSplitter>
  <template #left>

```rust{1-2}
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Person {
    first_name: String,
}
```

  </template>
  <template #right>

```csharp{1,4-5}
[Obsolete("Use Person instead")]
class OldPerson { }

var attrs = typeof(OldPerson)
  .GetCustomAttributes(false);
```

  </template>
</CodeSplitter>

Serde's derive reads the type and its Serde attributes at compile time, then generates serialization code. The running program calls that code through a trait. It does not need to enumerate the field attributes at runtime.

If an application needs a runtime description, a derive macro can generate a static table of field names and accessors. That table contains only what the macro author chose to emit. A custom derive is a design choice, not a built-in reflection feature.

## Discovery and Registration

C# applications can scan assemblies for classes implementing an interface or carrying an attribute. That is convenient in a plugin-oriented application, though it also means startup behavior depends on which assemblies are loaded.

Rust programs can register implementations explicitly:

```rust
trait Handler {
    fn name(&self) -> &'static str;
    fn handle(&self);
}

struct Health;

impl Handler for Health {
    fn name(&self) -> &'static str {
        "health"
    }

    fn handle(&self) {
        println!("ok");
    }
}

let handlers: Vec<Box<dyn Handler>> = vec![Box::new(Health)];
for handler in handlers {
    println!("{}", handler.name());
    handler.handle();
}
```

A registry makes the extension points visible and testable. The trade-off is that someone must add each implementation to the list. A derive or build step can generate that list when manual registration becomes tedious.

Crates such as [`inventory`](https://docs.rs/inventory/) and [`linkme`](https://docs.rs/linkme/) provide distributed registration using linker-supported techniques. They are useful when modules should contribute entries without editing one central list. Check target support and linking behavior for your deployment; registration is still not general runtime reflection.

For plugins loaded after deployment, define an explicit boundary such as a stable C ABI or an out-of-process protocol. Ordinary Rust trait object layout is not a stable cross-version plugin ABI. C# assembly loading has its own versioning and isolation concerns, but its runtime metadata gives it a different set of tools.

## Dynamic Invocation

Reflection can invoke a C# method selected by name at runtime. Rust normally chooses behavior through a trait object, an enum match, or a map of named functions. The available operations and their input types are part of the interface.

```rust
use std::collections::HashMap;

fn hello() {
    println!("hello");
}

let mut actions: HashMap<&str, fn()> = HashMap::new();
actions.insert("hello", hello);
if let Some(action) = actions.get("hello") {
    action();
}
```

This is a small dispatch table, not reflection. It only contains the functions registered in the map. If operations have different inputs or errors, define a common request and response type rather than trying to call arbitrary signatures by string.

## Trimming and Native AOT

Runtime reflection is useful, but code that depends on members discovered only by name can be hard for a .NET trimmer to analyze. Native AOT may require annotations, explicit configuration, or source-generated alternatives to preserve the metadata and code an application needs.

That is a deployment trade-off, not a claim that reflection is always slow or always incompatible with AOT. Measure the actual path and follow the framework's guidance. See [reflection and trimming](https://learn.microsoft.com/en-us/dotnet/core/deploying/trimming/prepare-libraries-for-trimming) for the relevant .NET constraints.

Rust's explicit trait implementations and generated code make dependencies visible at compilation. They do not eliminate every binary-size or dynamic-loading issue. Linkers, crate features, and generated code still affect the resulting binary.

## When `Any` Is Useful

A heterogeneous cache can use `TypeId` as a key and `Box<dyn Any>` as a value. A successful downcast recovers the stored type. This is handy inside infrastructure where the type relationship is controlled, but callers should not have to guess the type associated with a key.

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

let mut values: HashMap<TypeId, Box<dyn Any>> = HashMap::new();
values.insert(TypeId::of::<u32>(), Box::new(42_u32));
let count = values
    .get(&TypeId::of::<u32>())
    .and_then(|value| value.downcast_ref::<u32>());
assert_eq!(count, Some(&42));
```

Keep the `TypeId` and the stored value in sync through a typed wrapper if this becomes a reusable API. Otherwise an insertion mistake will only show up as a failed downcast later.

## Try It

The [Any and TypeId example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a06_any_typeid.rs) checks a concrete type and downcasts it.

```bash
cargo run -p guide-examples --example a06_any_typeid
```

## Further Reading

- [`std::any`](https://doc.rust-lang.org/std/any/)
- [`TypeId`](https://doc.rust-lang.org/std/any/struct.TypeId.html)
- [System.Reflection](https://learn.microsoft.com/en-us/dotnet/api/system.reflection)
- [Rust procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html)

## Building a Typed Registry

A type-indexed registry can expose a typed insertion method and a typed lookup method. That hides the invariant connecting each key to its value inside the registry.

```rust
use std::any::{Any, TypeId};
use std::collections::HashMap;

#[derive(Default)]
struct Registry {
    entries: HashMap<TypeId, Box<dyn Any>>,
}

impl Registry {
    fn insert<T: Any>(&mut self, value: T) {
        self.entries.insert(TypeId::of::<T>(), Box::new(value));
    }

    fn get<T: Any>(&self) -> Option<&T> {
        self.entries.get(&TypeId::of::<T>())?.downcast_ref()
    }
}

let mut registry = Registry::default();
registry.insert(String::from("Ada"));
assert_eq!(registry.get::<String>().map(String::as_str), Some("Ada"));
```

The registry stores one value per concrete type. A second insertion for the same type replaces the first. If the application needs several values with the same type, use a different key or store a collection.

If the registry needs to cross threads, `Box<dyn Any>` alone is not enough to express the required thread-safety bounds. A design using `Box<dyn Any + Send + Sync>` also needs matching bounds on inserted values. Add those bounds when the use case calls for them, rather than assuming every value is safe to share.
