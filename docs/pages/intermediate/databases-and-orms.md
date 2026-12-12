# Databases and ORMs

Data-access layers help applications turn database rows into domain models, read and write records, and manage schema changes. An ORM adds a model of entities and relationships, often with change tracking and migrations. A smaller SQL toolkit can map query results without hiding the SQL or managing an entity graph.

In .NET, Microsoft's first-party [Entity Framework Core (EF Core)](https://github.com/dotnet/efcore) provides an ORM with providers for several databases. [NHibernate](https://github.com/nhibernate/nhibernate-core) is another established ORM. [Dapper](https://github.com/DapperLib/Dapper) is a micro-ORM: it maps results efficiently while leaving SQL and much of the database work to the application.

Rust offers several approaches. [SQLx](https://github.com/launchbadge/sqlx) is an async SQL toolkit closer to Dapper, with macros that can verify SQL against a database schema at compile time. [SeaORM](https://www.sea-ql.org/SeaORM/) is an async ORM with entities and an ActiveRecord-style model. [Diesel](https://diesel.rs/) builds queries with a compile-time typed SQL DSL. For direct access, drivers such as [tokio-postgres](https://github.com/sfackler/rust-postgres) and [rusqlite](https://github.com/rusqlite/rusqlite) offer lower-level APIs.

This page compares SQLx and SeaORM patterns with EF Core, from models and joins to migrations and tests. The SQLx companion uses SQLite; the EF Core app uses PostgreSQL. EF Core's LINQ queries and change tracking can make CRUD work especially productive, while SQLx keeps SQL and database operations explicit.

::: tip A focus on productivity
For a CRUD-heavy service, compare the effort to compose queries, update related records, and evolve a schema. EF Core and LINQ can remove substantial repetitive code; inspect the generated SQL when query behavior matters.
:::

::: tip Source code
See the [SQLx API](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/rust/sqlx-api) and [EF Core API](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/csharp/ef-api) companions.
:::

## Models

SQLx maps rows to structs with `FromRow`. SeaORM derives an entity model; EF Core defines `Runner`, `Race`, and `RaceResult` entities with navigation properties.

<CodeSplitter>
<template #left>

```rust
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

```csharp
public class Runner {
  public int Id { get; set; }
  public required string Name { get; set; }
  public required string Email { get; set; }
  public required string Country { get; set; }
}
```

</template>
</CodeSplitter>

A SeaORM entity derives `DeriveEntityModel` and declares its table and primary key. Relations connect entities for typed queries. Unlike an EF Core entity tracked by a `DbContext`, this model is used through SeaORM's entity and active-model APIs.

```rust
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "runners")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i32,
    pub name: String,
    pub email: String,
    pub country: String,
}
```

## Three-table joins and typed projections

The SQLx `top10` query joins results to runners and races. Its aliases match `RunnerRaceResult` fields; `query_as` maps the returned rows at runtime.

<CodeSplitter>
<template #left>

```rust
#[derive(sqlx::FromRow)]
struct RunnerRaceResult {
    runner_name: String,
    race_name: String,
    position: i64,
    time_seconds: i64,
    race_date: String,
}
let rows = sqlx::query_as::<
    _, RunnerRaceResult,
>(
    "SELECT runners.name AS runner_name, \
     races.name AS race_name, \
     race_results.position, \
     race_results.time_seconds, \
     races.date AS race_date \
     FROM race_results \
     JOIN runners ON \
       runners.id = race_results.runner_id \
     JOIN races ON \
       races.id = race_results.race_id \
     WHERE runners.email = ? \
       AND race_results.position <= 10 \
     ORDER BY race_results.position, races.id",
)
.bind(email)
.fetch_all(pool)
.await?;
```

</template>
<template #right>

```csharp
var rows = await db.Runners
  .Where(r => r.Email == email)
  .SelectMany(r => r.RaceResults!)
  .Where(f => f.Position <= 10)
  .OrderBy(f => f.Position)
  .ThenBy(f => f.Race.Id)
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

The LINQ projection uses the same relationships as the repository, with its final projection before materialization. Renaming `Runner.Name` makes each C# query that still refers to that property fail compilation, without connecting to a database. SQL aliases and strings do not get that ordinary C# compiler check.

The SQLx app stores dates as text and time as integer seconds; the EF model uses `DateTime` and `TimeSpan`. Their ordering also differs: the SQLx example breaks ties by race ID, while the repository orders only by position.

## Composable dynamic queries

Optional filters and pagination are common in CRUD endpoints. Bind values in SQLx; append LINQ expressions to `IQueryable` before executing the query. This illustrative model adds `years_of_experience` / `YearsOfExperience` to the runner.

<CodeSplitter>
<template #left>

```rust
let mut q = sqlx::QueryBuilder::new(
    "SELECT * FROM runners WHERE 1=1",
);
if let Some(country) = country {
    q.push(" AND country = ")
        .push_bind(country);
}
if let Some(min_yoe) = min_yoe {
    q.push(" AND years_of_experience >= ")
        .push_bind(min_yoe);
}
q.push(" ORDER BY id LIMIT ")
    .push_bind(limit)
    .push(" OFFSET ")
    .push_bind(offset);
let rows = q.build_query_as::<Runner>()
    .fetch_all(pool).await?;
```

</template>
<template #right>

```csharp
IQueryable<Runner> q = db.Runners;
if (country is not null)
  q = q.Where(r => r.Country == country);
if (minYoe is not null)
  q = q.Where(r =>
    r.YearsOfExperience >= minYoe.Value);
var rows = await q.OrderBy(r => r.Id)
  .Skip(offset)
  .Take(limit)
  .ToListAsync();
```

</template>
</CodeSplitter>

Each LINQ property reference and expression is compiler-checked. Translation still depends on the EF provider, and pagination needs a stable ordering. Validate bounds on `limit` and `offset` in the endpoint.

## Compile-time SQL checks vs model-first LINQ

SQLx's `query_as!` validates literal SQL against the real database dialect and schema at build time. Supply `DATABASE_URL` or prepare `.sqlx/` offline metadata with `cargo sqlx prepare`. This can check SQL features such as CTEs, window functions, and PostgreSQL JSONB against the target schema.

```rust
let rows = sqlx::query_as!(
    Runner,
    "SELECT id, name, email, country FROM runners"
)
.fetch_all(pool)
.await?;
```

Refresh offline metadata when queries or schema change. The companion uses runtime `query_as`, not the macro. Parameters differ by dialect: SQLite uses `?`, while PostgreSQL uses `$1` and subsequent numbered placeholders.

EF Core compiles LINQ against the C# model without a live database. A model that has drifted from the database, or an expression the provider cannot translate, can still fail at runtime. Neither approach replaces integration tests for permissions, data, and provider behavior.

## Relationships and eager loading

SQLx makes joins and output shapes explicit, as in `top10`. EF Core can load an entity graph using navigation properties. Choose the related data a request needs: loading every relationship can add unnecessary queries or rows:

<CodeSplitter>
<template #left>

```rust
let results = sqlx::query_as::<_, RaceResult>(
    "SELECT * FROM race_results \
     WHERE runner_id = ?",
)
.bind(runner_id)
.fetch_all(pool)
.await?;
```

</template>
<template #right>

```csharp
var runner = await db.Runners
  .Include(r => r.RaceResults)
  .Include(r => r.Races)
  .AsSplitQuery()
  .FirstAsync(r => r.Email == email);
```

</template>
</CodeSplitter>

Multiple collection includes in one SQL query can multiply rows in a Cartesian explosion. `AsSplitQuery()` avoids that join multiplication by issuing separate queries, with extra round trips and possible consistency differences if data changes between them.

## Mutations, change tracking, and transactions

SQLx executes writes explicitly. SeaORM uses an `ActiveModel` with `Set(...)` for changed values and `Unchanged(...)` for existing values. EF Core tracks loaded entities and writes changes with `SaveChangesAsync()`.

<CodeSplitter>
<template #left>

```rust
let mut tx = pool.begin().await?;
sqlx::query(
    "UPDATE runners SET name = ? WHERE id = ?",
)
.bind(name)
.bind(id)
.execute(&mut *tx)
.await?;
tx.commit().await?;
```

</template>
<template #right>

```csharp
var runner = await db.Runners.FindAsync(id);
if (runner is not null) {
  runner.Name = name;
  await db.SaveChangesAsync();
}
```

</template>
</CodeSplitter>

For an insert, SQLx executes an `INSERT` with bound values; EF uses `db.Runners.Add(...)` before saving. A single `SaveChangesAsync()` is transactional when supported by the provider. Use `BeginTransactionAsync()` and commit explicitly when multiple saves must succeed together. Dropping an uncommitted SQLx transaction rolls it back.

## Migrations

SQLx migrations are versioned SQL files written for the target database. EF Core generates migrations from model changes, giving the team a starting point that can be reviewed and edited. Both approaches require an upgrade plan for existing data, especially when a change removes or converts a column.

Set the appropriate database connection and review migration SQL before applying it.

```sh
sqlx migrate add create_runners
sqlx migrate run

dotnet ef migrations add CreateRunner
dotnet ef database update
```

The SQLx demo's `migrate` function instead runs `CREATE TABLE IF NOT EXISTS`; it is not a versioned upgrade history.

## Raw SQL, testing, and choosing a tool

SQLx queries are SQL already, which makes database-specific features available directly. EF Core also supports parameterized SQL for entity queries when LINQ is awkward or a provider cannot translate the desired expression:

```csharp
var runners = await db.Runners
  .FromSql($"SELECT * FROM runners WHERE country = {country}")
  .ToListAsync();
```

Interpolated values in `FromSql` become parameters. Inspect generated SQL and query plans for expensive operations.

The Rust tests use `SqlitePoolOptions::new().max_connections(1)` with `sqlite::memory:`. Separate in-memory SQLite connections normally have separate databases. SQLite differs from PostgreSQL in dialect, types, locking, and translation, so also test against the production provider.

## Compile-time query DSL: Diesel

Teams that want EF Core-style typed joins and composable queries without writing SQL strings or connecting to a live database at build time often reach for [Diesel](https://diesel.rs/). Rather than defining entity classes first, Diesel generates a `schema.rs` file of `diesel::table!` and `diesel::joinable!` macros from SQL migrations (`diesel print-schema`), then checks joins, column types, and nullability through Rust's trait system at compile time.

The illustrative snippets below show Diesel's equivalents to the three-table join and dynamic query earlier on this page (assuming generated `schema.rs` definitions and `#[derive(Queryable)]` structs):

```rust
use diesel::prelude::*;
use crate::schema::{races, race_results, runners};

// Three-table join and typed projection (checked against schema.rs)
fn top10(conn: &mut PgConnection, email: &str) -> QueryResult<Vec<RunnerRaceResult>> {
    race_results::table
        .inner_join(runners::table)
        .inner_join(races::table)
        .filter(runners::email.eq(email))
        .filter(race_results::position.le(10))
        .order((race_results::position.asc(), races::id.asc()))
        .select((
            runners::name,
            races::name,
            race_results::position,
            race_results::time_seconds,
            races::date,
        ))
        .load::<RunnerRaceResult>(conn)
}

// Dynamic filtering via .into_boxed() (Diesel's analogue to IQueryable<T>)
fn search_runners(
    conn: &mut PgConnection,
    country: Option<&str>,
    min_yoe: Option<i32>,
    offset: i64,
    limit: i64,
) -> QueryResult<Vec<Runner>> {
    let mut q = runners::table.into_boxed();
    if let Some(c) = country {
        q = q.filter(runners::country.eq(c));
    }
    if let Some(yoe) = min_yoe {
        q = q.filter(runners::years_of_experience.ge(yoe));
    }
    q.order(runners::id.asc())
        .offset(offset)
        .limit(limit)
        .select(Runner::as_select())
        .load(conn)
}
```

Compared with EF Core + LINQ, Diesel catches invalid joins and column-type mismatches before the program runs, with zero runtime reflection overhead. The trade-offs are maintaining `schema.rs` alongside migrations, splitting read (`Queryable`/`Selectable`) and write (`Insertable`/`AsChangeset`) structs, boxing dynamic queries with `.into_boxed()`, adding [`diesel-async`](https://docs.rs/diesel-async/latest/diesel_async/) for Tokio async services (core Diesel is synchronous), giving up `DbContext`-style change tracking, and diagnosing dense trait-bound compiler errors when a query does not type-check.

::: info Further reading
- [Diesel Getting Started Guide](https://diesel.rs/guides/getting-started) -- migrations, `diesel print-schema`, and CRUD walkthroughs
- [`diesel` API docs](https://docs.rs/diesel/latest/diesel/) -- query DSL, `Queryable`/`Selectable`, and `into_boxed()`
- [`diesel-async` docs](https://docs.rs/diesel-async/latest/diesel_async/) -- async connection pools for Tokio, Axum, and Actix Web
- [SeaORM docs](https://www.sea-ql.org/SeaORM/docs/index/) and [SQLx docs](https://docs.rs/sqlx/latest/sqlx/) -- async entity ORM and compile-time checked SQL alternatives
:::
