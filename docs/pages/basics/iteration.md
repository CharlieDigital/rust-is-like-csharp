# Iteration

Most Rust loops consume an iterator. The ownership of the items depends on how that iterator is built.

## For each item

Borrow a vector to keep it available.

<CodeSplitter>
  <template #left>

```rust{1}
let names = vec!["Ada", "Alan"];
for name in &names {
    println!("{name}");
}
```

  </template>
  <template #right>

```csharp{1}
List<string> names = ["Ada", "Alan"];
foreach (var name in names) {
  Console.WriteLine(name);
}
```

  </template>
</CodeSplitter>

`for name in names` consumes the vector. `&names` borrows it.

## Ranges

The upper bound is usually exclusive.

<CodeSplitter>
  <template #left>

```rust
for i in 0..10 {
    println!("{i}");
}
for i in 0..=10 {
    println!("{i}");
}
```

  </template>
  <template #right>

```csharp
for (int i = 0; i < 10; i++) {
  Console.WriteLine(i);
}
for (int i = 0; i <= 10; i++) {
  Console.WriteLine(i);
}
```

  </template>
</CodeSplitter>

`0..10` produces zero through nine; `0..=10` includes ten.

## Loop as a value

A loop can return a value through break.

<CodeSplitter>
  <template #left>

```rust
let mut n = 0;
let result = loop {
    n += 1;
    if n == 3 { break n; }
};
```

  </template>
  <template #right>

```csharp
int n = 0;
while (n < 3) {
  n++;
}
int result = n;
```

  </template>
</CodeSplitter>

A `loop` without a reachable break continues indefinitely.

## While a pattern matches

Pop until the vector is empty.

<CodeSplitter>
  <template #left>

```rust
let mut items = vec![1, 2];
while let Some(item) = items.pop() {
    println!("{item}");
}
```

  </template>
  <template #right>

```csharp
var items = new Stack<int>([1, 2]);
while (items.TryPop(out var item)) {
  Console.WriteLine(item);
}
```

  </template>
</CodeSplitter>

`pop` returns `None` when empty, ending the loop.

## Index and pair

Adapters compose with loops.

<CodeSplitter>
  <template #left>

```rust
let names = ["Ada", "Alan"];
for (i, name) in names.iter().enumerate() {
    println!("{i}: {name}");
}
for (a, b) in names.iter().zip([1, 2]) {
    println!("{a}: {b}");
}
```

  </template>
  <template #right>

```csharp
string[] names = ["Ada", "Alan"];
foreach (var (name, i) in
  names.Select((n, i) => (n, i))) {
  Console.WriteLine($"{i}: {name}");
}
foreach (var pair in names.Zip([1, 2])) {
  Console.WriteLine(pair);
}
```

  </template>
</CodeSplitter>

`zip` stops at the shorter input.

## Leave an outer loop

Labels make nested control flow explicit.

<CodeSplitter>
  <template #left>

```rust
'outer: loop {
    loop {
        break 'outer;
    }
}
```

  </template>
  <template #right>

```csharp
bool done = false;
while (!done) {
  while (true) {
    done = true;
    break;
  }
}
```

  </template>
</CodeSplitter>

The label identifies which loop the `break` exits.

Iterator adapters are lazy. They do their work when a consumer such as collect, sum, or a for loop pulls values.

A range with two dots excludes its upper bound. The inclusive form includes it.

Borrowing in a loop leaves the collection available afterward. Consuming it moves its values into the loop.

Use enumerate when you need an index as well as an item.
