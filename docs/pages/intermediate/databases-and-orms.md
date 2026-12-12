# Databases and ORMs

SQLx is an async typed SQL toolkit. SeaORM is a Rust ORM and is closer to EF Core in its entity and query model. The SQLx companion app uses SQLite; the EF Core app uses PostgreSQL.

## Models

The EF sample has `Runner`, `Race`, and `RaceResult` entities. SQLx maps query results to Rust structs.

<CodeSplitter>
<template #left>

```rust{1}
#[derive(sqlx::FromRow)]
struct Runner {
    id: i64,
    name: String,
    email: String,
    country: String,
}
```

</template>
<template #right>

```csharp{1}
public class Runner {
  public int Id { get; set; }
  public required string Name { get; set; }
  public required string Email { get; set; }
}
```

</template>
</CodeSplitter>

## Parameterized SQL

SQLx `query_as` checks SQL when the database executes it and maps rows through `FromRow`. Bind values instead of concatenating user input.

<CodeSplitter>
<template #left>

```rust{1}
let runners = sqlx::query_as::<_, Runner>(
    "SELECT id, name, email, country \
     FROM runners WHERE email = ?",
)
.bind(email)
.fetch_all(&pool)
.await?;
```

</template>
<template #right>

```csharp{1}
var runners = await db.Runners
  .Where(r => r.Email == email)
  .ToListAsync();
```

</template>
</CodeSplitter>

## Compile-time SQL checks

`query_as!` checks literal SQL against a database schema at build time, or against prepared offline metadata. It is distinct from runtime `query_as`.

<CodeSplitter>
<template #left>

```rust{1}
let runners = sqlx::query_as!(
    Runner,
    "SELECT id, name, email, country \
     FROM runners"
)
.fetch_all(&pool)
.await?;
```

</template>
<template #right>

```csharp{1}
var runners = await db.Runners
  .ToListAsync();
```

</template>
</CodeSplitter>

## SeaORM entities

SeaORM derives an entity model and builds typed queries. The following fragment assumes a generated `runner` entity.

<CodeSplitter>
<template #left>

```rust{1}
let runners = runner::Entity::find()
    .filter(runner::Column::Email.eq(email))
    .all(&db)
    .await?;
```

</template>
<template #right>

```csharp{1}
var runners = await db.Runners
  .Where(r => r.Email == email)
  .ToListAsync();
```

</template>
</CodeSplitter>

## Relationships

The EF sample loads race results and races with `Include`. In SQLx, write the join and choose the output shape; in SeaORM, define relations on entities.

<CodeSplitter>
<template #left>

```rust{1}
let rows = sqlx::query(
    "SELECT runner_id, race_id \
     FROM race_results WHERE runner_id = ?",
)
.bind(runner_id)
.fetch_all(&pool)
.await?;
```

</template>
<template #right>

```csharp{1}
var runner = await db.Runners
  .Include(r => r.RaceResults)
  .Include(r => r.Races)
  .FirstAsync(r => r.Email == email);
```

</template>
</CodeSplitter>

## Transactions

Transactions keep related writes together. Commit after successful operations; dropping an uncommitted transaction rolls it back.

<CodeSplitter>
<template #left>

```rust{1}
let mut tx = pool.begin().await?;
// Execute statements using &mut *tx.
tx.commit().await?;
```

</template>
<template #right>

```csharp{1}
await using var tx =
  await db.Database.BeginTransactionAsync();
// Save changes.
await tx.CommitAsync();
```

</template>
</CodeSplitter>

## Migrations

SQLx migrations are SQL files applied by `sqlx migrate run`. EF Core generates migrations from model changes and applies them with `dotnet ef database update`.

<CodeSplitter>
<template #left>

```shell
sqlx migrate add create_runner
sqlx migrate run
```

</template>
<template #right>

```shell
dotnet ef migrations add CreateRunner
dotnet ef database update
```

</template>
</CodeSplitter>

## Testing

For SQLite in-memory tests, use a single-connection pool: each separate SQLite in-memory connection owns a separate database. The EF sample uses PostgreSQL and a database fixture.

<CodeSplitter>
<template #left>

```rust{1}
let pool = SqlitePoolOptions::new()
    .max_connections(1)
    .connect("sqlite::memory:")
    .await?;
```

</template>
<template #right>

```csharp{1}
await using var db = CreateTestDatabase();
await db.Database.EnsureCreatedAsync();
```

</template>
</CodeSplitter>

## Choosing a tool

SQLx makes SQL visible and leaves relationship loading to your queries. SeaORM offers entity relations and a query builder. EF Core tracks entities and translates LINQ; inspect generated SQL when performance matters. The EF example targets its configured provider rather than SQLite.

## Follow the SQLx request

The Rust app opens a SQLite pool, creates its tables, seeds a few rows, and passes the pool into an Axum router. It exposes `/top10/{email}` and `/results/{email}`.

`top10` joins `race_results`, `runners`, and `races`. It selects results with position at most ten and orders by position, then race ID. The selected aliases match the fields on `RunnerRaceResult`.

```rust
#[derive(Debug, Serialize, FromRow)]
pub struct RunnerRaceResult {
    pub runner_name: String,
    pub race_name: String,
    pub position: i64,
    pub time_seconds: i64,
    pub race_date: String,
}
```

The handler maps a successful vector into JSON. Database errors become HTTP 500. An unknown runner in the top-ten query produces an empty array, while `/results/{email}` uses `fetch_optional` and returns 404 when no runner exists.

The EF repository expresses the top-ten query with LINQ. It filters by email, projects the related results, orders them, and calls `ToListAsync()`. EF translates the query for its configured database provider.

## Runtime and compile-time SQL

The Rust app uses `query_as::<_, RunnerRaceResult>` with `FromRow`. SQLx prepares and executes the SQL at runtime, then decodes columns by name into the struct. A typo in the SQL, a schema mismatch, or an incompatible column can therefore surface when the query runs.

<CodeSplitter>
<template #left>

```rust
let runners = sqlx::query_as::<_, Runner>(
    "SELECT id, name, email, country \
     FROM runners WHERE email = ?",
)
.bind(email)
.fetch_all(pool)
.await?;
```

</template>
<template #right>

```csharp
var runners = await db.Runners
  .Where(r => r.Email == email)
  .ToListAsync();
```

</template>
</CodeSplitter>

The `?` is a SQLite parameter. SQLx sends the value separately; do not interpolate untrusted strings into SQL. PostgreSQL uses numbered placeholders such as `$1` instead.

`query_as!` is a separate macro. It checks a literal query against a database at build time, or against metadata prepared ahead of time with `cargo sqlx prepare`. The Rust companion app does not use this macro; trying it requires the appropriate schema and build configuration.

```rust
// SQLite schema and DATABASE_URL must be available at build time.
let rows = sqlx::query_as!(
    Runner,
    "SELECT id, name, email, country FROM runners WHERE email = ?",
    email
)
.fetch_all(pool)
.await?;
```

Offline metadata must match the queries and schema used by the build. Refresh it when either changes, and still run database integration tests: compile-time checks cannot predict every runtime permission, timeout, or data issue.

## What the ORM adds

SeaORM's generated entity definitions describe models, columns, and relations. Its query builder constructs typed queries, and active models support inserts and updates. EF Core offers entity sets, relationship navigation, change tracking, and LINQ.

A small SeaORM entity looks like this:

<CodeSplitter>
<template #left>

```rust
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq,
    DeriveEntityModel)]
#[sea_orm(table_name = "runners")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub email: String,
}
#[derive(Copy, Clone, Debug, EnumIter,
    DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}
```

</template>
<template #right>

```csharp
public class Runner {
  public int Id { get; set; }
  public required string Name { get; set; }
  public required string Email { get; set; }
}
```

</template>
</CodeSplitter>

These models omit the companion app's country column and relationships for brevity. A real entity should match its database schema and declare the relations it uses.

<CodeSplitter>
<template #left>

```rust
let runner = runner::Entity::find()
    .filter(runner::Column::Email.eq(email))
    .one(&db)
    .await?;
```

</template>
<template #right>

```csharp
var runner = await db.Runners
  .FirstOrDefaultAsync(r => r.Email == email);
```

</template>
</CodeSplitter>

The result is an `Option`: no matching row is a normal case. SeaORM and EF Core differ in tracking and update APIs, so a direct line-for-line conversion can hide important lifetime and persistence choices.

## Unit of work and transactions

An EF `DbContext` tracks changes to entities. `SaveChangesAsync()` writes those changes; a context is normally scoped to a unit of work and must not be used concurrently by multiple operations.

SQLx does not keep an EF-style change tracker. Execute each statement explicitly. In the sample, `seed` begins a transaction, executes three `INSERT OR IGNORE` statements through `&mut *tx`, and commits.

<CodeSplitter>
<template #left>

```rust
let mut tx = pool.begin().await?;
sqlx::query(
    "INSERT INTO runners \
     (name, email, country) VALUES (?, ?, ?)",
)
.bind("Didi Cheng")
.bind("didi@example.com")
.bind("US")
.execute(&mut *tx)
.await?;
tx.commit().await?;
```

</template>
<template #right>

```csharp
await using var tx =
  await db.Database.BeginTransactionAsync();
db.Runners.Add(new Runner {
  Name = "Didi Cheng",
  Email = "didi@example.com",
  Country = "US"
});
await db.SaveChangesAsync();
await tx.CommitAsync();
```

</template>
</CodeSplitter>

A failed statement returns an error via `?`. An uncommitted transaction rolls back when dropped. The insert shown here does not use the sample's SQLite-specific `INSERT OR IGNORE`.

## Schema changes

The companion SQLx app has a `migrate` function that executes `CREATE TABLE IF NOT EXISTS` statements. This makes the demo self-contained, but it is not a versioned migration history and won't alter an existing table when its definition changes.

For an evolving application, SQLx CLI migrations provide numbered SQL files:

```sh
sqlx migrate add create_runners
sqlx migrate run
```

Set `DATABASE_URL` for the intended database before running the command. Review the generated file, write the SQL, and test both a fresh database and an upgrade from an older schema.

EF Core can generate a migration from model changes and apply it:

```sh
dotnet ef migrations add AddRunner
dotnet ef database update
```

Run those commands from the appropriate project directory with the EF tooling installed. Review generated SQL before applying changes to production data. The EF example includes migrations and targets .NET 11 with EF Core 11.

## Raw SQL and database behavior

SQLx queries are SQL already. `sqlx::query` returns rows without mapping them to a named struct, while `query_as` uses a target type. Both support parameters.

EF Core can use raw SQL as well, including parameterized `FromSql` for entity queries. LINQ is useful for composing queries, but inspect the SQL and database query plan for costly joins or unexpected round trips.

The Rust app stores race dates as text and elapsed time as integer seconds. The EF model uses `DateTime` and `TimeSpan`. Serialization and database type behavior are therefore not identical even when the domain names match.

## Test databases

The Rust tests create `sqlite::memory:` with `max_connections(1)`, call `migrate`, and call `seed` twice. This checks that the seed can be repeated as well as checking the API's results.

A separate in-memory SQLite connection normally has its own database. A larger pool can therefore produce surprising missing-table errors unless a shared-memory configuration is deliberately chosen and kept alive.

The EF app uses PostgreSQL through Npgsql. SQLite is fast for isolated tests, but it differs from PostgreSQL in SQL dialect, types, constraints, locking, and query translation. Run provider-specific integration tests against PostgreSQL before relying on those behaviors.
