use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

const BASE_URL: &str = "http://127.0.0.1:3000";
const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

#[derive(Default)]
struct Store {
    next_id: u64,
    urls: HashMap<String, String>,
}

type AppState = Arc<Mutex<Store>>;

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

async fn shorten(
    State(state): State<AppState>,
    Json(body): Json<ShortenRequest>,
) -> Result<Json<ShortenResponse>, (StatusCode, String)> {
    if !(body.url.starts_with("http://") || body.url.starts_with("https://")) {
        return Err((
            StatusCode::BAD_REQUEST,
            "url must start with http:// or https://".to_string(),
        ));
    }

    let mut store = state.lock().unwrap();
    store.next_id += 1;
    let code = encode_base62(store.next_id);
    store.urls.insert(code.clone(), body.url);

    Ok(Json(ShortenResponse {
        short_url: format!("{BASE_URL}/{code}"),
        code,
    }))
}

async fn redirect(State(state): State<AppState>, Path(code): Path<String>) -> Response {
    let store = state.lock().unwrap();
    match store.urls.get(&code) {
        Some(url) => Redirect::temporary(url).into_response(),
        None => (StatusCode::NOT_FOUND, "short code not found").into_response(),
    }
}

#[tokio::main]
async fn main() {
    let state: AppState = Arc::new(Mutex::new(Store::default()));

    let app = Router::new()
        .route("/shorten", post(shorten))
        .route("/{code}", get(redirect))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("could not bind to port 3000");

    println!("URL shortener running on {BASE_URL}");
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