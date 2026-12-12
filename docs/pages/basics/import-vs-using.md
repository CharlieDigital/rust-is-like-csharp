# use vs using

Rust builds an explicit module tree: `mod` declares modules, and `use` brings paths into scope. Items are private by default; `pub` exposes an item, while `pub(crate)` limits access to the current crate. Module declarations can load separate files, but the tree is established by the declarations rather than by filenames alone. Libraries often provide a `prelude` module with commonly used items for convenient imports.

C# uses logical `namespace` declarations to group types, and those namespaces do not have to match file paths. A `using` directive makes names available without qualification; `global using` applies across a compilation, and file-scoped namespaces reduce nesting within a file. Access modifiers such as `public` and `internal` control visibility separately from namespace organization.

Neither `use` nor `using` adds a dependency by itself. Cargo dependencies and .NET project or package references make external code available before a path or namespace can be brought into scope.

## Declare a module

A Rust `mod` declaration defines a module or loads its source file. `use` brings a path into scope. C# normally declares a namespace in the source file itself.

<CodeSplitter>
  <template #left>

```rust{1}
mod greetings {
    pub fn hello() {
        println!("Hello, Ada");
    }
}
use greetings::hello;
hello();
```

  </template>
  <template #right>

```csharp{1}
namespace Greetings {
  public static class Greeter {
    public static void Hello() {
      Console.WriteLine("Hello, Ada");
    }
  }
}
// using Greetings; belongs at file scope
```

  </template>
</CodeSplitter>

## Files and paths

`mod greetings;` in a crate root loads `src/greetings.rs` or `src/greetings/mod.rs`. The module declaration establishes the relationship; putting a file in the directory alone does not include it.

`crate::` starts at the current crate root. `super::` starts at the parent module. `self::` starts at the current module. These paths describe the module tree, not arbitrary filesystem paths.

## Visibility

Rust items are private by default. `pub` exposes an item, subject to the visibility of its ancestors. `pub(crate)` limits access to the crate; `pub(super)` limits access to the parent module and its descendants.

<CodeSplitter>
  <template #left>

```rust{1}
mod people {
    pub struct Person;
    pub(crate) fn count() -> usize { 1 }
    pub(super) fn label() -> &'static str {
        "Ada"
    }
}
```

  </template>
  <template #right>

```csharp{1}
namespace People {
  public class Person { }
  internal class Directory { }
}
```

  </template>
</CodeSplitter>

C# `internal` generally limits access to an assembly, with friend assemblies as an exception. Rust’s crate boundary is a compilation unit, so the two are useful analogies rather than exact equivalents.

## Import and alias

A `use` directive creates a local name. It does not change the original item’s visibility or add a dependency to the manifest. Aliases help when two modules export the same name.

<CodeSplitter>
  <template #left>

```rust{1}
use std::collections::HashMap;
use std::fmt::Result as FmtResult;
```

  </template>
  <template #right>

```csharp{1}
using System.Collections.Generic;
using Text = System.Text;
```

  </template>
</CodeSplitter>

## Re-export an API

A library can hide its internal layout and expose selected items from a convenient public path. `pub use` both imports and re-exports the item. Its target and the exposed path must be accessible.

<CodeSplitter>
  <template #left>

```rust{1}
mod model {
    pub struct Person;
}
pub use model::Person;
```

  </template>
  <template #right>

```csharp{1}
namespace Library {
  public class Person { }
}
```

  </template>
</CodeSplitter>

## Scope and global imports

Rust `use` applies in its containing scope. Child modules do not automatically inherit every name imported in a parent; use a suitable path or import it again.

C# `global using` applies across a compilation, and SDK implicit usings may add common namespaces. Rust has a prelude for common names, but no direct equivalent of a project-wide `global using` directive.

## Nested modules

A child can access private items of its ancestors, subject to Rust privacy rules. A parent cannot access a child’s private items unless the child exposes them. `pub(super)` is useful for a helper shared with the parent without exposing it to the whole crate.

Avoid glob imports when they make it hard to tell where a name comes from. They can be useful for a prelude or in tests, but explicit imports make public API dependencies easier to read.

## Run the example

The example uses a crate-visible function, a parent-visible helper, and a public re-export.

```shell
cargo run -p guide-examples --example b18_modules_visibility
```


## Paths from a crate root

Start with `crate::` when a path should make its origin clear.
For a sibling module, go through `super::` and then the sibling name.
A relative path is useful when moving a whole subtree together.

External crate names are also available in the external prelude.
The dependency must first be declared in `Cargo.toml`.
A `use` statement cannot download or declare that dependency.

## Public APIs and private layout

A public item inside a private module is not automatically reachable by its original path from another crate.
Re-export it from a public location when it belongs in the library API.
That lets the library reorganize its private modules without changing the exposed path.

Visibility also applies to fields.
A `pub struct` can have private fields and expose constructors or methods instead.
This gives its author room to preserve invariants.

## Imports in tests

A nested `tests` module can use `super::` to reach its parent.
An integration test is a separate crate and uses the library's public API.
That distinction makes integration tests useful for checking the public surface.

C# test projects commonly reference the assembly under test.
They may use friend assembly settings for internal access.
Keep those settings in mind when comparing access boundaries.

## Naming collisions

An alias gives one imported item a different local name.
It does not rename the original definition for other modules.
Use a qualified path when that makes the source clearer than an alias.

A C# alias likewise affects name lookup in its scope.
Neither form creates a new type.
