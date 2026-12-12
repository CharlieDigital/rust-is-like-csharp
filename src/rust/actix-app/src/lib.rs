use actix_web::{HttpRequest, HttpResponse, Responder, get, post, web};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use validator::Validate;

#[derive(Default)]
pub struct AppService;
impl AppService {
    pub fn greeting(&self) -> &'static str {
        "Hello, World!"
    }
}
#[derive(Deserialize, Validate, ToSchema)]
pub struct Candidate {
    #[validate(email)]
    email: String,
    #[validate(range(min = 0, max = 50))]
    yoe: i32,
}
#[derive(Serialize, ToSchema)]
pub struct CandidateResponse {
    email: String,
    yoe: i32,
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
struct IncrementQuery {
    by: Option<i64>,
}
#[utoipa::path(get, path = "/app/", responses((status = 200, description = "Greeting")))]
#[get("/")]
async fn root(service: web::Data<AppService>) -> impl Responder {
    service.greeting()
}
#[utoipa::path(get, path = "/app/increment/{count}", params(("count" = i64, Path), ("by" = Option<i64>, Query)), responses((status = 200, body = Increment), (status = 400, description = "Invalid input")))]
#[get("/increment/{count}")]
async fn increment(count: web::Path<i64>, query: web::Query<IncrementQuery>) -> HttpResponse {
    match count.into_inner().checked_add(query.by.unwrap_or(1)) {
        Some(count) => HttpResponse::Ok().json(Increment { count }),
        None => HttpResponse::BadRequest().finish(),
    }
}
#[utoipa::path(post, path = "/app/candidates", request_body = Candidate, responses((status = 201, body = CandidateResponse), (status = 422, body = ErrorResponse)))]
#[post("/candidates")]
async fn create_candidate(candidate: web::Json<Candidate>) -> HttpResponse {
    if let Err(error) = candidate.validate() {
        return HttpResponse::UnprocessableEntity().json(ErrorResponse {
            error: error.to_string(),
        });
    }
    let candidate = candidate.into_inner();
    HttpResponse::Created().json(CandidateResponse {
        email: candidate.email,
        yoe: candidate.yoe,
    })
}
#[utoipa::path(get, path = "/app/admin", responses((status = 200, description = "Admin"), (status = 401, description = "Missing role"), (status = 403, description = "Wrong role")))]
#[get("/admin")]
async fn admin(request: HttpRequest) -> HttpResponse {
    match request.headers().get("x-role") {
        None => HttpResponse::Unauthorized().finish(),
        Some(value) if value == "admin" => HttpResponse::Ok().body("Admin"),
        Some(_) => HttpResponse::Forbidden().finish(),
    }
}
#[derive(OpenApi)]
#[openapi(
    paths(root, increment, create_candidate, admin),
    components(schemas(Candidate, CandidateResponse, ErrorResponse, Increment))
)]
pub struct ApiDoc;
async fn openapi() -> impl Responder {
    HttpResponse::Ok().json(ApiDoc::openapi())
}
pub fn configure(config: &mut web::ServiceConfig) {
    config
        .app_data(web::Data::new(AppService))
        .service(
            web::scope("/app")
                .service(root)
                .service(increment)
                .service(create_candidate)
                .service(admin),
        )
        .route("/openapi.json", web::get().to(openapi));
}
// Apply to the App so errors and the schema endpoint receive the header too.
pub fn server_header() -> actix_web::middleware::DefaultHeaders {
    actix_web::middleware::DefaultHeaders::new().add(("x-server", "actix"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{App, http::StatusCode, test};
    #[actix_web::test]
    async fn routes_validation_and_headers() {
        let app = test::init_service(App::new().wrap(server_header()).configure(configure)).await;
        let response =
            test::call_service(&app, test::TestRequest::get().uri("/app/").to_request()).await;
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response.headers().get("x-server").unwrap(), "actix");
        assert_eq!(test::read_body(response).await, "Hello, World!");
        let response = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/app/increment/41?by=1")
                .to_request(),
        )
        .await;
        let value: serde_json::Value = test::read_body_json(response).await;
        assert_eq!(value["count"], 42);
        let response = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/app/increment/no")
                .to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        for (body, expected) in [
            (
                serde_json::json!({"email":"ada@example.com","yoe":4}),
                StatusCode::CREATED,
            ),
            (
                serde_json::json!({"email":"invalid","yoe":51}),
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
        ] {
            let response = test::call_service(
                &app,
                test::TestRequest::post()
                    .uri("/app/candidates")
                    .set_json(body)
                    .to_request(),
            )
            .await;
            assert_eq!(response.status(), expected);
            assert_eq!(response.headers().get("x-server").unwrap(), "actix");
        }
        for (role, status) in [
            (None, StatusCode::UNAUTHORIZED),
            (Some("user"), StatusCode::FORBIDDEN),
            (Some("admin"), StatusCode::OK),
        ] {
            let mut request = test::TestRequest::get().uri("/app/admin");
            if let Some(role) = role {
                request = request.insert_header(("x-role", role));
            }
            let response = test::call_service(&app, request.to_request()).await;
            assert_eq!(response.status(), status);
            assert_eq!(response.headers().get("x-server").unwrap(), "actix");
        }
        let response = test::call_service(
            &app,
            test::TestRequest::get().uri("/openapi.json").to_request(),
        )
        .await;
        assert_eq!(response.status(), StatusCode::OK);
        let value: serde_json::Value = test::read_body_json(response).await;
        assert!(value["paths"]["/app/admin"]["get"].is_object());
    }
}
