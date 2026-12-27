# Day 18: Notes API (Rust, axum, SQLite)

A small REST API to create, read, update, and delete notes. Notes are stored in `notes.db`.

## Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/notes` | Create a note. Body: `{"title": "...", "body": "..."}` |
| GET | `/notes` | List all notes |
| GET | `/notes/{id}` | Get one note |
| PUT | `/notes/{id}` | Update a note. Body: `{"title": "...", "body": "..."}` |
| DELETE | `/notes/{id}` | Delete a note |

## Usage

```bash
cargo run
```

## Notes

- Titles cannot be empty.
- The server listens on `127.0.0.1:3000` only.
- The database file `notes.db` is git-ignored.
