use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::get,
    Json, Router,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const DB_FILE: &str = "notes.db";
const ADDR: &str = "127.0.0.1:3000";
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS notes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    title TEXT NOT NULL,
    body TEXT NOT NULL
);";

type Db = Arc<Mutex<Connection>>;
type ApiError = (StatusCode, String);

#[derive(Serialize, Debug, PartialEq)]
struct Note {
    id: i64,
    title: String,
    body: String,
}

#[derive(Deserialize)]
struct NoteInput {
    title: String,
    body: String,
}

fn db_error(e: rusqlite::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("database error: {e}"))
}

fn not_found() -> ApiError {
    (StatusCode::NOT_FOUND, "note not found".to_string())
}

fn validate(input: &NoteInput) -> Result<(), ApiError> {
    if input.title.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "title must not be empty".to_string()));
    }
    Ok(())
}

fn find_note(conn: &Connection, id: i64) -> rusqlite::Result<Option<Note>> {
    conn.query_row(
        "SELECT id, title, body FROM notes WHERE id = ?1",
        params![id],
        |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
            })
        },
    )
    .optional()
}

/// Serves the web page
async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn create_note(
    State(db): State<Db>,
    Json(input): Json<NoteInput>,
) -> Result<(StatusCode, Json<Note>), ApiError> {
    validate(&input)?;

    let conn = db.lock().unwrap();
    conn.execute(
        "INSERT INTO notes (title, body) VALUES (?1, ?2)",
        params![input.title, input.body],
    )
    .map_err(db_error)?;

    let id = conn.last_insert_rowid();
    Ok((
        StatusCode::CREATED,
        Json(Note {
            id,
            title: input.title,
            body: input.body,
        }),
    ))
}

async fn list_notes(State(db): State<Db>) -> Result<Json<Vec<Note>>, ApiError> {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, title, body FROM notes ORDER BY id")
        .map_err(db_error)?;

    let notes = stmt
        .query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                body: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<Note>, _>>()
        .map_err(db_error)?;

    Ok(Json(notes))
}

async fn get_note(State(db): State<Db>, Path(id): Path<i64>) -> Result<Json<Note>, ApiError> {
    let conn = db.lock().unwrap();
    let note = find_note(&conn, id).map_err(db_error)?;
    note.map(Json).ok_or_else(not_found)
}

async fn update_note(
    State(db): State<Db>,
    Path(id): Path<i64>,
    Json(input): Json<NoteInput>,
) -> Result<Json<Note>, ApiError> {
    validate(&input)?;

    let conn = db.lock().unwrap();
    let changed = conn
        .execute(
            "UPDATE notes SET title = ?1, body = ?2 WHERE id = ?3",
            params![input.title, input.body, id],
        )
        .map_err(db_error)?;

    if changed == 0 {
        return Err(not_found());
    }
    Ok(Json(Note {
        id,
        title: input.title,
        body: input.body,
    }))
}

async fn delete_note(State(db): State<Db>, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    let conn = db.lock().unwrap();
    let changed = conn
        .execute("DELETE FROM notes WHERE id = ?1", params![id])
        .map_err(db_error)?;

    if changed == 0 {
        return Err(not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

#[tokio::main]
async fn main() {
    let conn = Connection::open(DB_FILE).expect("could not open database");
    conn.execute_batch(SCHEMA).expect("could not create table");
    let db: Db = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/", get(index))
        .route("/notes", get(list_notes).post(create_note))
        .route(
            "/notes/{id}",
            get(get_note).put(update_note).delete(delete_note),
        )
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect("could not bind to port 3000");

    println!("Notes web app running on http://{ADDR} (database: {DB_FILE})");
    axum::serve(listener, app).await.expect("server error");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(SCHEMA).unwrap();
        conn
    }

    #[test]
    fn insert_and_find_note() {
        let conn = test_db();
        conn.execute(
            "INSERT INTO notes (title, body) VALUES (?1, ?2)",
            params!["Hello", "World"],
        )
        .unwrap();
        let id = conn.last_insert_rowid();

        let note = find_note(&conn, id).unwrap().unwrap();
        assert_eq!(
            note,
            Note {
                id,
                title: "Hello".to_string(),
                body: "World".to_string()
            }
        );
    }

    #[test]
    fn missing_note_returns_none() {
        let conn = test_db();
        assert_eq!(find_note(&conn, 99).unwrap(), None);
    }

    #[test]
    fn empty_title_is_rejected() {
        let input = NoteInput {
            title: "   ".to_string(),
            body: "text".to_string(),
        };
        assert!(validate(&input).is_err());
    }
}