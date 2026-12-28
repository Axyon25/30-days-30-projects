use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const DB_FILE: &str = "auth.db";
const ADDR: &str = "127.0.0.1:3000";
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL
);";

type Db = Arc<Mutex<Connection>>;
type ApiError = (StatusCode, String);

#[derive(Deserialize)]
struct Credentials {
    username: String,
    password: String,
}

#[derive(Serialize)]
struct UserOut {
    id: i64,
    username: String,
}

fn bad_request(message: &str) -> ApiError {
    (StatusCode::BAD_REQUEST, message.to_string())
}

fn db_error(e: rusqlite::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("database error: {e}"))
}

fn validate(input: &Credentials) -> Result<(), ApiError> {
    if input.username.trim().is_empty() {
        return Err(bad_request("username must not be empty"));
    }
    if input.password.len() < 8 {
        return Err(bad_request("password must be at least 8 characters"));
    }
    Ok(())
}

/// Hashes a password with argon2. A random salt is created automatically.
fn hash_password(password: &str) -> Result<String, ApiError> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("hashing failed: {e}")))
}

fn verify_password(password: &str, stored_hash: &str) -> bool {
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

async fn signup(
    State(db): State<Db>,
    Json(input): Json<Credentials>,
) -> Result<(StatusCode, Json<UserOut>), ApiError> {
    validate(&input)?;
    let password_hash = hash_password(&input.password)?;

    let conn = db.lock().unwrap();
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM users WHERE username = ?1",
            params![input.username],
            |row| row.get(0),
        )
        .optional()
        .map_err(db_error)?;

    if existing.is_some() {
        return Err((StatusCode::CONFLICT, "username already taken".to_string()));
    }

    conn.execute(
        "INSERT INTO users (username, password_hash) VALUES (?1, ?2)",
        params![input.username, password_hash],
    )
    .map_err(db_error)?;

    let id = conn.last_insert_rowid();
    Ok((
        StatusCode::CREATED,
        Json(UserOut {
            id,
            username: input.username,
        }),
    ))
}

async fn login(
    State(db): State<Db>,
    Json(input): Json<Credentials>,
) -> Result<Json<UserOut>, ApiError> {
    let conn = db.lock().unwrap();
    let row: Option<(i64, String)> = conn
        .query_row(
            "SELECT id, password_hash FROM users WHERE username = ?1",
            params![input.username],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(db_error)?;

    match row {
        Some((id, stored_hash)) if verify_password(&input.password, &stored_hash) => {
            Ok(Json(UserOut {
                id,
                username: input.username,
            }))
        }
        // Same message for "no such user" and "wrong password"
        _ => Err((
            StatusCode::UNAUTHORIZED,
            "invalid username or password".to_string(),
        )),
    }
}

#[tokio::main]
async fn main() {
    let conn = Connection::open(DB_FILE).expect("could not open database");
    conn.execute_batch(SCHEMA).expect("could not create table");
    let db: Db = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect("could not bind to port 3000");

    println!("Auth API running on http://{ADDR} (database: {DB_FILE})");
    axum::serve(listener, app).await.expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_hash_round_trip() {
        let hash = hash_password("correct horse").unwrap();
        assert!(hash.starts_with("$argon2"));
        assert_ne!(hash, "correct horse");
        assert!(verify_password("correct horse", &hash));
        assert!(!verify_password("wrong password", &hash));
    }

    #[test]
    fn short_password_is_rejected() {
        let input = Credentials {
            username: "abhi".to_string(),
            password: "short".to_string(),
        };
        assert!(validate(&input).is_err());
    }
}