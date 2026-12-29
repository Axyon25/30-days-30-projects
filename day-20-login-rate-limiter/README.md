# Day 20: Login Rate Limiting (Rust, axum, argon2)

The signup and login API from Day 19, with brute-force protection. After 5 failed logins for a username, that username is locked for 60 seconds.

## Endpoints

| Method | Path | Description |
|---|---|---|
| POST | `/signup` | Body: `{"username": "...", "password": "..."}` |
| POST | `/login` | Body: `{"username": "...", "password": "..."}` |

## Usage

```bash
cargo run
```

## Notes

- Lockouts are per username and kept in memory, so a server restart clears them.
- Limitation: anyone can lock out a real user by failing logins on purpose. Production systems usually limit by IP address too, and add CAPTCHA or multi-factor authentication.
- A successful login clears the failure count for that username.
