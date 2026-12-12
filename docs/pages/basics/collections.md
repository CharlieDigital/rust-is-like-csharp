# Collections

Rust and C# both provide typed collections for sequences, key-value pairs, and unique values. Rust's `Vec<T>` is a growable sequence; `std::collections` also provides `HashMap<K, V>`, `HashSet<T>`, `BTreeMap<K, V>` for sorted keys, and `VecDeque<T>` for work at both ends. Choose a collection based on how the data will be accessed.

C# offers `List<T>`, `Dictionary<TKey, TValue>`, and `HashSet<T>` in `System.Collections.Generic`, along with queues and stacks. Collection expressions such as `[...]` can initialize a collection when the target type is known. Immutable collections support updates that produce new collections, while frozen collections are built for repeated lookups after construction.

Ownership affects how Rust collections are used: inserting an owned value can move it, and a borrow can restrict mutation while the borrowed value is in use. C# collection variables usually hold references to managed objects, so aliases can refer to the same collection. Both approaches make the distinction between a collection and a view of its elements worth understanding.

## Grow a list

A `Vec<T>` and a `List<T>` store a growable sequence in contiguous storage. Adding elements can require a larger allocation and moving existing elements.

<CodeSplitter>
  <template #left>

```rust{1}
let mut names = vec!["Ada", "Alan"];
names.push("Charles");
```

  </template>
  <template #right>

```csharp{1}
List<string> names = ["Ada", "Alan"];
names.Add("Charles");
```

  </template>
</CodeSplitter>

`vec![]` constructs a vector. C# collection expressions use `[...]` and need a target type.

## Read a slice

A Rust slice borrows a contiguous range without owning its elements. A C# `ReadOnlySpan<T>` also provides a view over contiguous data without copying it.

<CodeSplitter>
  <template #left>

```rust
fn first(xs: &[i32]) -> Option<&i32> {
    xs.first()
}
```

  </template>
  <template #right>

```csharp
static int First(ReadOnlySpan<int> xs) =>
  xs[0];
```

  </template>
</CodeSplitter>

The Rust version handles an empty slice. The C# index throws for an empty span.

## Checked access

External indexes can fall outside a collection, so check them before access. Rust offers `get` to return absence as a value, while C# code can check the index before using it.

<CodeSplitter>
  <template #left>

```rust
let xs = vec![10, 20];
let value = xs.get(5);
assert_eq!(value, None);
```

  </template>
  <template #right>

```csharp
List<int> xs = [10, 20];
int? value = 5 < xs.Count
  ? xs[5] : null;
```

  </template>
</CodeSplitter>

Rust indexing with `xs[5]` panics. `get` returns an `Option`.

## Map keys to values

A map associates each key with a value, making lookup by key more direct than scanning a list. Inserting an existing key replaces its value in these examples.

<CodeSplitter>
  <template #left>

```rust
use std::collections::HashMap;
let mut scores = HashMap::new();
scores.insert("Ada", 10);
let score = scores.get("Ada");
```

  </template>
  <template #right>

```csharp
var scores = new Dictionary<string, int>();
scores["Ada"] = 10;
scores.TryGetValue("Ada", out var score);
```

  </template>
</CodeSplitter>

The Rust lookup returns a borrowed value inside an `Option`.

## Count with entry

Counting often needs to find a key, insert a default if it is missing, and update the result. Rust's entry API combines those steps through a single lookup.

<CodeSplitter>
  <template #left>

```rust
use std::collections::HashMap;
let mut counts = HashMap::new();
*counts.entry("Ada").or_insert(0) += 1;
```

  </template>
  <template #right>

```csharp
var counts = new Dictionary<string, int>();
counts.TryGetValue("Ada", out var count);
counts["Ada"] = count + 1;
```

  </template>
</CodeSplitter>

`entry` supports insertion or updates through one handle.

## Keep unique values

A set stores each value at most once, making it useful for membership checks and removing duplicates. Hash sets do not promise a sorted iteration order.

<CodeSplitter>
  <template #left>

```rust
use std::collections::HashSet;
let mut names = HashSet::new();
names.insert("Ada");
assert!(names.contains("Ada"));
```

  </template>
  <template #right>

```csharp
HashSet<string> names = ["Ada"];
bool found = names.Contains("Ada");
```

  </template>
</CodeSplitter>

Hash-based collections require compatible equality and hashing.

## Queue and stack

A deque supports efficient insertion and removal at both ends. That makes `VecDeque<T>` a useful queue, while C# provides a dedicated `Queue<T>`.

<CodeSplitter>
  <template #left>

```rust
use std::collections::VecDeque;
let mut queue = VecDeque::new();
queue.push_back("Ada");
assert_eq!(queue.pop_front(), Some("Ada"));
```

  </template>
  <template #right>

```csharp
var queue = new Queue<string>();
queue.Enqueue("Ada");
string name = queue.Dequeue();
```

  </template>
</CodeSplitter>

For a stack, use `Vec::push` and `Vec::pop`, or C# `Stack<T>`. Rust pops return `Option`.

::: tip Idiomatic Rust: borrow a slice
Accept `&[T]` for read-only sequence input. It works with vectors and arrays without taking ownership. C# `Span<T>` and `ReadOnlySpan<T>` also represent contiguous views, though their stack-only `ref struct` rules differ from Rust's borrow checker.
:::

## Run the Example

Run the [collections example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b06_collections.rs) with `cargo run -p guide-examples --example b06_collections`.

