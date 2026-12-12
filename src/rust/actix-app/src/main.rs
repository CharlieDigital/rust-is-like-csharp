use actix_web::{App, HttpServer};
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .wrap(actix_app::server_header())
            .configure(actix_app::configure)
    })
    .bind(("0.0.0.0", 3000))?
    .run()
    .await
}
