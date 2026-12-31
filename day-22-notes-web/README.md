# Day 22: Notes Web App (Rust, axum, SQLite)

A notes app with a browser interface, built on the Day 18 notes API. Open http://127.0.0.1:3000 in your browser.

## Features (step 1)

- See all notes
- Add a note
- Delete a note

## Usage

```bash
cargo run
```

## Notes

- Note text is escaped before it is shown, so HTML in a note is displayed as plain text.
- The database file `notes.db` is git-ignored.
