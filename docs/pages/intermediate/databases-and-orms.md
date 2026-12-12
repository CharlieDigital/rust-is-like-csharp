# Databases and ORMs

Applications need to read rows, write changes, and evolve database schemas. An object-relational mapper (ORM) maps rows to application models and helps express relationships and queries. Some ORMs also track changes and generate migrations; others keep those steps explicit. A SQL toolkit can map rows too, while leaving more of the query in SQL.

In .NET, Microsoft's [Entity Framework Core](https://github.com/dotnet/efcore) is a first-party ORM with providers for several databases. [NHibernate](https://github.com/nhibernate/nhibernate-core) is another established ORM. [Dapper](https://github.com/DapperLib/Dapper) is a smaller mapper for teams that prefer to write SQL directly.

Rust offers [Diesel](https://diesel.rs/), a typed ORM and query builder, and [SeaORM](https://www.sea-ql.org/SeaORM/), an async ORM with an ActiveRecord-style API. [SQLx](https://github.com/launchbadge/sqlx) is an async SQL toolkit with optional compile-time SQL checks. For lower-level database access, use drivers such as [tokio-postgres](https://github.com/sfackler/rust-postgres) or [rusqlite](https://github.com/rusqlite/rusqlite).

This page pairs Diesel 2.x with EF Core 11 because both offer typed models and queries, making the ORM comparison easier to follow. Diesel checks its query DSL against `schema.rs` at compile time; EF Core compiles LINQ against its C# model and translates it at runtime. The companion Diesel app uses SQLite, while the EF app uses PostgreSQL. SQLx and SeaORM get their own section below.

::: tip A focus on productivity
For CRUD-heavy services, compare the work needed to update entities, compose filters, and change the schema. EF Core's change tracking and LINQ are particularly convenient; inspect the generated SQL when performance matters.
:::

::: tip Source code
See the [Diesel API](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/rust/diesel-api) and [EF Core API](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/csharp/ef-api) companions.
:::

## Schema and Models

Diesel describes tables and foreign keys in `schema.rs`, then derives traits for row models. The snippet omits columns and the other table declarations for space. EF Core uses entity classes and a `DbContext`; its navigation properties describe related entities.

<CodeSplitter>
<template #left>

```rust{2-8,11-13,16-17}
// 📄 src/schema.rs (generated from SQL)
diesel::table! {
    runners (id) {
        id -> Integer,
        name -> Text,
        email -> Text,
    }
}

// 👇 Foreign key declared for typed joins
diesel::joinable!(
    race_results -> runners (runner_id)
);

// 📄 src/lib.rs (row model)
#[derive(Queryable, Selectable, Identifiable)]
#[diesel(table_name = runners)]
struct Runner {
    id: i32,
    name: String,
    email: String,
}
// 👆 RaceResult also derives Associations
```

</template>
<template #right>

```csharp{8-10,15-16}
// 📄 Runner.cs (code-first entity)
public class Runner {
  public int Id { get; set; }
  public required string Name { get; set; }
  public required string Email { get; set; }

  // 👇 Navigation property for LINQ joins
  public List<RaceResult>? RaceResults {
    get; set;
  }
}

// 📄 Database.cs (context + tables)
public class Database : DbContext {
  public DbSet<Runner> Runners { get; set; }
  public DbSet<Race> Races { get; set; }
}
```

</template>
</CodeSplitter>

The actual Diesel model includes `country` and `years_of_experience`. Diesel associations use foreign keys and separate queries instead of loading navigation properties automatically.

## Three-table joins and typed projections

Diesel joins results to both parent tables and selects the fields of `RunnerRaceResult`. The equivalent LINQ query projects through navigation properties.

<CodeSplitter>
<template #left>

```rust{3-4,14-20}
// 👇 Joins validated against schema.rs
let rows = race_results::table
    .inner_join(runners::table)
    .inner_join(races::table)

    .filter(runners::email.eq(email))
    .filter(race_results::position.le(10))
    .order((
        race_results::position.asc(),
        races::id.asc(),
    ))

    // 👇 Typed projection into DTO struct
    .select((
        runners::name,
        races::name,
        race_results::position,
        race_results::time_seconds,
        races::date,
    ))
    .load::<RunnerRaceResult>(conn)?;
```

</template>
<template #right>

```csharp{4,11-17}
// 👇 Follows navigation properties in LINQ
var rows = await db.Runners
  .Where(r => r.Email == email)
  .SelectMany(r => r.RaceResults!)

  .Where(f => f.Position <= 10)
  .OrderBy(f => f.Position)
  .ThenBy(f => f.Race.Id)

  // 👇 Typed projection into record DTO
  .Select(f => new RunnerRaceResult(
    f.Runner.Name,
    f.Race.Name,
    f.Position,
    f.Time,
    f.Race.Date
  ))
  .ToListAsync();
```

</template>
</CodeSplitter>

Diesel checks joins and column types against `schema.rs`, without connecting to a database during compilation. EF Core checks property references against the C# model, so renaming a property exposes stale references at compile time. A provider can still reject a LINQ translation at runtime, and either model can drift from the actual database.

The Diesel example stores dates as text and times as integer seconds. The EF model uses `DateTime` and `TimeSpan`. The C# projection above also adds a race ID tie-breaker to the companion repository's position ordering.

## Composable dynamic queries

Optional filters can be added before the query runs. This C# example adds `YearsOfExperience` to the companion model for comparison.

<CodeSplitter>
<template #left>

```rust{2,5,9-11}
// 👇 Box query so branches share one type
let mut q = runners::table.into_boxed();

if let Some(c) = country {
    q = q.filter(runners::country.eq(c));
}

if let Some(y) = min_yoe {
    q = q.filter(
        runners::years_of_experience.ge(y),
    );
}

// 👇 Stable sort + pagination
let rows = q.order(runners::id.asc())
    .offset(offset)
    .limit(limit)
    .select(Runner::as_select())
    .load::<Runner>(conn)?;
```

</template>
<template #right>

```csharp{2,5,8-9}
// 👇 Expression tree builds SQL lazily
IQueryable<Runner> q = db.Runners;

if (country is not null)
  q = q.Where(r => r.Country == country);

if (minYoe is not null)
  q = q.Where(r =>
    r.YearsOfExperience >= minYoe.Value);

// 👇 Executes only on ToListAsync()
var rows = await q.OrderBy(r => r.Id)
  .Skip(offset)
  .Take(limit)
  .ToListAsync();
```

</template>
</CodeSplitter>

Each Diesel filter changes the query's concrete Rust type. `into_boxed()` gives conditional branches a common type. Both examples order by ID for stable pagination; validate offset and limit at the API boundary.

## Relationships and eager loading

Diesel loads the runner's results and then fetches their races. EF Core can load the graph through navigation properties.

<CodeSplitter>
<template #left>

```rust{8,16}
// 1️⃣ Load the parent row
let runner = runners::table
    .filter(runners::email.eq(email))
    .select(Runner::as_select())
    .first::<Runner>(conn)?;

// 2️⃣ Load child rows via Associations
let results = RaceResult::belonging_to(&runner)
    .select(RaceResult::as_select())
    .load::<RaceResult>(conn)?;

// 3️⃣ Fetch the referenced races
let ids: Vec<_> = results.iter()
    .map(|r| r.race_id).collect();
let races = races::table
    .filter(races::id.eq_any(ids))
    .select(Race::as_select())
    .load::<Race>(conn)?;
```

</template>
<template #right>

```csharp{3-5}
// 👇 Loads entity graph with split SQL queries
var runner = await db.Runners
  .Include(r => r.RaceResults)
  .Include(r => r.Races)
  .AsSplitQuery() // 👈 avoids join fan-out
  .FirstAsync(r => r.Email == email);
```

</template>
</CodeSplitter>

Joining multiple collections can multiply rows in a Cartesian explosion. `AsSplitQuery()` avoids that multiplication with separate queries, at the cost of extra round trips and possible consistency differences between queries. The Diesel example likewise uses separate queries; use a transaction when a consistent snapshot is required and supported by the database.

## Inserts, updates, change tracking, and transactions

Diesel writes changes explicitly. EF Core tracks a loaded entity and detects its changes when saving.

<CodeSplitter>
<template #left>

```rust{2,9-10,13-17}
// 1️⃣ Explicit Insertable struct
let new_runner = NewRunner {
    name: "Ada Lovelace",
    email: "ada@example.com",
    country: "GB",
    years_of_experience: 8,
};

diesel::insert_into(runners::table)
    .values(&new_runner).execute(conn)?;

// 2️⃣ Explicit update inside a transaction
conn.transaction(|conn| {
    diesel::update(runners::table.find(id))
        .set(runners::name.eq(name))
        .execute(conn)
})?;
```

</template>
<template #right>

```csharp{2-7,12-13}
// 1️⃣ Track a new entity and flush
db.Runners.Add(new Runner {
  Name = "Ada Lovelace",
  Email = "ada@example.com",
  Country = "GB"
});
await db.SaveChangesAsync();

// 2️⃣ Change tracking writes the UPDATE
var runner = await db.Runners.FindAsync(id);
if (runner is not null) {
  runner.Name = name;
  await db.SaveChangesAsync();
}
```

</template>
</CodeSplitter>

`NewRunner` derives `Insertable` and specifies the fields accepted for insertion. Explicit write structs make the intended inputs visible in Rust. EF Core's change tracking is a major CRUD convenience: edit a loaded object and save without writing a separate update expression. A single `SaveChangesAsync()` is transactional when the provider supports it; use an explicit transaction to group multiple saves.

## Migrations

Diesel migrations are typically SQL files. After applying them, generate `schema.rs` from the database. EF Core typically generates migrations from model changes; review the generated migration and SQL before applying them.

```sh
diesel migration generate create_runners
diesel migration run
diesel print-schema > src/schema.rs

dotnet ef migrations add CreateRunner
dotnet ef database update
```

The Diesel companion uses `CREATE TABLE IF NOT EXISTS` for its self-contained demo, not a versioned migration history. Real upgrades need migration files and a plan for existing data.

## Raw SQL, async, and testing

Both libraries support parameterized SQL when a query is easier to express directly. Diesel's `Runner` derives `QueryableByName` for the selected columns.

<CodeSplitter>
<template #left>

```rust{2,7}
// 👇 Parameterized raw SQL (never format!)
let rows = diesel::sql_query(
    "SELECT id, name, email, country, \
     years_of_experience FROM runners \
     WHERE country = ?",
)
.bind::<diesel::sql_types::Text, _>(country)
.load::<Runner>(conn)?;
```

</template>
<template #right>

```csharp{3-6}
// 👇 Interpolated values become parameters
var rows = await db.Runners
  .FromSql($"""
    SELECT * FROM runners
    WHERE country = {country}
    """)
  .ToListAsync();
```

</template>
</CodeSplitter>

`FromSql` parameterizes interpolated values. Use bound parameters for values in both libraries; do not concatenate user input into SQL.

Core Diesel is synchronous. Production Tokio, Axum, or Actix services can use [diesel-async](https://docs.rs/diesel-async/latest/diesel_async/) with a `deadpool` or `bb8` pool, or run synchronous work with `spawn_blocking`. For SQLite, diesel-async wraps a synchronous connection; the companion's single mutex-protected connection is deliberately minimal and blocks the async worker.

The Rust tests use one in-memory SQLite connection. Separate in-memory connections normally have separate databases. SQLite differs from PostgreSQL in SQL dialect, types, and locking, so run integration tests against the production database too.

## When Rust teams pick SQLx or SeaORM instead

SQLx suits teams that prefer raw SQL, including CTEs or PostgreSQL JSONB queries, and is closer to Dapper than a full ORM. `query_as!` checks literal SQL against a database schema at build time, using `DATABASE_URL` or prepared offline metadata:

```rust
let rows = sqlx::query_as!(
    Runner,
    "SELECT id, name, email, country FROM runners"
)
.fetch_all(pool)
.await?;
```

Refresh offline metadata when queries or the schema change. The [SQLx companion](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/rust/sqlx-api) uses runtime `query_as` instead of this macro.

SeaORM offers an async ActiveRecord-style ORM. Its `DeriveEntityModel` defines an entity, and an `ActiveModel` represents fields to insert or update. It is a useful option when async database access and entity-oriented CRUD matter more than Diesel's query DSL.

::: info Further reading
- [Diesel getting started](https://diesel.rs/guides/getting-started)
- [Diesel API](https://docs.rs/diesel/latest/diesel/)
- [diesel-async](https://docs.rs/diesel-async/latest/diesel_async/)
- [SeaORM documentation](https://www.sea-ql.org/SeaORM/docs/index/)
- [SQLx documentation](https://docs.rs/sqlx/latest/sqlx/)
:::
