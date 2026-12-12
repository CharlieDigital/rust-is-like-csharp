# JSON Serialization

JSON turns application data into text that services and clients can exchange, store, and read across language boundaries. Both Rust and C# can map JSON to typed values, but a valid JSON document can still fail deserialization when its shape or values do not match the target type.

Rust commonly uses [Serde](https://serde.rs/) to describe serialization and [`serde_json`](https://docs.rs/serde_json/) for the JSON format. Derive macros generate the relevant trait implementations at compile time, with no runtime reflection required. Serde also supports multiple tagged representations for enums, so an API can choose how a variant and its data appear on the wire. The same traits work with formats other than JSON.

.NET includes `System.Text.Json` in the box. Its reflection mode discovers serialization metadata at runtime; a `JsonSerializerContext` can instead supply source-generated metadata or serialization code, including for Native AOT applications. Both ecosystems offer customization for names, formats, and types that need special handling.

## Basics

Derive `Serialize` and `Deserialize` on a Rust type. In C#, public properties work with `JsonSerializer` by default. Both examples produce and read a JSON object.

<CodeSplitter>
  <template #left>

```rust{3-7,12-13}
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Person {
    name: String,
    age: u8,
}
let ada = Person {
    name: "Ada".into(),
    age: 36,
};
let json = serde_json::to_string(&ada)?;
let copy: Person = serde_json::from_str(&json)?;
```

  </template>
  <template #right>

```csharp{1,4-6}
record Person(string Name, int Age);

var ada = new Person("Ada", 36);
var json = JsonSerializer.Serialize(ada);
var copy =
  JsonSerializer.Deserialize<Person>(json);
```

  </template>
</CodeSplitter>

The Rust snippet assumes a function that can return the JSON error with `?`. The C# snippet needs `using System.Text.Json;`. `Deserialize<Person>` can return `null`, so production code should check the result before using it.

A derive macro generates implementations for the type at compile time. `serde_json::from_str` uses the target type supplied by the annotation. With an incompatible value, it returns an error rather than silently creating a partly populated Rust value.

## Property Naming

Rust fields normally use `snake_case`; JSON APIs often use `camelCase`. Configure that at the type boundary instead of writing C#-style field names in Rust.

<CodeSplitter>
  <template #left>

```rust{2}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Person {
    first_name: String,
    last_name: String,
}
```

  </template>
  <template #right>

```csharp{1-4}
var options = new JsonSerializerOptions {
  PropertyNamingPolicy =
    JsonNamingPolicy.CamelCase
};
var json = JsonSerializer.Serialize(
  person, options
);
```

  </template>
</CodeSplitter>

The JSON names are `firstName` and `lastName`. On the C# side, apply the same options when reading if the input uses those names. ASP.NET Core's web defaults differ from a plain `JsonSerializerOptions` instance, so check the options used by the actual endpoint.

For a single field, use `#[serde(rename = "displayName")]` in Rust or `[JsonPropertyName("displayName")]` in C#. A wire name is part of the API contract: changing the Rust or C# member name need not change the JSON if that explicit name stays put.

## Unknown Fields

By default, Serde ignores unknown fields when deserializing ordinary structs. That is useful for a client receiving extra fields from a newer server, but it can hide a misspelled field in input.

<CodeSplitter>
  <template #left>

```rust{2}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CreatePerson {
    name: String,
}
```

  </template>
  <template #right>

```csharp{1-2}
[JsonUnmappedMemberHandling(
  JsonUnmappedMemberHandling.Disallow)]
record CreatePerson(string Name);
```

  </template>
</CodeSplitter>

The C# attribute is in `System.Text.Json.Serialization`. .NET also offers an option to disallow unmapped members across types. Strict input can catch mistakes early, but it makes adding a field a breaking change for strict readers. Pick a policy for each boundary rather than assuming strict is always better.

`deny_unknown_fields` has restrictions when combined with `flatten`. If a type uses flattened fields, check Serde's container and field attribute documentation before combining the two.

## Missing Values and Defaults

A missing required Rust field is an error. Add `#[serde(default)]` when omission has a sensible meaning. For an `Option<T>`, a missing value normally becomes `None`; explicit JSON `null` also becomes `None`.

<CodeSplitter>
  <template #left>

```rust{3-4}
#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    enabled: bool,
    nickname: Option<String>,
}
```

  </template>
  <template #right>

```csharp{2-3}
record Settings {
  public bool Enabled { get; init; }
  public string? Nickname { get; init; }
}
```

  </template>
</CodeSplitter>

The default for `bool` is `false`. A custom function can supply another value with `#[serde(default = "default_timeout")]`. C# properties can use initializers; constructor parameters and required members have their own deserialization rules.

::: tip Idiomatic Rust: `Option` at the boundary
C# uses `null` for several different situations. Rust makes optionality explicit with `Option<T>`, so callers must handle `Some` and `None`. If an API must distinguish a missing property from an explicit JSON `null`, a plain `Option<T>` is not enough by itself; use a custom deserializer or a representation that tracks field presence.
:::

`default` applies when the field is missing. It does not automatically turn a JSON `null` into a default for a non-optional `bool`. Test both cases if clients may send either shape.

## Skip and Rename

Some data belongs in memory but not on the wire. Serde's field attributes can skip serialization, deserialization, or both. A skipped field that must be filled during deserialization needs a default.

<CodeSplitter>
  <template #left>

```rust{3-6}
#[derive(Serialize, Deserialize)]
struct Person {
    #[serde(rename = "displayName")]
    name: String,
    #[serde(skip)]
    cache_hits: u32,
}
```

  </template>
  <template #right>

```csharp{2-5}
record Person {
  [JsonPropertyName("displayName")]
  public string Name { get; init; } = "";
  [JsonIgnore]
  public int CacheHits { get; init; }
}
```

  </template>
</CodeSplitter>

`skip_serializing_if = "Option::is_none"` omits an absent optional field on output. That differs from emitting the property with a `null` value. In C#, configure `JsonIgnoreCondition.WhenWritingNull` globally or on a member for similar output.

Do not treat hiding a field as a security boundary by itself. Check the actual serialized output, and use separate request and response types when a public API should expose only a subset of an internal object.

## Enum Values

Serde can serialize a simple enum as a string. A rename policy avoids repeating the wire spelling on every variant.

<CodeSplitter>
  <template #left>

```rust{2}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum VehicleType {
    Car,
    MiniVan,
}
```

  </template>
  <template #right>

```csharp{1-2}
[JsonConverter(
  typeof(JsonStringEnumConverter))]
enum VehicleType {
  Car,
  MiniVan
}
```

  </template>
</CodeSplitter>

The Rust values are `"car"` and `"miniVan"`. The C# converter shown writes enum names as strings; configure its naming policy if the API requires camel case. Default .NET enum serialization is numeric unless a string converter is configured.

A renamed enum variant is a wire contract. Keep old names readable with `#[serde(alias = "oldName")]` when migrating data, and agree on what happens when a client encounters a future variant.

## Enums with Data

Rust enums can carry different fields in each variant. Serde offers several representations, and choosing one is an API design decision. Use a message and a score as the running example.

### Externally Tagged

By default, the variant name wraps the associated value. The JSON tells the deserializer which variant it has before it reads the content.

```rust
#[derive(Serialize, Deserialize)]
enum Event {
    Message { text: String },
    Score { value: u8 },
}
```

A message looks like this:

```json
{
  "Message": {
    "text": "Hello"
  }
}
```

This shape works well for Rust-to-Rust communication. Other clients may prefer a flat object with a discriminator property. Agree on the representation before generating clients.

### Internally Tagged

`#[serde(tag = "type")]` places the discriminator inside the object. This is a common fit for HTTP APIs.

<CodeSplitter>
  <template #left>

```rust{2}
#[derive(Serialize, Deserialize)]
#[serde(tag = "type")]
enum Event {
    Message { text: String },
    Score { value: u8 },
}
```

  </template>
  <template #right>

```csharp{1-4}
[JsonPolymorphic(
  TypeDiscriminatorPropertyName = "type")]
[JsonDerivedType(typeof(Message), "Message")]
[JsonDerivedType(typeof(Score), "Score")]
abstract record Event;
record Message(string Text) : Event;
record Score(int Value) : Event;
```

  </template>
</CodeSplitter>

The Rust representation uses `"type":"Message"` plus the fields of `Message`. Apply a naming policy or explicit names on both sides to agree on the exact wire shape.

`System.Text.Json` polymorphism depends on the declared base type and configured derived types. Serialize the C# value as `Event` when the discriminator is required. Property naming, discriminator placement, and handling of unknown types also need to match the clients' expectations.

Internally tagged Serde enums support struct variants, unit variants, and suitable newtype variants, but not tuple variants. If a variant contains several unnamed values, an adjacent tag may be a better fit.

### Adjacently Tagged

Adjacent tagging keeps the discriminator and payload in separate fields:

```rust
#[derive(Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
enum Event {
    Message(String),
    Score(u8),
}
```

The message is `{"type":"Message","data":"Hello"}`. The payload need not be an object. This can make a mixed set of variants easier for a client to represent, though it adds a wrapper around each payload.

### Untagged

Serde can also try variants without a discriminator using `#[serde(untagged)]`. That is convenient when reading an existing API, but overlapping shapes can be ambiguous. Variant order matters, and an error may be less informative than a failed explicit discriminator.

Use an explicit tag when you control both sides. It makes the payload's intent visible and gives a client a stable way to choose a representation. Do not assume that adding a variant is harmless for every client: an exhaustive client may reject it.

## Polymorphism in C#

The internally tagged comparison above pairs the Serde enum with a C# class hierarchy. The C# attributes belong to `System.Text.Json.Serialization`. Verify the exact JSON in a round-trip test, including casing and the declared type passed to the serializer.

::: tip Idiomatic Rust: algebraic enums
A C# inheritance hierarchy models different payload types. Rust's enum expresses a closed set directly, and `match` checks that callers cover the variants. For an open extension point, use a trait and an explicit registration or dispatch strategy instead.
:::

## Source Generation in .NET

`System.Text.Json` can generate serialization metadata during compilation. This reduces runtime reflection and can help with trimming and Native AOT. Declare the types on a partial `JsonSerializerContext` and pass the generated metadata to the serializer.

<CodeSplitter>
  <template #left>

```rust{1}
#[derive(Serialize, Deserialize)]
struct Person {
    name: String,
}
let text = serde_json::to_string(&person)?;
```

  </template>
  <template #right>

```csharp{1-3,5-7}
[JsonSerializable(typeof(Person))]
partial class AppJsonContext
    : JsonSerializerContext { }

var text = JsonSerializer.Serialize(
  person, AppJsonContext.Default.Person
);
```

  </template>
</CodeSplitter>

Serde's derive generates trait implementations at compile time. The .NET context is generated by a Roslyn source generator and exposed through generated metadata. These mechanisms are related in purpose, but they are not identical APIs.

The context must include the types and options needed by the actual serialization path. Test the published trimmed or AOT application, not only a development build, if that deployment mode is important. See [Microsoft's source-generation guide](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/source-generation).

## Dynamic JSON

Not every payload deserves a struct on day one. `serde_json::Value` represents JSON objects, arrays, strings, numbers, booleans, and null. C# has `JsonDocument` and `JsonNode` for dynamic inspection.

```rust
let value: serde_json::Value = serde_json::from_str(input)?;
let name = value.get("name").and_then(|v| v.as_str());
match name {
    Some(name) => println!("{name}"),
    None => eprintln!("missing or non-string name"),
}
```

A typed struct moves validation into deserialization and gives the rest of the program named fields. A dynamic value is useful for unknown or evolving shapes, but every access needs a policy for missing or unexpected data.

## Numbers and Dates

JSON has a single number syntax. Rust's `u8` rejects a negative value and values above 255, while the C# example's `int` has a different range. Choose matching bounds and test boundary values when two services share a contract.

Dates are strings unless a format defines something more specific. Pick a time zone and an RFC 3339 or ISO 8601 representation deliberately. In Rust, date and time support usually comes from a crate with Serde integration; in .NET, `DateTimeOffset` is often useful when the offset matters.

Floating-point values deserve care too. JSON has no standard literals for NaN or infinity. Decide how an API should handle those values instead of assuming every serializer has the same behavior.

## Compatibility Tests

A round trip in one language is useful but insufficient to prove interoperability. A Rust writer and a C# reader can each round-trip their own different field names perfectly. Keep representative JSON fixtures and read them from both implementations.

Test a valid payload, a missing optional field, an unknown field, an unknown variant, and a malformed value. Include cases that matter to the API rather than turning every serializer feature into a test. A fixture also gives client authors a concrete example of the wire contract.

## Try It

The [basic example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a04_json_basics.rs) derives the traits and uses defaults. The [union example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/a05_json_unions.rs) round-trips an internally tagged enum.

```bash
cargo run -p guide-examples --example a04_json_basics
cargo run -p guide-examples --example a05_json_unions
```

## Further Reading

- [Serde attributes](https://serde.rs/attributes.html)
- [Serde enum representations](https://serde.rs/enum-representations.html)
- [System.Text.Json polymorphism](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/polymorphism)
- [System.Text.Json missing members](https://learn.microsoft.com/en-us/dotnet/standard/serialization/system-text-json/missing-members)

## Reading from a File

`serde_json::from_reader` can deserialize directly from a reader. The return type still determines the expected data shape, and I/O and JSON errors are returned to the caller.

```rust
use std::fs::File;
use std::io::BufReader;

fn read_person(path: &str) -> Result<Person, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(serde_json::from_reader(reader)?)
}
```

This is synchronous file I/O. In an async service, choose an async file API or isolate blocking work as appropriate. Also put a limit on untrusted input before allocating or parsing arbitrarily large documents.

For a sequence of independent records, JSON Lines is a different format from one JSON array: each line is a separate JSON value. Parse each line separately and report its location when a record is invalid. Do not feed a whole JSON Lines file to a single `from_reader` call and expect an array.
