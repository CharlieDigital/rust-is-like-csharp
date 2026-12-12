use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde::Serialize;
use sqlx::{FromRow, SqlitePool};

#[derive(Debug, Serialize, FromRow)]
pub struct Runner {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub country: String,
}
#[derive(Debug, Serialize, FromRow)]
pub struct Race {
    pub id: i64,
    pub name: String,
    pub date: String,
    pub distance_km: f64,
}
#[derive(Debug, Serialize, FromRow)]
pub struct RaceResult {
    pub runner_id: i64,
    pub race_id: i64,
    pub bib_number: i64,
    pub position: i64,
    pub time_seconds: i64,
}
#[derive(Debug, Serialize, FromRow)]
pub struct RunnerRaceResult {
    pub runner_name: String,
    pub race_name: String,
    pub position: i64,
    pub time_seconds: i64,
    pub race_date: String,
}
#[derive(Serialize)]
pub struct RunnerResults {
    runner: Runner,
    results: Vec<RaceResult>,
    races: Vec<Race>,
}

pub async fn migrate(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    for ddl in [
        "CREATE TABLE IF NOT EXISTS runners (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE, country TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS races (id INTEGER PRIMARY KEY, name TEXT NOT NULL, date TEXT NOT NULL, distance_km REAL NOT NULL)",
        "CREATE TABLE IF NOT EXISTS race_results (runner_id INTEGER NOT NULL REFERENCES runners(id), race_id INTEGER NOT NULL REFERENCES races(id), bib_number INTEGER NOT NULL, position INTEGER NOT NULL, time_seconds INTEGER NOT NULL, PRIMARY KEY (runner_id, race_id))",
    ] {
        sqlx::query(ddl).execute(pool).await?;
    }
    Ok(())
}
pub async fn seed(pool: &SqlitePool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT OR IGNORE INTO runners VALUES (1, 'Ada Lovelace', 'ada@example.com', 'GB'), (2, 'Alan Turing', 'alan@example.com', 'GB')").execute(&mut *tx).await?;
    sqlx::query("INSERT OR IGNORE INTO races VALUES (1, 'London 10K', '2026-05-01', 10.0), (2, 'City Marathon', '2026-06-01', 42.195)").execute(&mut *tx).await?;
    sqlx::query("INSERT OR IGNORE INTO race_results VALUES (1, 1, 101, 2, 2400), (1, 2, 102, 12, 12000), (2, 1, 103, 1, 2300)").execute(&mut *tx).await?;
    tx.commit().await
}
pub async fn top10(pool: &SqlitePool, email: &str) -> Result<Vec<RunnerRaceResult>, sqlx::Error> {
    sqlx::query_as::<_, RunnerRaceResult>("SELECT runners.name AS runner_name, races.name AS race_name, race_results.position, race_results.time_seconds, races.date AS race_date FROM race_results JOIN runners ON runners.id = race_results.runner_id JOIN races ON races.id = race_results.race_id WHERE runners.email = ? AND race_results.position <= 10 ORDER BY race_results.position, races.id").bind(email).fetch_all(pool).await
}
async fn get_top10(
    State(pool): State<SqlitePool>,
    Path(email): Path<String>,
) -> Result<Json<Vec<RunnerRaceResult>>, StatusCode> {
    top10(&pool, &email)
        .await
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
async fn get_results(
    State(pool): State<SqlitePool>,
    Path(email): Path<String>,
) -> Result<Json<RunnerResults>, StatusCode> {
    let runner =
        sqlx::query_as::<_, Runner>("SELECT id, name, email, country FROM runners WHERE email = ?")
            .bind(email)
            .fetch_optional(&pool)
            .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
            .ok_or(StatusCode::NOT_FOUND)?;
    let results = sqlx::query_as::<_, RaceResult>("SELECT runner_id, race_id, bib_number, position, time_seconds FROM race_results WHERE runner_id = ? ORDER BY race_id").bind(runner.id).fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let races = sqlx::query_as::<_, Race>("SELECT races.id, races.name, races.date, races.distance_km FROM races JOIN race_results ON races.id = race_results.race_id WHERE race_results.runner_id = ? ORDER BY races.id").bind(runner.id).fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(RunnerResults {
        runner,
        results,
        races,
    }))
}
pub fn app(pool: SqlitePool) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/top10/{email}", get(get_top10))
        .route("/results/{email}", get(get_results))
        .with_state(pool)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use sqlx::sqlite::SqlitePoolOptions;
    use tower::ServiceExt;
    async fn setup() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        migrate(&pool).await.unwrap();
        seed(&pool).await.unwrap();
        seed(&pool).await.unwrap();
        pool
    }
    async fn get(app: Router, uri: &str) -> (StatusCode, Vec<u8>) {
        let response = app
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        (
            response.status(),
            to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap()
                .to_vec(),
        )
    }
    #[tokio::test]
    async fn top_ten_filters_and_joins() {
        let pool = setup().await;
        let results = top10(&pool, "ada@example.com").await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].runner_name, "Ada Lovelace");
        assert_eq!(results[0].race_name, "London 10K");
        assert_eq!(results[0].position, 2);
        assert!(
            top10(&pool, "missing@example.com")
                .await
                .unwrap()
                .is_empty()
        );
    }
    #[tokio::test]
    async fn read_routes() {
        let app = app(setup().await);
        let (status, body) = get(app.clone(), "/").await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, b"Hello, World!");
        let (status, body) = get(app.clone(), "/top10/ada@example.com").await;
        assert_eq!(status, StatusCode::OK);
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value.as_array().unwrap().len(), 1);
        let (status, body) = get(app.clone(), "/results/ada@example.com").await;
        assert_eq!(status, StatusCode::OK);
        let value: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["runner"]["name"], "Ada Lovelace");
        assert_eq!(value["results"].as_array().unwrap().len(), 2);
        assert_eq!(value["races"].as_array().unwrap().len(), 2);
        assert_eq!(
            get(app, "/results/missing@example.com").await.0,
            StatusCode::NOT_FOUND
        );
    }
}
