# How Do I Interface with the Backend?

OpenAPI describes an HTTP service's paths, parameters, request bodies, responses, and schemas in a document that tools can read. In a *contract-first* workflow, that document guides the server and client implementations. In a *code-first* workflow, the service generates the document from its endpoint definitions and associated metadata. Either way, the contract can feed client generation, interactive documentation, and API gateways.

In Rust, `utoipa` can generate an OpenAPI document from annotated types and endpoints, with Scalar or Swagger UI available to present it. Tools such as `progenitor` and OpenAPI Generator can generate clients from a document. In .NET, `Microsoft.AspNetCore.OpenApi` generates documents from endpoint signatures and metadata; Scalar can display them, while Kiota, NSwag, and OpenAPI Generator can produce typed clients.

A generated client removes much of the repeated request and response code, but it cannot prove that a deployed service matches its document. Keep the contract and service behavior in step, and test the integration.

## Define the Boundary

<CodeSplitter>
  <template #left>

```rust{1}
#[derive(serde::Serialize, utoipa::ToSchema)]
struct Contact {
    id: i32,
    name: String,
}
```

  </template>
  <template #right>

```csharp{1}
public record Contact(
  int Id,
  string Name
);
```

  </template>
</CodeSplitter>

`ToSchema` lets utoipa describe the Rust type. Serde controls JSON serialization; check attributes such as renames and optional fields against the resulting schema. In ASP.NET Core, the OpenAPI generator can describe the C# record used by an endpoint.

These are public transport models. Keep database-only fields and secrets out of them. Decide how names appear on the wire and check the exported JSON rather than assuming Rust and .NET use identical defaults.

## Describe a Route

<CodeSplitter>
  <template #left>

```rust
#[utoipa::path(
    get, path = "/contacts/{id}",
    params(("id" = i32, Path)),
    responses((status = 200, body = Contact))
)]
async fn get_contact() { /* ... */ }
```

  </template>
  <template #right>

```csharp
app.MapGet("/contacts/{id}",
  (int id) => TypedResults.Ok(
    new Contact(id, "Ada")
  ));
```

  </template>
</CodeSplitter>

The Rust attribute describes the operation and response. The handler body is omitted here; a real handler must accept the path parameter and return the documented response. The C# Minimal API returns a typed result from a concrete route.

Document error responses as well as success. Authentication, validation, and not-found responses are part of the contract that client authors need to handle.

The [axum application](https://github.com/CharlieDigital/rust-is-like-csharp/tree/main/src/rust/axum-app) has a complete example with annotated paths, schemas, and an `/openapi.json` route. Its candidate endpoint documents success, conflict, and validation errors.

## Build the Document

<CodeSplitter>
  <template #left>

```rust
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(paths(get_contact))]
struct ApiDoc;
```

  </template>
  <template #right>

```csharp
var builder =
  WebApplication.CreateBuilder(args);
builder.Services.AddOpenApi();
var app = builder.Build();
app.MapOpenApi();
```

  </template>
</CodeSplitter>

The Rust derive collects annotated operations into `ApiDoc`. Register the schemas and paths that your application exposes. The C# setup registers OpenAPI services and maps the document endpoint; it also needs the appropriate ASP.NET Core OpenAPI package.

A document endpoint is convenient during development. For client generation in CI, exporting a file without starting a listening server avoids coordinating a port and a background process.

## Export Rust OpenAPI Without a Server

With `utoipa` and an `ApiDoc` defined in the same crate or exposed by a library, a small binary can write the document directly:

```rust
use std::error::Error;
use std::fs;
use utoipa::OpenApi;
use axum_app::ApiDoc;

fn main() -> Result<(), Box<dyn Error>> {
    let json = ApiDoc::openapi().to_pretty_json()?;
    fs::write("openapi.json", json)?;
    Ok(())
}
```

This calls the same `ApiDoc` used by the application. It does not start Axum or bind a socket. Add the binary to a project with the required dependencies and run it from the intended output directory.

The standalone [h01 example](https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/src/rust/guide-examples/examples/h01_export_openapi.rs) demonstrates pretty-printing a small hand-built document with `serde_json`; it does not use utoipa or export the Axum application's schema:

```shell
cargo run -p guide-examples --example h01_export_openapi
```

That sample prints JSON to standard output. Redirect it to a file if you want to inspect it; its empty paths are illustrative and do not describe the Axum routes.

## Export an ASP.NET Core Document

[ASP.NET Core OpenAPI support](https://learn.microsoft.com/en-us/aspnet/core/fundamentals/openapi/overview) provides `AddOpenApi` and `MapOpenApi`. The `Microsoft.Extensions.ApiDescription.Server` package supports build-time document generation. Configure the output location and document options in the project file as needed.

```xml
<PropertyGroup>
  <GenerateDocumentationFile>true</GenerateDocumentationFile>
  <OpenApiDocumentsDirectory>./openapi</OpenApiDocumentsDirectory>
</PropertyGroup>
```

`GenerateDocumentationFile` emits XML documentation comments. With the supported ASP.NET Core OpenAPI XML comment integration, summaries and parameter comments can appear in the generated document. Verify the generated descriptions in your SDK and package configuration.

::: info Minimal APIs and Controllers
The `IEndpoint` / `IEndpointHandler` organization described here is for Minimal APIs, not Controller APIs. These are application-defined interfaces, not framework requirements. `IEndpointHandler` is an empty marker interface; it has no endpoint behavior of its own.
:::

One convention uses `IEndpoint` to group route mapping and a marker to discover handlers for dependency injection:

```csharp
public interface IEndpoint {
  void MapEndpoints(IEndpointRouteBuilder endpoints);
}

public interface IEndpointHandler { }
```

The application must register and invoke these implementations itself. A library such as Scrutor can scan assemblies for registration. Controllers have their own discovery and routing conventions.

## Generate Clients

[Kubb](https://kubb.dev/) can generate TypeScript types and clients from the JSON document. Install and pin its CLI and the plugins needed by the frontend. Point its configuration at the exported file, then run the generator and type-check the consuming application.

[progenitor](https://github.com/oxidecomputer/progenitor) generates Rust clients from OpenAPI. [OpenAPI Generator](https://openapi-generator.tech/) supports many client languages. Their supported OpenAPI versions and generated APIs differ, so try the actual schema with the pinned version before adopting a tool.

Stable operation IDs help keep generated method names predictable. Check nullable fields, enum representations, authentication, and non-success responses in the generated code. Do not hand-edit generated files: update the API or generator configuration and regenerate them.

## Check the Contract in CI

Export the schema from the same revision as the server, generate the client, and compile or type-check its consumer. Review schema and generated-client changes together. A removed field or changed response can then surface before deployment.

Add integration tests against a running service as well. The schema cannot prove that a handler returns the documented status, that authorization is configured correctly, or that a network call will succeed.

When client and server deploy separately, plan compatible changes across both releases. Adding an optional response field is usually easier to roll out than removing a required field, but each generator and consumer has its own compatibility rules.

## Inspect the Export

Before generating a client, open the JSON and check its `openapi`, `info`, and `paths` entries. Confirm that each route and HTTP method appears under the path used by callers. A missing registration can leave a working endpoint out of the document.

Check the response status and media type for each operation. A schema for a JSON success response does not describe a plain-text error automatically. Add the error model and status to the operation description where appropriate.

For request models, compare required fields with actual validation. A field that is syntactically present may still fail a business rule. Document those rules and test the server response; generated types alone cannot encode every constraint.

## Authentication and Deployment

If the API requires authentication, describe the security scheme and apply it to the relevant operations. Check the generated client for how it accepts credentials. Do not put real tokens in the OpenAPI document or generated source.

The `servers` section can describe a base URL, but deployment environments often have different addresses. Configure the generated client's base URL per environment rather than baking a production host into source code.

A reverse proxy may add a path prefix or terminate TLS. Check the published document and an actual request through that proxy. The paths used by a local development server are not always the public paths.

## Keep Generation Repeatable

Pin the generator and its plugins in the consumer's dependency configuration. Record the input path and output directory in the project. A clean generation should not depend on a developer's globally installed tool version.

Decide whether generated files belong in version control. Committing them makes diffs visible in review; generating them during builds avoids storing output. Either way, CI can regenerate and check the result against the expected contract.

If generation fails after a schema change, inspect the generator's supported OpenAPI version and error message first. A valid schema can still use a feature that a particular generator does not support. Test a compatible version or adjust the schema with care.

## Test Client Behavior

A useful integration test starts the service, calls it through the generated client, and checks both a successful response and an expected error. Use test credentials and isolated data. The test catches mismatches between the exported contract and the handler.

For changes to an existing operation, also test an older consumer when you support independent deployments. Compilation of a newly generated client cannot establish compatibility with code that has not yet been regenerated.
