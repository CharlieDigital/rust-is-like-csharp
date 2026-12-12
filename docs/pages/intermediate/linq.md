# Iterators vs LINQ

Rust iterator chains and C# **LINQ** both let you describe a sequence of transformations without writing a loop for each step. Rust's `Iterator` adapters are lazy: `filter` and `map` build a chain, and a consumer such as `.collect()` runs it and materializes a collection. The compiler can optimize these zero-cost abstractions much like a handwritten loop, without intermediate collections for ordinary adapter chains.

Ownership matters at the start of a Rust chain. `iter()` borrows elements, `iter_mut()` borrows them mutably, and `into_iter()` obtains an iterator whose item type depends on the receiver (for a `Vec`, it moves the elements). Choose the form that matches what the rest of the code needs.

LINQ offers fluent methods and query syntax. Queries over `IEnumerable<T>` generally use deferred execution, while `IQueryable<T>` providers receive expression trees that EF Core can translate into SQL. A Rust iterator chain runs in the program; it is not automatically a database query.

## Borrowing a sequence

Start with a collection of names. Rust’s `iter` borrows the elements, so the vector remains available after the chain finishes.

<CodeSplitter>
<template #left>

```rust{1}
let names = vec!["Ada", "Alan", "Didi"];
let count = names.iter().count();
assert_eq!(count, 3);
```

</template>
<template #right>

```csharp{1}
string[] names = ["Ada", "Alan", "Didi"];
var count = names.Count();
Console.WriteLine(count);
```

</template>
</CodeSplitter>

The iterator yields `&&str` here because the vector stores `&str` values. In ordinary method calls, automatic dereferencing often makes that detail invisible.

## Filtering

A predicate keeps matching elements. Rust calls the operation `filter`; LINQ calls it `Where`.

<CodeSplitter>
<template #left>

```rust{1}
let names = ["Ada", "Alan", "Didi"];
let selected: Vec<_> = names.iter()
    .filter(|name| name.starts_with('A'))
    .collect();
```

</template>
<template #right>

```csharp{1}
string[] names = ["Ada", "Alan", "Didi"];
var selected = names
  .Where(name => name.StartsWith("A"))
  .ToArray();
```

</template>
</CodeSplitter>

`filter` receives a reference to each iterator item. With `.iter()`, that means another layer of borrowing; the closure can still call `starts_with` directly.

## Projecting

Use `map` to transform each item. The equivalent LINQ operator is `Select`.

<CodeSplitter>
<template #left>

```rust{1}
let names = ["Ada", "Alan"];
let lengths: Vec<_> = names.iter()
    .map(|name| name.len())
    .collect();
```

</template>
<template #right>

```csharp{1}
string[] names = ["Ada", "Alan"];
var lengths = names
  .Select(name => name.Length)
  .ToArray();
```

</template>
</CodeSplitter>

Rust string length counts UTF-8 bytes. C# string length counts UTF-16 code units. Neither necessarily counts user-perceived characters.

## Flattening

`flat_map` maps each item to an iterable and visits the resulting items in order. LINQ calls this operation `SelectMany`.

<CodeSplitter>
<template #left>

```rust{1}
let teams = [vec!["Ada"], vec!["Alan"]];
let people: Vec<_> = teams.iter()
    .flat_map(|team| team.iter())
    .collect();
```

</template>
<template #right>

```csharp{1}
string[][] teams = [["Ada"], ["Alan"]];
var people = teams
  .SelectMany(team => team)
  .ToArray();
```

</template>
</CodeSplitter>

The inner iterators borrow their respective vectors. The collected references therefore cannot outlive the teams that own the vectors.

## Accumulating

Use `fold` when a running accumulator describes the answer. LINQ has the corresponding `Aggregate` operator.

<CodeSplitter>
<template #left>

```rust{1}
let values = [1, 2, 3];
let total = values.iter()
    .fold(0, |sum, n| sum + n);
assert_eq!(total, 6);
```

</template>
<template #right>

```csharp{1}
int[] values = [1, 2, 3];
var total = values.Aggregate(
  0, (sum, n) => sum + n);
```

</template>
</CodeSplitter>

For a simple sum, Rust also provides `sum`, and LINQ provides `Sum`. A seed gives `fold` a defined result even for an empty iterator.

## Finding an item

`find` stops at the first match. In Rust it returns an `Option`, which makes the missing case explicit.

<CodeSplitter>
<template #left>

```rust{1}
let names = ["Ada", "Alan"];
let found = names.iter()
    .find(|name| name.starts_with('A'));
assert_eq!(found, Some(&"Ada"));
```

</template>
<template #right>

```csharp{1}
string[] names = ["Ada", "Alan"];
var found = names.FirstOrDefault(
  name => name.StartsWith("A"));
```

</template>
</CodeSplitter>

::: tip Idiomatic Rust: Represent absence with `Option`
Match on `Some(value)` and `None`, or use an `Option` method. Rust does not use a null reference as the missing result.
:::

## Consuming a collection

Choose `into_iter` when the chain should take ownership of the elements. The original vector cannot be used afterward.

<CodeSplitter>
<template #left>

```rust{1}
let names = vec![String::from("Ada")];
let owned: Vec<String> = names
    .into_iter()
    .map(|name| name.to_uppercase())
    .collect();
```

</template>
<template #right>

```csharp{1}
List<string> names = ["Ada"];
var owned = names
  .Select(name => name.ToUpperInvariant())
  .ToList();
```

</template>
</CodeSplitter>

The C# list still exists after enumeration. Rust moves the vector into its iterator, which can move each `String` out without cloning it.

## Lazy evaluation

An iterator adapter describes work. A terminal operation such as `collect`, `count`, or `sum` drives the chain.

<CodeSplitter>
<template #left>

```rust{1}
let numbers = [1, 2, 3];
let doubled = numbers.iter()
    .map(|n| n * 2);
let result: Vec<_> = doubled.collect();
```

</template>
<template #right>

```csharp{1}
int[] numbers = [1, 2, 3];
var doubled = numbers.Select(n => n * 2);
var result = doubled.ToArray();
```

</template>
</CodeSplitter>

Both chains defer the projection. A Rust iterator is usually consumed by its terminal operation; an `IEnumerable<T>` can often be enumerated again, subject to its source.

## Choosing a collection

`collect` can build a `Vec`, a set, a map, or another type implementing `FromIterator`. Give the result a type when inference needs help.

```rust
use std::collections::HashSet;
let unique: HashSet<_> = [1, 1, 2].into_iter().collect();
assert_eq!(unique.len(), 2);
```

See the [runnable example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/i01_iterators_linq.rs) and the [iterator documentation](https://doc.rust-lang.org/std/iter/trait.Iterator.html).

## Borrowed, mutable, and owned items

A collection offers more than one way to make an iterator. Pick the one that matches the work you need to do.

```rust
let mut names = vec![String::from("Ada")];

// Read each string without taking ownership.
for name in names.iter() {
    println!("{name}");
}

// Modify each string in place.
for name in names.iter_mut() {
    name.push('!');
}

// Move the strings out of the vector.
let owned: Vec<String> = names.into_iter().collect();
assert_eq!(owned, ["Ada!"]);
```

After `into_iter`, the original vector has moved. If you only need to inspect it, borrow it instead.

A `for` loop over `&names` is often easier to read than spelling out `.iter()`. In an adapter chain, `.iter()` makes the borrowing choice visible.

## Short-circuiting

Some terminal operations stop as soon as they have an answer. That matters for long sequences and for predicates with side effects.

```rust
let values = [1, 3, 4, 8];

let any_even = values.iter().any(|n| n % 2 == 0);
let all_positive = values.iter().all(|n| *n > 0);
let first_even = values.iter().find(|n| *n % 2 == 0);

assert!(any_even);
assert!(all_positive);
assert_eq!(first_even, Some(&4));
```

`any` stops at the first true result, and `all` stops at the first false result. `find` returns the matching item rather than a boolean.

LINQ offers `Any`, `All`, and `FirstOrDefault`. Keep the difference between `Option` and a default value in mind when translating the last one.

## Fallible collection

An iterator can collect fallible operations into one `Result`. The first error ends the collection.

```rust
let input = ["1", "2", "3"];
let parsed: Result<Vec<i32>, _> = input
    .iter()
    .map(|value| value.parse::<i32>())
    .collect();

assert_eq!(parsed.unwrap(), vec![1, 2, 3]);
```

The type annotation asks `collect` for a result containing a vector. If parsing fails, the error is returned instead of a partially filled vector.

::: tip Idiomatic Rust: Propagate errors
In a fallible function, use `?` on the collected result instead of calling `unwrap`. That lets the caller decide how to handle invalid input.
:::

The `unwrap` above keeps the small successful example focused on the collection operation.

## Ordering and allocation

Iterator adapters usually keep their state on the stack and process items as they are requested. `collect` allocates when its destination collection needs storage.

Sorting is different: the values must be available together before they can be ordered. Collect into a vector first, then sort it.

```rust
let names = ["Didi", "Ada", "Alan"];
let mut sorted: Vec<_> = names.into_iter().collect();
sorted.sort();
assert_eq!(sorted, ["Ada", "Alan", "Didi"]);
```

The vector contains borrowed string slices in this example. Sorting moves those slices, not the text they point to.

LINQ’s `OrderBy` also needs to buffer items when the sequence is enumerated. It returns a deferred query; Rust’s `sort` changes the vector immediately.

## Enumerating positions

Use `enumerate` to attach a zero-based index to each item. This index counts items yielded by the iterator at that point in the chain.

```rust
let names = ["Ada", "Alan"];
for (index, name) in names.iter().enumerate() {
    println!("{index}: {name}");
}
```

Placing `enumerate` before a filter preserves the original positions. Placing it after the filter numbers only the remaining items.

That distinction matters when an index identifies a position in the original collection rather than a row in a displayed result.
