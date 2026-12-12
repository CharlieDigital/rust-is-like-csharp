# Axum vs ASP.NET Core Minimal API

Axum builds a router from handlers and extractors. ASP.NET Core Minimal APIs map routes to delegates. Both make a small HTTP service easy to read.

## Routes

The Axum app maps `/`, `/health`, and `/increment/{count}`. Carter adds modules to a Minimal API host.

<CodeSplitter>
<template #left>

```rust{1}
Router::new()
    .route("/", get(root))
    .route("/health", get(health))
```

</template>
<template #right>

```csharp{1}
app.MapGet("/", () => "Hello, World!");
app.MapCarter();
```

</template>
</CodeSplitter>

## Path and query

The increment endpoint defaults `by` to one. Axum uses checked addition and returns 400 for overflow.

<CodeSplitter>
<template #left>

```rust{1}
async fn increment(
    Path(count): Path<i64>,
    Query(query): Query<IncrementQuery>,
) -> Result<Json<Increment>, StatusCode> {
    count.checked_add(query.by.unwrap_or(1))
        .map(|count| Json(Increment { count }))
        .ok_or(StatusCode::BAD_REQUEST)
}
```

</template>
<template #right>

```csharp{1}
app.MapGet("/increment/{count:int}",
  (int count, int by = 1) =>
    TypedResults.Ok(new { count = count + by })
);
```

</template>
</CodeSplitter>

## Request bodies

Axum extractors run in argument order. A body-consuming extractor such as `Json` must be last because the body can only be consumed once.

<CodeSplitter>
<template #left>

```rust{1}
async fn create_candidate(
    State(formatter): State<
        Arc<CandidateFormatter>,
    >,
    Json(candidate): Json<Candidate>,
) -> Response {
    // Validation and response omitted here.
    (StatusCode::CREATED,
        Json(formatter.format(candidate)))
        .into_response()
}
```

</template>
<template #right>

```csharp{1}
group.MapPost("/",
  (Candidate c, CandidateFormatter f) =>
    TypedResults.Created("/candidates",
      f.Format(c))
);
```

</template>
</CodeSplitter>

## Validation

The Axum handler calls `validator::Validate` and maps validation errors to 422. It maps the existing `ada@example.com` case to 409. Carter registers `AddValidation()` and checks the duplicate in an endpoint filter. Malformed JSON can fail before either handler runs.

<CodeSplitter>
<template #left>

```rust{1}
#[derive(Deserialize, Validate)]
struct Candidate {
    #[validate(email)]
    email: String,
    #[validate(range(min = 0, max = 50))]
    yoe: i32,
}
```

</template>
<template #right>

```csharp{1}
public record Candidate(
  [property: EmailAddress] string Email,
  [property: Range(0, 50)] int Yoe
);
```

</template>
</CodeSplitter>

## State and lifetimes

Axum passes shared `State<Arc<CandidateFormatter>>` explicitly. Carter resolves `CandidateFormatter` from DI; this app registers it as a singleton. ASP.NET also supports scoped services per request, which is a different lifetime from shared Axum state.

<CodeSplitter>
<template #left>

```rust{1}
let formatter = Arc::new(
    CandidateFormatter,
);
let app = router.with_state(formatter);
```

</template>
<template #right>

```csharp{1}
builder.Services
  .AddSingleton<CandidateFormatter>();
```

</template>
</CodeSplitter>

## Middleware

The candidate router adds `X-Module: candidates` to responses, including error responses. Carter adds the same header in its endpoint filter.

<CodeSplitter>
<template #left>

```rust{1}
let mut response = next.run(request).await;
response.headers_mut().insert(
    "x-module",
    HeaderValue::from_static("candidates"),
);
```

</template>
<template #right>

```csharp{1}
ctx.HttpContext.Response.Headers[
  "X-Module"] = "candidates";
```

</template>
</CodeSplitter>

## Testing and OpenAPI

The Axum app derives `utoipa::OpenApi`, serves `/openapi.json`, and tests requests with `tower::ServiceExt::oneshot`. Carter registers OpenAPI with `AddOpenApi()`.

<CodeSplitter>
<template #left>

```rust{1}
let response = app()
    .oneshot(request)
    .await
    .unwrap();
```

</template>
<template #right>

```csharp{1}
builder.Services.AddOpenApi();
app.MapOpenApi();
```

</template>
</CodeSplitter>

## Async safety

Axum handlers need `Send` futures. Do not hold a `std::sync::MutexGuard` across `.await`; finish the critical section first, or use an async-aware lock when it must span the await.

## A request from start to finish

Send a candidate to the application. The router nests a candidate router at `/candidates`, then applies the module middleware to that router.

```http
POST /candidates HTTP/1.1
Content-Type: application/json

{"email":"alan@example.com","yoe":5}
```

Axum deserializes the body into `Candidate`. The handler validates the email and checks that years of experience is between zero and fifty, inclusive.

On success it calls `CandidateFormatter`, returns 201, sets `Location: /candidates`, and serializes the response. The formatter adds a label such as `alan@example.com (5 years)`.

```json
{
  "email": "alan@example.com",
  "yoe": 5,
  "label": "alan@example.com (5 years)"
}
```

That `Location` is a collection URL in this example. The app does not implement a candidate storage endpoint, so it is not a URL to a persisted record.

## Invalid candidates

Validation and business rules are separate checks. The former returns 422 with a JSON error message; the special duplicate email returns 409 with `Email is already taken.`

```http
POST /candidates HTTP/1.1
Content-Type: application/json

{"email":"bad","yoe":51}
```

The handler calls `candidate.validate()` before checking for the duplicate. If both rules would fail, validation wins. JSON extraction itself can reject an unreadable body before the handler is called.

The duplicate check is intentionally small. A real application should enforce uniqueness in its database too: two concurrent requests could otherwise pass a read-before-write check.

Carter uses DataAnnotations on the record and registers `AddValidation()`. The Carter endpoint filter checks `ada@example.com` and returns a typed conflict result. Don't assume its validation response body or status is identical to the Axum version without testing it.

## The module header

The Axum middleware waits for the next service and then modifies its response:

<CodeSplitter>
<template #left>

```rust
async fn module_header(
    request: Request, next: Next,
) -> Response {
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        "x-module",
        HeaderValue::from_static("candidates"),
    );
    response
}
```

</template>
<template #right>

```csharp
group.AddEndpointFilter(async (ctx, next) => {
  ctx.HttpContext.Response.Headers["X-Module"]
    = "candidates";
  return await next(ctx);
});
```

</template>
</CodeSplitter>

The layer belongs to the nested candidate router. The header appears on its successful and error responses, but the root and health routes are outside that layer.

Carter's endpoint filter writes the same header for the candidate group. Filters and middleware differ in when they run and what they can inspect, so test rejection paths when changing their order.

## State and async work

`Arc` shares ownership of the formatter. It does not make mutable data magically safe: mutable shared state needs a synchronization strategy too.

A handler future may move between executor threads. Holding a `std::sync::MutexGuard` over an `.await` can make the future fail the `Send` bound. Copy or clone the needed data inside a short lock scope, release the guard, and then await the I/O.

ASP.NET's request scope is a container-managed lifetime. Axum's state is supplied to a router explicitly; create request-local values in the handler or an extractor when you need them.

## OpenAPI and Scalar

`utoipa` gathers annotated paths and schemas into `ApiDoc`. The Axum app serves the resulting document at `/openapi.json`.

<CodeSplitter>
<template #left>

```rust
#[derive(OpenApi)]
#[openapi(
    paths(root, health, increment,
          create_candidate),
    components(schemas(Health, Candidate,
        CandidateResponse, ErrorResponse,
        Increment))
)]
pub struct ApiDoc;
```

</template>
<template #right>

```csharp
builder.Services.AddOpenApi();
// After building the app:
app.MapOpenApi();
app.MapScalarApiReference();
```

</template>
</CodeSplitter>

The Carter host registers `AddOpenApi()`, maps the document with `MapOpenApi()`, and maps Scalar with `MapScalarApiReference()`. The Axum app serves a document but does not itself mount a Scalar UI.

The schema describes a contract; it does not execute validation. Keep annotations and handlers in step and test the generated document when adding a route.

## In-process tests

The Rust tests build the router and use `tower::ServiceExt::oneshot` to send a request without binding a socket.

<CodeSplitter>
<template #left>

```rust
let response = app()
    .oneshot(
        Request::builder()
            .uri("/health")
            .body(Body::empty())
            .unwrap(),
    )
    .await
    .unwrap();
assert_eq!(response.status(), StatusCode::OK);
```

</template>
<template #right>

```csharp
// With Microsoft.AspNetCore.Mvc.Testing:
using var factory =
  new WebApplicationFactory<Program>();
using var client = factory.CreateClient();
var response = await client.GetAsync("/health");
Assert.Equal(HttpStatusCode.OK,
  response.StatusCode);
```

</template>
</CodeSplitter>

The tests also read response bodies and check the candidate header on both conflict and validation errors. They check an invalid path value, integer overflow, and the OpenAPI path entry.

These tests exercise the router stack, not a real TCP listener or reverse proxy. Add network-level tests when deployment configuration matters.

## Performance (HttpArena)

[![HttpArena Axum vs ASP.NET Minimal](/assets/http-arena-axum-vs-minimal.png)](https://http-arena.com/compare/all/#axum-vs-aspnet-minimal)

On 2026-12-11 the HTTP/1.1 composite was 2,658 for Axum and 2,384 for ASP.NET Minimal, with six wins to five. ASP.NET led Baseline, Async 32K and JSON Comp; Axum led Short-lived and JSON TLS. At Latency-10K, Axum used 82 MiB and 22.7% CPU versus 164 MiB and 95.1% for Minimal. These workloads are measurements, not a prediction for your service.


### Workload details

The 2026-12-11 HTTP/1.1 results give useful context for the composite above. Throughput is requests per second; the CPU figure can exceed 100% because the machine has multiple cores.

| Workload | Axum RPS | Minimal RPS |
| --- | ---: | ---: |
| Baseline 4096 | 1,080,638 | 1,160,021 |
| Limited connections 4096 | 685,038 | 455,028 |
| Async 32000 | 248,322 | 944,802 |
| JSON Comp 4096 | 268,142 | 326,688 |
| JSON Comp 16384 | 235,317 | 326,851 |
| JSON TLS 4096 | 967,831 | 475,071 |
| Latency 10K | 9,983 | 9,982 |

| Latency 10K metric | Axum | Minimal |
| --- | ---: | ---: |
| Average | 71.0 µs | 122.9 µs |
| p99 | 102.0 µs | 130.0 µs |
| CPU | 22.7% | 95.1% |
| Memory | 82 MiB | 164 MiB |

The aggregate and the individual rows answer different questions. Minimal's async-32000 result is much higher, while Axum's JSON TLS result is about twice as high. Pick a workload resembling your own and measure your entire application.

Rust's lack of garbage collection helps avoid GC pauses, but disk, network, locking, and scheduling still affect tail latency. ASP.NET offers fast incremental builds, first-party DI, logging, authentication, OpenAPI and EF Core, which can make ordinary business services pleasant to ship.

## Container images

The Rust Dockerfile builds a release binary in `rust:1.100` and copies it into `debian:bookworm-slim`. It exposes port 3000 and starts `axum-app`.

<CodeSplitter>
<template #left>

```dockerfile
FROM rust:1.100 AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p axum-app
FROM debian:bookworm-slim
COPY --from=build \
  /app/target/release/axum-app \
  /usr/local/bin/axum-app
EXPOSE 3000
CMD ["axum-app"]
```

</template>
<template #right>

```dockerfile
FROM mcr.microsoft.com/dotnet/sdk:11.0 AS build
WORKDIR /app
COPY webapi-carter.csproj ./
RUN dotnet restore
COPY . ./
RUN dotnet publish -c Release \
  -o /app/published-app
FROM mcr.microsoft.com/dotnet/aspnet:11.0
WORKDIR /app
COPY --from=build /app/published-app ./
ENTRYPOINT ["dotnet", "webapi-carter.dll"]
```

</template>
</CodeSplitter>

The Carter Dockerfile uses the .NET SDK to publish and an ASP.NET runtime image to run. Both use multiple stages so build tools stay out of the final image. Build from the context expected by each Dockerfile; relative `COPY` paths depend on that context.

For local development, run the Rust app with `cargo run -p axum-app` and request `http://localhost:3000/health`. The container build uses the repository's Rust workspace as its build context.

Carter's runtime image exposes port 3004. Container port exposure is documentation for the image; publish a port when starting a container if clients need to reach it from the host.
