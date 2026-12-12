# Actix Web vs ASP.NET Core Controller API

Actix route macros and `web::scope` group endpoints by URL. ASP.NET Core groups actions in controller classes. The companion Actix app groups its routes under `/app`.

## Route organization

This comparison is about route organization, not controller object instances or ASP.NET scoped DI lifetimes.

<CodeSplitter>
<template #left>

```rust{1}
#[get("/")]
async fn root(
    service: web::Data<AppService>,
) -> impl Responder {
    service.greeting()
}
```

</template>
<template #right>

```csharp{1}
[ApiController]
[Route("[controller]")]
public class AppController : ControllerBase {
  [HttpGet]
  public string Hello() => "hello";
}
```

</template>
</CodeSplitter>

## Scopes

An Actix scope prefixes its routes. A controller route prefix performs a similar URL organization job.

<CodeSplitter>
<template #left>

```rust{1}
web::scope("/app")
    .service(root)
```

</template>
<template #right>

```csharp{1}
[Route("app")]
public class AppController : ControllerBase { }
```

</template>
</CodeSplitter>

## Path values

Actix extracts a typed path. ASP.NET model binding supplies an action argument.

<CodeSplitter>
<template #left>

```rust{1}
#[get("/increment/{count}")]
async fn increment(
    count: web::Path<i64>,
    query: web::Query<IncrementQuery>,
) -> HttpResponse {
    match count.into_inner()
        .checked_add(query.by.unwrap_or(1)) {
        Some(count) =>
            HttpResponse::Ok().json(
                Increment { count }),
        None =>
            HttpResponse::BadRequest().finish(),
    }
}
```

</template>
<template #right>

```csharp{1}
[HttpGet("increment/{count}")]
public string Increment(int count) =>
  $"{count}";
```

</template>
</CodeSplitter>

## Shared services

`web::Data` shares an application value. Controller constructor parameters are resolved by the ASP.NET service container; their lifetime depends on registration.

<CodeSplitter>
<template #left>

```rust{1}
async fn root(
    service: web::Data<AppService>,
) -> impl Responder {
    service.greeting()
}
```

</template>
<template #right>

```csharp{1}
public class AppController(
  AppService service
) : ControllerBase {
  public string Hello() => service.GetHello();
}
```

</template>
</CodeSplitter>

## POST handlers

A route macro associates a handler with an HTTP method. JSON deserialization occurs before the handler runs.

<CodeSplitter>
<template #left>

```rust{1}
#[post("/candidates")]
async fn create_candidate(
    candidate: web::Json<Candidate>,
) -> HttpResponse {
    // Validate first, then return 201.
    let candidate = candidate.into_inner();
    HttpResponse::Created().json(
        CandidateResponse {
            email: candidate.email,
            yoe: candidate.yoe,
        },
    )
}
```

</template>
<template #right>

```csharp{1}
[HttpPost("candidates")]
public IActionResult Create(
  [FromBody] Candidate body
) => Ok(body);
```

</template>
</CodeSplitter>

## Headers and middleware

A header check such as `x-role: admin` can be placed in middleware, but a client-controlled header alone is not authentication. Middleware can add `X-Server: actix` to a response.

<CodeSplitter>
<template #left>

```rust{1}
match request.headers().get("x-role") {
    None =>
        HttpResponse::Unauthorized().finish(),
    Some(value) if value == "admin" =>
        HttpResponse::Ok().body("Admin"),
    Some(_) =>
        HttpResponse::Forbidden().finish(),
}
```

</template>
<template #right>

```csharp{1}
var role = Request.Headers["x-role"];
var isAdmin = role == "admin";
```

</template>
</CodeSplitter>

## Testing

Actix provides `actix_web::test` for in-process requests. Controller apps can use ASP.NET Core integration testing facilities.

<CodeSplitter>
<template #left>

```rust{1}
let app = test::init_service(
    App::new().wrap(server_header())
        .configure(configure),
).await;
```

</template>
<template #right>

```csharp{1}
using var client = factory.CreateClient();
var response = await client.GetAsync("/app");
```

</template>
</CodeSplitter>

## Building the application

The entry point constructs an `HttpServer` factory. Each app wraps its routes with `server_header()` and calls `configure` to install services.

<CodeSplitter>
<template #left>

```rust
HttpServer::new(|| {
    App::new()
        .wrap(actix_app::server_header())
        .configure(actix_app::configure)
})
.bind(("0.0.0.0", 3000))?
.run()
.await
```

</template>
<template #right>

```csharp
var builder =
  WebApplication.CreateBuilder(args);
builder.Services.AddScoped<AppService>();
builder.Services.AddControllers();
var app = builder.Build();
app.MapControllers();
app.Run();
```

</template>
</CodeSplitter>

Inside `configure`, `web::Data::new(AppService)` supplies the service and `web::scope("/app")` groups four handlers. The OpenAPI route lives outside that scope.

The C# controller gets an `AppService` and logger through its constructor. Its actions are methods on an instance. An Actix scope is a routing group; it does not create a controller instance or an ASP.NET request scope.

## The four scoped routes

| Method and path | Purpose |
| --- | --- |
| GET `/app/` | Return the service greeting |
| GET `/app/increment/{count}` | Add `by`, defaulting to one |
| POST `/app/candidates` | Validate and return a candidate |
| GET `/app/admin` | Check the role header |

The increment handler extracts an `i64` and calls `checked_add`. Overflow produces 400. The test for a nonnumeric path expects 404, a useful reminder to test framework-specific extraction behavior rather than assume it matches ASP.NET model binding.

The controller's increment action is a small string-returning example. It is not a feature-for-feature implementation of the Actix increment endpoint.

## Candidate validation

The candidate has an email validator and a range validator for years of experience. The handler calls `validate()` after JSON extraction, then responds with either 422 and an error body or 201 and a JSON response.

<CodeSplitter>
<template #left>

```rust
if let Err(error) = candidate.validate() {
    return HttpResponse::UnprocessableEntity()
        .json(ErrorResponse {
            error: error.to_string(),
        });
}
```

</template>
<template #right>

```csharp
// Example with [ApiController]:
public record Candidate(
  [Required, EmailAddress] string Email,
  [Range(0, 50)] int Yoe
);
```

</template>
</CodeSplitter>

A malformed JSON body can fail during extraction, before this code runs. The sample does not persist a candidate or check for duplicate email addresses.

The controller sample is deliberately smaller. An ASP.NET controller can use DataAnnotations and `[ApiController]` model validation, but response shapes and status codes should be tested against the contract you want.

## The admin check

The route checks the header inside the handler. It returns 401 when `x-role` is absent, 403 when it has another value, and 200 with `Admin` when it is `admin`.

<CodeSplitter>
<template #left>

```rust
match request.headers().get("x-role") {
    None => {
        HttpResponse::Unauthorized().finish()
    }
    Some(value) if value == "admin" => {
        HttpResponse::Ok().body("Admin")
    }
    Some(_) => {
        HttpResponse::Forbidden().finish()
    }
}
```

</template>
<template #right>

```csharp
// Illustrative controller action:
var role = Request.Headers["x-role"];
if (role.Count == 0) return Unauthorized();
if (role != "admin") return StatusCode(403);
return Ok("Admin");
```

</template>
</CodeSplitter>

This demonstrates branching, not authentication. A caller can set this header itself; a production authorization policy needs a trusted identity and should only trust proxy headers from a verified boundary.

Actix also offers route guards for deciding which route matches. A guard that rejects a request can lead to route matching behavior instead of the explicit 401 or 403 above. The sample uses a handler check so it can select those responses.

## Response middleware

`server_header()` creates `DefaultHeaders` and the app wraps the entire application with it.

<CodeSplitter>
<template #left>

```rust
pub fn server_header() -> DefaultHeaders {
    DefaultHeaders::new()
        .add(("x-server", "actix"))
}
```

</template>
<template #right>

```csharp
app.Use(async (context, next) => {
  context.Response.Headers["x-server"]
    = "aspnet";
  await next(context);
});
```

</template>
</CodeSplitter>

The header reaches scoped routes, errors, and `/openapi.json`. This differs from the Axum candidate module, where the `X-Module` layer only wraps the candidate router.

Middleware order matters when one layer short-circuits or changes a response. Check actual headers on both success and failure, as the Actix tests do.

## OpenAPI

Each endpoint has a `utoipa::path` annotation. `ApiDoc` collects those paths and the serializable schema types; `/openapi.json` returns the document.

<CodeSplitter>
<template #left>

```rust
#[derive(OpenApi)]
#[openapi(
    paths(root, increment,
          create_candidate, admin),
    components(schemas(Candidate,
        CandidateResponse, ErrorResponse,
        Increment))
)]
pub struct ApiDoc;
```

</template>
<template #right>

```csharp
// Register before building the app:
builder.Services.AddOpenApi();
// Map after building the app:
app.MapOpenApi();
```

</template>
</CodeSplitter>

The test checks that the document contains the GET operation for `/app/admin`. Add similar assertions for response codes when those are part of your public API.

## Testing without a listener

`actix_web::test::init_service` initializes the same configured app in process. `TestRequest` creates a request and `call_service` sends it through the service stack.

<CodeSplitter>
<template #left>

```rust
let app = test::init_service(
    App::new()
        .wrap(server_header())
        .configure(configure),
).await;
let request = test::TestRequest::get()
    .uri("/app/")
    .to_request();
let response = test::call_service(&app, request)
    .await;
assert_eq!(response.status(), StatusCode::OK);
```

</template>
<template #right>

```csharp
// With Microsoft.AspNetCore.Mvc.Testing:
using var factory =
  new WebApplicationFactory<Program>();
using var client = factory.CreateClient();
var response = await client.GetAsync("/app/");
Assert.Equal(HttpStatusCode.OK,
  response.StatusCode);
```

</template>
</CodeSplitter>

The tests check the greeting, increment, validation, role responses, header, and OpenAPI document. They do not exercise a TCP listener or TLS termination.

ASP.NET integration tests can create a test host and send requests with an `HttpClient`. Both approaches exercise more of the HTTP pipeline than calling a handler method directly.

## Performance (HttpArena)

[![HttpArena Actix vs Carter](/assets/http-arena-actix-vs-carter.png)](https://http-arena.com/compare/all/#actix-vs-carter)

On 2026-12-11 Actix scored 5,158 against Carter at 2,192, winning all nine composite tests. The Actix entry uses mimalloc and LTO. At Latency-10K, Carter used 145 MiB against Actix at 300 MiB, while Actix used 26.6% CPU against 113.7% for Carter, about 4.3 times less. Carter is a Minimal API framework, so this benchmark is not a controller comparison.


### Workload details

The 2026-12-11 HTTP/1.1 measurements below compare Actix with Carter, not the controller sample. The benchmark's Actix entry enables mimalloc and link-time optimization, so those build choices are part of the comparison.

| Workload | Actix RPS | Carter RPS |
| --- | ---: | ---: |
| Baseline 4096 | 2,905,625 | 1,307,998 |
| Limited connections 4096 | 1,144,727 | 458,353 |
| Async 32000 | 2,014,158 | 1,147,837 |
| JSON Comp 4096 | 586,605 | 392,542 |
| JSON Comp 16384 | 573,534 | 402,179 |
| JSON TLS 4096 | 1,346,577 | 534,622 |
| Latency 10K | 9,981 | 9,979 |

| Latency 10K metric | Actix | Carter |
| --- | ---: | ---: |
| Average | 74.7 µs | 108.3 µs |
| p99 | 107.0 µs | 118.0 µs |
| CPU | 26.6% | 113.7% |
| Memory | 300 MiB | 145 MiB |

Carter uses less memory in this particular test, despite Actix's CPU and latency advantage. Allocators, concurrency, and application behavior matter; one row cannot predict a different deployment.

Rust is especially appealing when predictable latency without GC pauses and compile-time data-race checks matter. ASP.NET brings first-party DI, logging, authentication and mature tooling to business applications.

## Container images

The Actix Dockerfile compiles a release build in a Rust image, then copies the executable to Debian slim. It exposes port 3000.

<CodeSplitter>
<template #left>

```dockerfile
FROM rust:1.100 AS build
WORKDIR /app
COPY . .
RUN cargo build --release -p actix-app
FROM debian:bookworm-slim
COPY --from=build \
  /app/target/release/actix-app \
  /usr/local/bin/actix-app
EXPOSE 3000
CMD ["actix-app"]
```

</template>
<template #right>

```dockerfile
FROM mcr.microsoft.com/dotnet/sdk:11.0 AS build
WORKDIR /app
COPY webapi-controllers.csproj ./
RUN dotnet restore
COPY . ./
RUN dotnet publish -c Release \
  -o /app/published-app
FROM mcr.microsoft.com/dotnet/aspnet:11.0
WORKDIR /app
COPY --from=build /app/published-app ./
ENTRYPOINT ["dotnet", "webapi-controllers.dll"]
```

</template>
</CodeSplitter>

The controller Dockerfile publishes with the .NET SDK and runs on the ASP.NET runtime image. A smaller runtime stage excludes the SDK, though actual image sizes depend on base image and build settings.
