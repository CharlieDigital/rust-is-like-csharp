# Collections

I reach for a vector first, then choose a more specific collection when access patterns demand it.

## Grow a list

Both collections own a growable sequence.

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

A slice borrows a contiguous range.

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

External indexes deserve a checked lookup.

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

A map stores one value per key.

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

The entry API avoids a second lookup.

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

`entry` lets us insert or update through one handle.

## Keep unique values

Sets store distinct values.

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

A deque supports both ends.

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
Accept `&[T]` for read-only sequence input. It works with vectors and arrays without taking ownership. C# `Span<T>` and `ReadOnlySpan<T>` also represent contiguous views, but their lifetime and safety rules differ.
:::

A collection owns its elements. Borrow it when a function only needs to inspect them.

The order of a hash table is not a stable display order. Sort the keys if a user needs consistent output.

An index is only valid while it is within the collection. Prefer a checked lookup when the index comes from outside the program.

A slice carries a length as well as a pointer. It can refer to part of an array or vector.

A vector may move its allocation as it grows. Rust prevents holding a reference into it while mutating it in ways that could invalidate that reference.

