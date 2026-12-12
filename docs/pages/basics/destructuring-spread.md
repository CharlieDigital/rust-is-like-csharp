# Destructuring and Spread

Rust patterns pull values apart almost everywhere: `let` bindings, function arguments, loops, and `match` arms can destructure structs, tuples, enums, and slices. A pattern can bind fields by value or borrow them, so extracting a value can transfer ownership. C# supports positional deconstruction through `Deconstruct`, including the method generated for positional records, alongside its own pattern matching.

Putting values back together has a different ownership story. Rust's `..` struct update syntax fills remaining fields from another value, moving any non-`Copy` fields it uses. C# record `with` expressions make a shallow copy with selected changes, while C# 12 collection expressions can spread elements with `[..a, ..b]`.

An underscore is not a named binding: `let _ = value` does not move an existing variable, but `let _ = make_value()` drops the temporary at the end of the statement. Use a named binding such as `_guard` when a new value must stay alive until the end of its scope.

## Tuples

A tuple pattern binds each position to a name. In C#, tuples can also carry element names, but deconstruction still follows their positions.

<CodeSplitter>
  <template #left>

```rust{2}
let contact = ("Ada", 31);
let (name, age) = contact;
println!("{name}: {age}");
```

  </template>
  <template #right>

```csharp{2}
var contact = (Name: "Ada", Age: 31);
var (name, age) = contact;
Console.WriteLine($"{name}: {age}");
```

  </template>
</CodeSplitter>

The Rust tuple above contains a borrowed string slice and an integer. Both are `Copy`, so destructuring it leaves `contact` usable. A tuple containing a `String` behaves differently if you bind that field by value.

Use `_` when you don't need a position. Unlike a name beginning with an underscore, `_` doesn't bind the value.

```rust
let contact = (String::from("Ada"), 31);
let (_, age) = contact;
println!("{age}");
println!("{}", contact.0); // Still available
```

::: warning Discards drop immediately in Rust
In both languages, `_ = expr;` discards a return value. In Rust, however, `let _ = guard;` drops a temporary value immediately at the semicolon, whereas `let _guard = guard;` binds it until the end of the block -- a classic bug when holding a lock guard or `Drop` handle. See Microsoft's [Discards](https://microsoft.github.io/rust-for-dotnet-devs/latest/language/discards.html) comparison.
:::

For a tuple with many elements, `..` skips the middle. It can appear only once in a tuple pattern, so the compiler knows which fields each remaining pattern refers to.

```rust
let coordinates = (10, 20, 30, 40);
let (first, .., last) = coordinates;
assert_eq!((first, last), (10, 40));
```

## Structs

A struct pattern names the fields it extracts. Field order does not matter. `..` ignores all unlisted fields.

<CodeSplitter>
  <template #left>

```rust{2}
let user = User { name, age: 31 };
let User { name, .. } = user;
println!("{name}");
```

  </template>
  <template #right>

```csharp{2}
var user = new User(name, 31);
var UserName = user.Name;
Console.WriteLine(UserName);
```

  </template>
</CodeSplitter>

Here, `name` is shorthand for `name: name`. To use another local name, write `name: display_name`. A Rust struct pattern is matched against the declared struct type; it is not a general property lookup on any object.

If `name` is a `String`, this binding moves that field out of `user`. The remaining `Copy` field can still be read, but the whole `user` cannot be used again. This is a *partial move*.

Borrow the field when the original must remain intact:

```rust
let User { ref name, .. } = user;
println!("{name}");
println!("{}", user.age);
```

Or match a reference to the entire struct. Match ergonomics infer references for the fields in this pattern:

```rust
let User { name, age } = &user;
println!("{name}: {age}");
```

Here `name` is `&String` and `age` is `&u32`. Their borrow must end before an incompatible mutable borrow of `user` begins.

### C# Deconstruction

C# records with positional parameters get a `Deconstruct` method. Other classes can implement one themselves. Rust struct destructuring uses the struct's fields directly, subject to their visibility.

<CodeSplitter>
  <template #left>

```rust{2}
let user = User { name, age: 31 };
let User { name, age } = user;
```

  </template>
  <template #right>

```csharp{2}
var user = new User(name, 31);
var (userName, age) = user;

record User(string Name, int Age);
```

  </template>
</CodeSplitter>

A C# `Deconstruct` method can return values computed from properties. A Rust struct pattern cannot call an arbitrary method to choose its fields. Use a method returning a tuple if you want that API in Rust.

## Enum Patterns

Rust enum variants can carry data. A `match` both checks the variant and binds its contents. The compiler checks that the arms cover the possible variants.

<CodeSplitter>
  <template #left>

```rust{2-4}
match pet {
    Pet::Dog { name } => println!("{name}"),
    Pet::Cat(name) => println!("{name}"),
}
```

  </template>
  <template #right>

```csharp{2-3}
var name = pet switch {
  Dog d => d.Name,
  Cat c => c.Name,
  _ => "Unknown"
};
```

  </template>
</CodeSplitter>

The Rust example assumes `Pet` has exactly those two variants. Matching by value can move the payload. Use `match &pet` to inspect it while keeping ownership of the enum.

`if let` is handy when one variant matters and the others need no work:

```rust
if let Some(name) = maybe_name {
    println!("Hello, {name}");
}
```

A plain `let` binding requires an irrefutable pattern. If a match can fail, use `if let`, `match`, or `let ... else` with a diverging `else` branch.

## Slice Patterns

A slice pattern can inspect the beginning and the rest without allocating a new collection. The `@` operator binds the part matched by the nested pattern.

<CodeSplitter>
  <template #left>

```rust{2}
match names.as_slice() {
    [first, rest @ ..] => {
        println!("{first}: {}", rest.len());
    }
    [] => println!("No names"),
}
```

  </template>
  <template #right>

```csharp{2}
switch (names) {
  case [var first, .. var rest]:
    Console.WriteLine(first);
    break;
  case []:
    Console.WriteLine("No names");
    break;
}
```

  </template>
</CodeSplitter>

For a borrowed Rust slice, `rest` is another borrowed slice. It points into the same storage. The C# slice pattern's behavior depends on the type being matched; for example, slicing an array can allocate an array for the captured remainder.

## Struct Update

Rust's struct update syntax fills unspecified fields from another value of the *same type*. It is not a general object spread operation.

<CodeSplitter>
  <template #left>

```rust{2-5}
let user = User { name, age: 30 };
let older = User {
    age: 31,
    ..user
};
```

  </template>
  <template #right>

```csharp{2}
var user = new User(name, 30);
var older = user with { Age = 31 };
```

  </template>
</CodeSplitter>

If `name` is a `String`, `..user` moves it into `older`. The old `user` is partially moved and cannot be used as a whole. Fields replaced explicitly, like `age`, are not taken from the old value.

C# record `with` creates a shallow copy and applies changes. References inside that copy still refer to the same objects. For an independent Rust copy, clone the fields you need, or derive `Clone` and use `..user.clone()` when cloning the whole value is appropriate.

All fields involved in a Rust struct update must be visible at the update site, including fields supplied by the base. A constructor or builder can keep private fields private while exposing controlled changes.

## Collections

C# collection expressions can spread other collections with `..`:

```csharp
int[] all = [..first, ..second];
```

Rust has no equivalent general collection-spread syntax. Extend a vector from an iterator instead:

```rust
let mut all = first;
all.extend(second);
```

This moves the elements from `second` into `all`. For borrowed elements, use `all.extend(second.iter().copied())` for `Copy` types, or `.cloned()` where cloning is appropriate. Iterators also provide `chain` when a new vector is not needed.

::: tip Idiomatic Rust: Choose ownership explicitly
Struct update and iterator methods make moves and borrows visible. Pick `clone` only when you need another owned value.
:::

## Run the Example

Run the [destructuring example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/b14_destructuring.rs) with `cargo run -p guide-examples --example b14_destructuring`.
