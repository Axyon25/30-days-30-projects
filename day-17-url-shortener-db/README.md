# Day 17: URL Shortener with SQLite (Rust, axum)

The URL shortener from Day 16, but links are stored in a SQLite database file, so they survive server restarts.

## Usage

Start the server:

```bash
cargo run
```

Create a short URL:

```bash
curl -s -X POST http://127.0.0.1:3000/shorten \
  -H "Content-Type: application/json" \
  -d '{"url":"https://example.com"}'
```

Open a short URL:

```bash
curl -i http://127.0.0.1:3000/1
```

## Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/shorten` | Takes `{"url": "..."}` and returns a short code |
| GET | `/{code}` | Redirects to the original URL, or returns 404 |

## Notes

- Links are stored in `links.db` in the current folder. This file is git-ignored.
- The server listens on `127.0.0.1` only.
