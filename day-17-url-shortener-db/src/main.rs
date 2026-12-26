use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const BASE_URL: &str = "http://127.0.0.1:3000";
const DB_FILE: &str = "links.db";
const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

type Db = Arc<Mutex<Connection>>;

#[derive(Deserialize)]
struct ShortenRequest {
    url: String,
}

#[derive(Serialize)]
struct ShortenResponse {
    code: String,
    short_url: String,
}

/// Converts a number to a short code using letters and digits (base 62).
fn encode_base62(mut n: u64) -> String {
    if n == 0 {
        return "0".to_string();
    }
    let mut bytes = Vec::new();
    while n > 0 {
        bytes.push(ALPHABET[(n % 62) as usize]);
        n /= 62;
    }
    bytes.reverse();
    String::from_utf8(bytes).expect("alphabet is ASCII")
}

fn db_error(e: rusqlite::Error) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("database error: {e}"))
}

async fn shorten(
    State(db): State<Db>,
    Json(body): Json<ShortenRequest>,
) -> Result<Json<ShortenResponse>, (StatusCode, String)> {
    if !(body.url.starts_with("http://") || body.url.starts_with("https://")) {
        return Err((
            StatusCode::BAD_REQUEST,
            "url must start with http:// or https://".to_string(),
        ));
    }

    let conn = db.lock().unwrap();
    conn.execute("INSERT INTO links (url) VALUES (?1)", params![body.url])
        .map_err(db_error)?;

    // The database gives each row an id. We turn that id into the short code.
    let id = conn.last_insert_rowid();
    let code = encode_base62(id as u64);
    conn.execute(
        "UPDATE links SET code = ?1 WHERE id = ?2",
        params![code, id],
    )
    .map_err(db_error)?;

    Ok(Json(ShortenResponse {
        short_url: format!("{BASE_URL}/{code}"),
        code,
    }))
}

async fn redirect(State(db): State<Db>, Path(code): Path<String>) -> Response {
    let conn = db.lock().unwrap();
    let found: rusqlite::Result<Option<String>> = conn
        .query_row(
            "SELECT url FROM links WHERE code = ?1",
            params![code],
            |row| row.get(0),
        )
        .optional();

    match found {
        Ok(Some(url)) => Redirect::temporary(&url).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "short code not found").into_response(),
        Err(e) => db_error(e).into_response(),
    }
}

#[tokio::main]
async fn main() {
    let conn = Connection::open(DB_FILE).expect("could not open database");
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS links (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            code TEXT UNIQUE,
            url TEXT NOT NULL
        );",
    )
    .expect("could not create table");

    let db: Db = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/shorten", post(shorten))
        .route("/{code}", get(redirect))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("could not bind to port 3000");

    println!("URL shortener running on {BASE_URL} (database: {DB_FILE})");
    axum::serve(listener, app).await.expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base62_encoding() {
        assert_eq!(encode_base62(1), "1");
        assert_eq!(encode_base62(61), "Z");
        assert_eq!(encode_base62(62), "10");
    }
}