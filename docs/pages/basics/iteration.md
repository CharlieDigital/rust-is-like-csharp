# Iteration

Rust's `for item in collection` obtains an iterator through `IntoIterator`. The collection expression matters: iterating by value can move the collection and its items, while `&collection` borrows items immutably and `&mut collection` borrows them mutably. Choose the form that matches what the loop needs to do and what the code needs afterward.

C# offers `foreach` for collections such as those implementing `IEnumerable<T>`, alongside the classic C-style `for`, `while`, and `do-while` loops. `await foreach` consumes asynchronous sequences such as `IAsyncEnumerable<T>`. Rust also has `while`, plus `while let` for repeating while a pattern matches. Its unconditional `loop` can return a value through `break`, making a loop useful as an expression as well as a control-flow construct.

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

The label identifies which loop `break` exits (and in Rust, a labeled `loop` can even return a value via `break 'outer value;`).

## Run the Example

Run the [iteration example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b09_iteration.rs) with `cargo run -p guide-examples --example b09_iteration`.
