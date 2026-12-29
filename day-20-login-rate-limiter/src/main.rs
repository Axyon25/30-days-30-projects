use argon2::{
    password_hash::{phc::PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2,
};
use axum::{extract::State, http::StatusCode, routing::post, Json, Router};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DB_FILE: &str = "auth.db";
const ADDR: &str = "127.0.0.1:3000";
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS users (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL
);";

/// Failed logins allowed before a username gets locked
const MAX_FAILURES: u32 = 5;
/// How long a locked username has to wait
const LOCKOUT: Duration = Duration::from_secs(60);

type ApiError = (StatusCode, String);

struct AppState {
    db: Mutex<Connection>,
    attempts: Mutex<HashMap<String, Attempts>>,
}

type Shared = Arc<AppState>;

#[derive(Default)]
struct Attempts {
    failures: u32,
    locked_until: Option<Instant>,
}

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

/// Returns an error if this username is currently locked
fn check_lock(state: &AppState, username: &str) -> Result<(), ApiError> {
    let attempts = state.attempts.lock().unwrap();
    if let Some(entry) = attempts.get(username) {
        if let Some(until) = entry.locked_until {
            let now = Instant::now();
            if now < until {
                let seconds = (until - now).as_secs() + 1;
                return Err((
                    StatusCode::TOO_MANY_REQUESTS,
                    format!("too many failed attempts, try again in {seconds} seconds"),
                ));
            }
        }
    }
    Ok(())
}

fn record_failure(state: &AppState, username: &str) {
    let mut attempts = state.attempts.lock().unwrap();
    let entry = attempts.entry(username.to_string()).or_default();

    // A lockout that has already expired starts a fresh count
    if let Some(until) = entry.locked_until {
        if Instant::now() >= until {
            entry.locked_until = None;
            entry.failures = 0;
        }
    }

    entry.failures += 1;
    if entry.failures >= MAX_FAILURES {
        entry.locked_until = Some(Instant::now() + LOCKOUT);
    }
}

fn clear_failures(state: &AppState, username: &str) {
    state.attempts.lock().unwrap().remove(username);
}

async fn signup(
    State(state): State<Shared>,
    Json(input): Json<Credentials>,
) -> Result<(StatusCode, Json<UserOut>), ApiError> {
    validate(&input)?;
    let password_hash = hash_password(&input.password)?;

    let conn = state.db.lock().unwrap();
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
    State(state): State<Shared>,
    Json(input): Json<Credentials>,
) -> Result<Json<UserOut>, ApiError> {
    check_lock(&state, &input.username)?;

    // Read the stored hash, then release the DB lock before the slow argon2 check
    let row: Option<(i64, String)> = {
        let conn = state.db.lock().unwrap();
        let found = conn
            .query_row(
                "SELECT id, password_hash FROM users WHERE username = ?1",
                params![input.username],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(db_error)?;
        found
    };

    match row {
        Some((id, stored_hash)) if verify_password(&input.password, &stored_hash) => {
            clear_failures(&state, &input.username);
            Ok(Json(UserOut {
                id,
                username: input.username,
            }))
        }
        _ => {
            record_failure(&state, &input.username);
            Err((
                StatusCode::UNAUTHORIZED,
                "invalid username or password".to_string(),
            ))
        }
    }
}

#[tokio::main]
async fn main() {
    let conn = Connection::open(DB_FILE).expect("could not open database");
    conn.execute_batch(SCHEMA).expect("could not create table");

    let state: Shared = Arc::new(AppState {
        db: Mutex::new(conn),
        attempts: Mutex::new(HashMap::new()),
    });

    let app = Router::new()
        .route("/signup", post(signup))
        .route("/login", post(login))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect("could not bind to port 3000");

    println!("Login API with rate limiting on http://{ADDR} (database: {DB_FILE})");
    axum::serve(listener, app).await.expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_state() -> AppState {
        AppState {
            db: Mutex::new(Connection::open_in_memory().unwrap()),
            attempts: Mutex::new(HashMap::new()),
        }
    }

    #[test]
    fn password_hash_round_trip() {
        let hash = hash_password("correct horse").unwrap();
        assert!(hash.starts_with("$argon2"));
        assert!(verify_password("correct horse", &hash));
        assert!(!verify_password("wrong password", &hash));
    }

    #[test]
    fn locks_after_max_failures() {
        let state = test_state();
        for _ in 0..MAX_FAILURES {
            record_failure(&state, "abhi");
        }
        assert!(check_lock(&state, "abhi").is_err());
        assert!(check_lock(&state, "someone-else").is_ok());
    }

    #[test]
    fn success_clears_failures() {
        let state = test_state();
        for _ in 0..MAX_FAILURES - 1 {
            record_failure(&state, "abhi");
        }
        clear_failures(&state, "abhi");
        record_failure(&state, "abhi");
        assert!(check_lock(&state, "abhi").is_ok());
    }
}