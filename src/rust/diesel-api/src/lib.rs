pub mod schema;

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use diesel::{prelude::*, sql_types::Text, sqlite::SqliteConnection};
// This direct dependency enables bundled SQLite for the whole workspace.
use libsqlite3_sys as _;
use serde::Serialize;

use schema::{race_results, races, runners};

#[derive(Debug, Serialize, Queryable, Selectable, Identifiable, QueryableByName)]
#[diesel(table_name = runners)]
#[diesel(check_for_backend(diesel::sqlite::Sqlite))]
pub struct Runner {
    pub id: i32,
    pub name: String,
    pub email: String,
    pub country: String,
    pub years_of_experience: i32,
}

#[derive(Debug, Serialize, Queryable, Selectable, Identifiable)]
#[diesel(table_name = races)]
pub struct Race {
    pub id: i32,
    pub name: String,
    pub date: String,
    pub distance_km: f64,
}

#[derive(Debug, Serialize, Queryable, Selectable, Identifiable, Associations)]
#[diesel(belongs_to(Runner))]
#[diesel(belongs_to(Race))]
#[diesel(table_name = race_results)]
pub struct RaceResult {
    pub id: i32,
    pub runner_id: i32,
    pub race_id: i32,
    pub bib_number: i32,
    pub position: i32,
    pub time_seconds: i32,
}

#[derive(Debug, Serialize, Queryable)]
pub struct RunnerRaceResult {
    pub runner_name: String,
    pub race_name: String,
    pub position: i32,
    pub time_seconds: i32,
    pub race_date: String,
}

#[derive(Insertable)]
#[diesel(table_name = runners)]
pub struct NewRunner<'a> {
    pub name: &'a str,
    pub email: &'a str,
    pub country: &'a str,
    pub years_of_experience: i32,
}

#[derive(Insertable)]
#[diesel(table_name = races)]
pub struct NewRace<'a> {
    pub name: &'a str,
    pub date: &'a str,
    pub distance_km: f64,
}

#[derive(Insertable)]
#[diesel(table_name = race_results)]
pub struct NewRaceResult {
    pub runner_id: i32,
    pub race_id: i32,
    pub bib_number: i32,
    pub position: i32,
    pub time_seconds: i32,
}

#[derive(Serialize)]
pub struct RunnerResults {
    pub runner: Runner,
    pub results: Vec<RaceResult>,
    pub races: Vec<Race>,
}

pub fn migrate(conn: &mut SqliteConnection) -> QueryResult<()> {
    for ddl in [
        "CREATE TABLE IF NOT EXISTS runners (id INTEGER PRIMARY KEY, name TEXT NOT NULL, email TEXT NOT NULL UNIQUE, country TEXT NOT NULL, years_of_experience INTEGER NOT NULL)",
        "CREATE TABLE IF NOT EXISTS races (id INTEGER PRIMARY KEY, name TEXT NOT NULL, date TEXT NOT NULL, distance_km DOUBLE NOT NULL)",
        "CREATE TABLE IF NOT EXISTS race_results (id INTEGER PRIMARY KEY, runner_id INTEGER NOT NULL REFERENCES runners(id), race_id INTEGER NOT NULL REFERENCES races(id), bib_number INTEGER NOT NULL, position INTEGER NOT NULL, time_seconds INTEGER NOT NULL, UNIQUE(runner_id, race_id))",
    ] {
        diesel::sql_query(ddl).execute(conn)?;
    }
    Ok(())
}

pub fn seed(conn: &mut SqliteConnection) -> QueryResult<()> {
    conn.transaction(|conn| {
        diesel::insert_or_ignore_into(runners::table).values(&[
            NewRunner { name: "Ada Lovelace", email: "ada@example.com", country: "GB", years_of_experience: 8 },
            NewRunner { name: "Alan Turing", email: "alan@example.com", country: "GB", years_of_experience: 4 },
            NewRunner { name: "Didi Cheng", email: "didi@example.com", country: "US", years_of_experience: 2 },
        ]).execute(conn)?;
        // Stable IDs make this small demo's seed data repeatable.
        for sql in [
            "INSERT OR IGNORE INTO races (id, name, date, distance_km) VALUES (1, 'London 10K', '2026-05-01', 10.0), (2, 'City Marathon', '2026-06-01', 42.195)",
            "INSERT OR IGNORE INTO race_results (runner_id, race_id, bib_number, position, time_seconds) SELECT runners.id, 1, 101, 2, 2400 FROM runners WHERE email = 'ada@example.com'",
            "INSERT OR IGNORE INTO race_results (runner_id, race_id, bib_number, position, time_seconds) SELECT runners.id, 2, 102, 12, 12000 FROM runners WHERE email = 'ada@example.com'",
            "INSERT OR IGNORE INTO race_results (runner_id, race_id, bib_number, position, time_seconds) SELECT runners.id, 1, 103, 1, 2300 FROM runners WHERE email = 'alan@example.com'",
        ] { diesel::sql_query(sql).execute(conn)?; }
        Ok(())
    })
}

pub fn top10(conn: &mut SqliteConnection, email: &str) -> QueryResult<Vec<RunnerRaceResult>> {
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
        .load(conn)
}

pub fn search_runners(
    conn: &mut SqliteConnection,
    country: Option<&str>,
    min_yoe: Option<i32>,
    offset: i64,
    limit: i64,
) -> QueryResult<Vec<Runner>> {
    let mut q = runners::table.into_boxed();
    if let Some(country) = country {
        q = q.filter(runners::country.eq(country));
    }
    if let Some(min_yoe) = min_yoe {
        q = q.filter(runners::years_of_experience.ge(min_yoe));
    }
    q.order(runners::id.asc())
        .offset(offset)
        .limit(limit)
        .select(Runner::as_select())
        .load(conn)
}

pub fn runner_with_results(conn: &mut SqliteConnection, email: &str) -> QueryResult<RunnerResults> {
    let runner = runners::table
        .filter(runners::email.eq(email))
        .select(Runner::as_select())
        .first(conn)?;
    let results: Vec<RaceResult> = RaceResult::belonging_to(&runner)
        .order(race_results::id.asc())
        .select(RaceResult::as_select())
        .load(conn)?;
    let race_ids: Vec<i32> = results.iter().map(|result| result.race_id).collect();
    let races = races::table
        .filter(races::id.eq_any(race_ids))
        .order(races::id.asc())
        .select(Race::as_select())
        .load(conn)?;
    Ok(RunnerResults {
        runner,
        results,
        races,
    })
}

pub fn update_runner_name(
    conn: &mut SqliteConnection,
    runner_id: i32,
    new_name: &str,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        diesel::update(runners::table.find(runner_id))
            .set(runners::name.eq(new_name))
            .execute(conn)
    })
}

pub fn raw_runners_by_country(
    conn: &mut SqliteConnection,
    country: &str,
) -> QueryResult<Vec<Runner>> {
    diesel::sql_query("SELECT id, name, email, country, years_of_experience FROM runners WHERE country = ? ORDER BY id")
        .bind::<Text, _>(country).load(conn)
}

type Db = Arc<Mutex<SqliteConnection>>;

async fn get_top10(
    State(db): State<Db>,
    Path(email): Path<String>,
) -> Result<Json<Vec<RunnerRaceResult>>, StatusCode> {
    let mut conn = db.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    top10(&mut conn, &email)
        .map(Json)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
}
async fn get_results(
    State(db): State<Db>,
    Path(email): Path<String>,
) -> Result<Json<RunnerResults>, StatusCode> {
    let mut conn = db.lock().map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    runner_with_results(&mut conn, &email)
        .map(Json)
        .map_err(|error| match error {
            diesel::result::Error::NotFound => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        })
}

// This single synchronous connection is for the demo. Production async services
// can use diesel-async with a pool, or run synchronous Diesel on blocking workers.
pub fn app(conn: Db) -> Router {
    Router::new()
        .route("/", get(|| async { "Hello, World!" }))
        .route("/top10/{email}", get(get_top10))
        .route("/results/{email}", get(get_results))
        .with_state(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    fn setup() -> SqliteConnection {
        let mut conn = SqliteConnection::establish(":memory:").unwrap();
        migrate(&mut conn).unwrap();
        seed(&mut conn).unwrap();
        seed(&mut conn).unwrap();
        conn
    }
    #[test]
    fn joins_and_relationships() {
        let mut conn = setup();
        let rows = top10(&mut conn, "ada@example.com").unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].race_name, "London 10K");
        assert!(top10(&mut conn, "missing@example.com").unwrap().is_empty());
        let graph = runner_with_results(&mut conn, "ada@example.com").unwrap();
        assert_eq!(graph.results.len(), 2);
        assert_eq!(graph.races.len(), 2);
        assert!(matches!(
            runner_with_results(&mut conn, "missing@example.com"),
            Err(diesel::result::Error::NotFound)
        ));
    }
    #[test]
    fn filters_pagination_updates_and_raw_sql() {
        let mut conn = setup();
        assert_eq!(
            search_runners(&mut conn, None, None, 0, 10).unwrap().len(),
            3
        );
        assert_eq!(
            search_runners(&mut conn, Some("GB"), None, 0, 10)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            search_runners(&mut conn, None, Some(4), 0, 10)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            search_runners(&mut conn, Some("GB"), Some(4), 1, 1).unwrap()[0].name,
            "Alan Turing"
        );
        assert!(
            search_runners(&mut conn, Some("US"), Some(4), 0, 10)
                .unwrap()
                .is_empty()
        );
        assert_eq!(update_runner_name(&mut conn, 1, "Ada").unwrap(), 1);
        assert_eq!(update_runner_name(&mut conn, 999, "Nobody").unwrap(), 0);
        assert_eq!(
            raw_runners_by_country(&mut conn, "GB").unwrap()[0].name,
            "Ada"
        );
        assert!(
            raw_runners_by_country(&mut conn, "GB' OR 1=1 --")
                .unwrap()
                .is_empty()
        );
    }
    #[tokio::test]
    async fn routes() {
        let router = app(Arc::new(Mutex::new(setup())));
        for (uri, expected) in [
            ("/", StatusCode::OK),
            ("/top10/ada@example.com", StatusCode::OK),
            ("/results/ada@example.com", StatusCode::OK),
            ("/results/missing@example.com", StatusCode::NOT_FOUND),
        ] {
            let response = router
                .clone()
                .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
            let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
            if uri.starts_with("/top10/") {
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&body)
                        .unwrap()
                        .as_array()
                        .unwrap()
                        .len(),
                    1
                );
            }
            if uri == "/results/ada@example.com" {
                assert_eq!(
                    serde_json::from_slice::<serde_json::Value>(&body).unwrap()["results"]
                        .as_array()
                        .unwrap()
                        .len(),
                    2
                );
            }
        }
    }
}
