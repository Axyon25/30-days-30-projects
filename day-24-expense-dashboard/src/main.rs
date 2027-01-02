use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Html,
    routing::{delete, get},
    Json, Router,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

const DB_FILE: &str = "expenses.db";
const ADDR: &str = "127.0.0.1:3000";
const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS expenses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    description TEXT NOT NULL,
    amount INTEGER NOT NULL CHECK (amount > 0)
);";

type Db = Arc<Mutex<Connection>>;
type ApiError = (StatusCode, String);

#[derive(Serialize, Debug, PartialEq)]
struct Expense {
    id: i64,
    description: String,
    amount: i64,
}

#[derive(Deserialize)]
struct ExpenseInput {
    description: String,
    amount: i64,
}

#[derive(Serialize)]
struct Summary {
    count: i64,
    total: i64,
}

fn db_error(e: rusqlite::Error) -> ApiError {
    (StatusCode::INTERNAL_SERVER_ERROR, format!("database error: {e}"))
}

fn validate(input: &ExpenseInput) -> Result<(), ApiError> {
    if input.description.trim().is_empty() {
        return Err((StatusCode::BAD_REQUEST, "description must not be empty".to_string()));
    }
    if input.amount <= 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "amount must be a positive whole number".to_string(),
        ));
    }
    Ok(())
}

async fn index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn list_expenses(State(db): State<Db>) -> Result<Json<Vec<Expense>>, ApiError> {
    let conn = db.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, description, amount FROM expenses ORDER BY id")
        .map_err(db_error)?;

    let expenses = stmt
        .query_map([], |row| {
            Ok(Expense {
                id: row.get(0)?,
                description: row.get(1)?,
                amount: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<Vec<Expense>, _>>()
        .map_err(db_error)?;

    Ok(Json(expenses))
}

async fn create_expense(
    State(db): State<Db>,
    Json(input): Json<ExpenseInput>,
) -> Result<(StatusCode, Json<Expense>), ApiError> {
    validate(&input)?;

    let conn = db.lock().unwrap();
    conn.execute(
        "INSERT INTO expenses (description, amount) VALUES (?1, ?2)",
        params![input.description, input.amount],
    )
    .map_err(db_error)?;

    let id = conn.last_insert_rowid();
    Ok((
        StatusCode::CREATED,
        Json(Expense {
            id,
            description: input.description,
            amount: input.amount,
        }),
    ))
}

async fn delete_expense(
    State(db): State<Db>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let conn = db.lock().unwrap();
    let changed = conn
        .execute("DELETE FROM expenses WHERE id = ?1", params![id])
        .map_err(db_error)?;

    if changed == 0 {
        return Err((StatusCode::NOT_FOUND, "expense not found".to_string()));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn summary(State(db): State<Db>) -> Result<Json<Summary>, ApiError> {
    let conn = db.lock().unwrap();
    let summary = conn
        .query_row(
            "SELECT COUNT(*), COALESCE(SUM(amount), 0) FROM expenses",
            [],
            |row| {
                Ok(Summary {
                    count: row.get(0)?,
                    total: row.get(1)?,
                })
            },
        )
        .map_err(db_error)?;

    Ok(Json(summary))
}

#[tokio::main]
async fn main() {
    let conn = Connection::open(DB_FILE).expect("could not open database");
    conn.execute_batch(SCHEMA).expect("could not create table");
    let db: Db = Arc::new(Mutex::new(conn));

    let app = Router::new()
        .route("/", get(index))
        .route("/expenses", get(list_expenses).post(create_expense))
        .route("/expenses/{id}", delete(delete_expense))
        .route("/summary", get(summary))
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(ADDR)
        .await
        .expect("could not bind to port 3000");

    println!("Expense dashboard running on http://{ADDR} (database: {DB_FILE})");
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
    fn total_adds_up() {
        let conn = test_db();
        conn.execute(
            "INSERT INTO expenses (description, amount) VALUES (?1, ?2)",
            params!["Lunch", 150],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO expenses (description, amount) VALUES (?1, ?2)",
            params!["Tea", 20],
        )
        .unwrap();

        let total: i64 = conn
            .query_row("SELECT COALESCE(SUM(amount), 0) FROM expenses", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(total, 170);
    }

    #[test]
    fn zero_amount_is_rejected() {
        let input = ExpenseInput {
            description: "Tea".to_string(),
            amount: 0,
        };
        assert!(validate(&input).is_err());
    }

    #[test]
    fn empty_description_is_rejected() {
        let input = ExpenseInput {
            description: "   ".to_string(),
            amount: 50,
        };
        assert!(validate(&input).is_err());
    }
}
