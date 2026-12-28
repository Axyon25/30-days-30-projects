# Day 19: Signup and Login API (Rust, axum, SQLite, argon2)

A small API with user signup and login. Passwords are hashed with argon2 before they are stored, so the database never contains plain passwords.

## Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/signup` | Body: `{"username": "...", "password": "..."}`. Creates a user |
| POST | `/login` | Body: `{"username": "...", "password": "..."}`. Checks the password |

## Usage

```bash
cargo run
```

## Notes

- Passwords must be at least 8 characters.
- Login errors always say "invalid username or password", so attackers cannot tell which usernames exist.
- Passwords are stored as argon2 hashes with a random salt. Plain passwords are never saved.
- The database file `auth.db` is git-ignored.
