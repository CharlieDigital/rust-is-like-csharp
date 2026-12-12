use std::sync::{Arc, Mutex};

use diesel::{Connection, sqlite::SqliteConnection};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let url = std::env::var("DATABASE_URL").unwrap_or_else(|_| ":memory:".to_owned());
    let mut conn = SqliteConnection::establish(&url)?;
    diesel_api::migrate(&mut conn)?;
    diesel_api::seed(&mut conn)?;
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    axum::serve(listener, diesel_api::app(Arc::new(Mutex::new(conn)))).await?;
    Ok(())
}
