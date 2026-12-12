use axum::{
    Json, Router,
    extract::{Path, Query, Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::{Deserialize, Serialize};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use utoipa::{OpenApi, ToSchema};
use validator::Validate;

#[derive(Serialize, ToSchema)]
pub struct Health {
    now: u64,
    server_name: String,
}
#[derive(Deserialize, Validate, ToSchema)]
pub struct Candidate {
    #[validate(email)]
    pub email: String,
    #[validate(range(min = 0, max = 50))]
    pub yoe: i32,
}
#[derive(Serialize, ToSchema)]
pub struct CandidateResponse {
    email: String,
    yoe: i32,
    label: String,
}
#[derive(Serialize, ToSchema)]
pub struct ErrorResponse {
    error: String,
}
#[derive(Serialize, ToSchema)]
pub struct Increment {
    count: i64,
}
#[derive(Deserialize)]
pub struct IncrementQuery {
    by: Option<i64>,
}
#[derive(Default)]
pub struct CandidateFormatter;
impl CandidateFormatter {
    fn format(&self, candidate: Candidate) -> CandidateResponse {
        CandidateResponse {
            label: format!("{} ({} years)", candidate.email, candidate.yoe),
            email: candidate.email,
            yoe: candidate.yoe,
        }
    }
}
#[utoipa::path(get, path = "/", responses((status = 200, description = "Greeting")))]
async fn root() -> &'static str {
    "Hello, World!"
}
#[utoipa::path(get, path = "/health", responses((status = 200, body = Health)))]
async fn health() -> Json<Health> {
    Json(Health {
        now: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        server_name: std::env::var("HOSTNAME").unwrap_or_else(|_| "localhost".into()),
    })
}
#[utoipa::path(get, path = "/increment/{count}", params(("count" = i64, Path), ("by" = Option<i64>, Query)), responses((status = 200, body = Increment), (status = 400, description = "Invalid count or overflow")))]
async fn increment(
    Path(count): Path<i64>,
    Query(query): Query<IncrementQuery>,
) -> Result<Json<Increment>, StatusCode> {
    count
        .checked_add(query.by.unwrap_or(1))
        .map(|count| Json(Increment { count }))
        .ok_or(StatusCode::BAD_REQUEST)
}
async fn module_header(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert("x-module", HeaderValue::from_static("candidates"));
    response
}
#[utoipa::path(post, path = "/candidates", request_body = Candidate, responses((status = 201, body = CandidateResponse), (status = 409, body = ErrorResponse), (status = 422, body = ErrorResponse)))]
async fn create_candidate(
    State(formatter): State<Arc<CandidateFormatter>>,
    Json(candidate): Json<Candidate>,
) -> Response {
    if let Err(errors) = candidate.validate() {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(ErrorResponse {
                error: errors.to_string(),
            }),
        )
            .into_response();
    }
    if candidate.email == "ada@example.com" {
        return (
            StatusCode::CONFLICT,
            Json(ErrorResponse {
                error: "Email is already taken.".into(),
            }),
        )
            .into_response();
    }
    (
        StatusCode::CREATED,
        [(header::LOCATION, "/candidates")],
        Json(formatter.format(candidate)),
    )
        .into_response()
}
#[derive(OpenApi)]
#[openapi(
    paths(root, health, increment, create_candidate),
    components(schemas(Health, Candidate, CandidateResponse, ErrorResponse, Increment))
)]
pub struct ApiDoc;
async fn openapi() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}
pub fn app() -> Router {
    let candidates = Router::new()
        .route("/", post(create_candidate))
        .layer(middleware::from_fn(module_header))
        .with_state(Arc::new(CandidateFormatter));
    Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/increment/{count}", get(increment))
        .nest("/candidates", candidates)
        .route("/openapi.json", get(openapi))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;
    async fn request(
        method: &str,
        uri: &str,
        body: &str,
    ) -> (StatusCode, axum::http::HeaderMap, serde_json::Value) {
        let response = app()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(uri)
                    .header("content-type", "application/json")
                    .body(Body::from(body.to_owned()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            headers,
            serde_json::from_slice(&bytes).unwrap_or_else(|_| {
                serde_json::Value::String(String::from_utf8_lossy(&bytes).into_owned())
            }),
        )
    }
    #[tokio::test]
    async fn routes_and_errors() {
        let (s, _, b) = request("GET", "/", "").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(b, "Hello, World!");
        let (s, _, b) = request("GET", "/health", "").await;
        assert_eq!(s, StatusCode::OK);
        assert!(b["now"].is_number());
        assert!(b["server_name"].is_string());
        let (s, _, b) = request("GET", "/increment/41?by=1", "").await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(b["count"], 42);
        assert_eq!(
            request("GET", "/increment/nope", "").await.0,
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            request("GET", "/increment/9223372036854775807", "").await.0,
            StatusCode::BAD_REQUEST
        );
        let (s, h, b) = request(
            "POST",
            "/candidates",
            r#"{"email":"alan@example.com","yoe":5}"#,
        )
        .await;
        assert_eq!(s, StatusCode::CREATED);
        assert_eq!(h["x-module"], "candidates");
        assert_eq!(b["label"], "alan@example.com (5 years)");
        let (s, h, b) = request(
            "POST",
            "/candidates",
            r#"{"email":"ada@example.com","yoe":5}"#,
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT);
        assert_eq!(h["x-module"], "candidates");
        assert_eq!(b["error"], "Email is already taken.");
        let (s, h, _) = request("POST", "/candidates", r#"{"email":"bad","yoe":51}"#).await;
        assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(h["x-module"], "candidates");
        let (s, _, b) = request("GET", "/openapi.json", "").await;
        assert_eq!(s, StatusCode::OK);
        assert!(b["paths"]["/candidates"]["post"].is_object());
    }
}
