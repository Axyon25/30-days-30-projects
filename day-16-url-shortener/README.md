# Day 16: URL Shortener (Rust, axum)

A small web server that turns long URLs into short codes and redirects visitors to the original URL.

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

Open the short URL in a browser or with curl:

```bash
curl -i http://127.0.0.1:3000/1
```

## Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/shorten` | Takes `{"url": "..."}` and returns a short code |
| GET | `/{code}` | Redirects to the original URL, or returns 404 |

## Notes

- Links are stored in memory only, so they are lost when the server stops.
- The server listens on `127.0.0.1` only, so it is not reachable from other machines.
