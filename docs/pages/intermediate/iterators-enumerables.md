# Iterators and Enumerables

A Rust `Iterator` is a stateful value that produces one item at a time. Its contract is small: `type Item` defines the item type, and `fn next(&mut self) -> Option<Self::Item>` pulls the next value or reports the end. `IntoIterator` describes values that can be turned into an iterator, including the values accepted by a `for` loop. Ordinary iterator adapters are zero-allocation state machines, though an iterator or its items can allocate when their implementation calls for it.

In C#, `IEnumerable<T>` provides an `IEnumerator<T>` that advances through a sequence. The pull model feels familiar, but the enumerable and its enumerator are distinct roles. A `yield return` method lets the C# compiler generate the state machine; `IAsyncEnumerable<T>` provides a corresponding way to consume asynchronous sequences.

::: tip Idiomatic Rust: Build an iterator
For a custom sequence, implement `Iterator` and keep its progress in a struct, or compose existing adapters. For asynchronous sequences, use a stream abstraction rather than expecting a synchronous iterator to wait for the next item.
:::

## The iterator contract

The core Rust trait has an associated item type and a `next` method. `None` signals that the iterator has no item to return on that call.

<CodeSplitter>
<template #left>

```rust{1}
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}
```

</template>
<template #right>

```csharp{1}
interface IEnumerator<T> {
  T Current { get; }
  bool MoveNext();
}
```

</template>
</CodeSplitter>

The C# interface shown here omits inherited members for clarity. `MoveNext` advances the enumerator; `Current` reads its current item.

## A custom iterator

This counter owns its state. Each call advances the state before returning the next value.

<CodeSplitter>
<template #left>

```rust{1}
struct Counter(u8);
impl Iterator for Counter {
    type Item = u8;
    fn next(&mut self) -> Option<u8> {
        if self.0 == 3 { return None; }
        self.0 += 1;
        Some(self.0)
    }
}
let values: Vec<_> = Counter(0).collect();
```

</template>
<template #right>

```csharp{1}
IEnumerable<int> Counter() {
  for (var i = 1; i <= 3; i++) {
    yield return i;
  }
}
var values = Counter().ToArray();
```

</template>
</CodeSplitter>

::: tip Idiomatic Rust: Build an iterator
Rust has no stable direct equivalent of C# `yield return` for ordinary iterator functions. Use an iterator adapter, `std::iter::from_fn`, or a type that implements `Iterator`.
:::

## IntoIterator and for loops

A Rust `for` loop calls `IntoIterator::into_iter` and then repeatedly calls `next`. A vector can produce owned items or borrowed items depending on what you pass.

<CodeSplitter>
<template #left>

```rust{1}
let names = vec![String::from("Ada")];
for name in &names {
    println!("{name}");
}
assert_eq!(names.len(), 1);
```

</template>
<template #right>

```csharp{1}
List<string> names = ["Ada"];
foreach (var name in names) {
  Console.WriteLine(name);
}
Console.WriteLine(names.Count);
```

</template>
</CodeSplitter>

Here `&names` yields borrowed strings. `for name in names` would instead consume the vector and yield owned strings.

## Laziness and consumption

Adapters such as `map` do no per-item work until something pulls items from the iterator.

<CodeSplitter>
<template #left>

```rust{1}
let values = [1, 2, 3];
let iter = values.iter().map(|n| n * 2);
let total: i32 = iter.sum();
```

</template>
<template #right>

```csharp{1}
int[] values = [1, 2, 3];
var query = values.Select(n => n * 2);
var total = query.Sum();
```

</template>
</CodeSplitter>

Rust’s `sum` consumes the iterator. For a fresh pass, create another iterator from the collection; a C# sequence may support another enumeration, depending on its source.

## Choosing a parameter

For an operation that only needs to visit values once, `impl IntoIterator<Item = T>` accepts several collection and iterator types. Use a slice such as `&[T]` when indexing or repeated passes matter.

An iterator can return `None` and later return `Some` unless it promises fused behavior. Use `fuse()` when a consumer needs permanent exhaustion.

Read the [Iterator trait](https://doc.rust-lang.org/std/iter/trait.Iterator.html), [IntoIterator](https://doc.rust-lang.org/std/iter/trait.IntoIterator.html), and the [runnable example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/i04_iterators.rs).

## Writing an iterator with a closure

For a small state machine, `from_fn` can be less ceremony than declaring a new type.

```rust
let mut current = 0;
let counter = std::iter::from_fn(move || {
    if current == 3 {
        return None;
    }
    current += 1;
    Some(current)
});

let values: Vec<_> = counter.collect();
assert_eq!(values, [1, 2, 3]);
```

The closure owns `current` because of `move`. Each call updates the same captured state.

The iterator is still lazy. Nothing increments `current` until a consumer asks for an item.

## Borrowing an iterator source

An iterator may borrow the collection it reads. Rust checks that the collection outlives the iterator.

```rust
let names = vec![String::from("Ada")];
let mut iter = names.iter();

assert_eq!(iter.next().map(String::as_str), Some("Ada"));
assert_eq!(iter.next(), None);

// The borrow ends after the iterator's last use.
assert_eq!(names.len(), 1);
```

While an iterator holds a shared borrow, code cannot mutate the borrowed vector in a conflicting way. This prevents invalidating references while they are in use.

For owned items, consume the vector with `into_iter`. For mutable access to each element, use `iter_mut`.

## Iterator size and repeatability

Some iterators know an exact remaining length; others can only offer bounds through `size_hint`. Do not assume every sequence can tell you its final length cheaply.

```rust
let mut iter = [10, 20, 30].into_iter();
assert_eq!(iter.size_hint(), (3, Some(3)));
assert_eq!(iter.next(), Some(10));
assert_eq!(iter.size_hint(), (2, Some(2)));
```

An iterator is its own advancing state. To repeat a pass over a reusable collection, ask the collection for another iterator.

Some iterators implement `Clone`, but cloning a particular iterator is a capability, not a guarantee of the `Iterator` trait.

## Asking for the next item

`next` takes `&mut self` because advancing changes iterator state. Bind the iterator as mutable when calling it directly.

```rust
let mut values = [1, 2].into_iter();
assert_eq!(values.next(), Some(1));
assert_eq!(values.next(), Some(2));
assert_eq!(values.next(), None);
```

A `for` loop handles those calls for you. It stops when the iterator returns `None`.
