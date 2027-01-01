# Day 23: Phishing URL Checker Web App (Rust, axum)

A browser version of the Day 21 phishing checker. Paste a URL, and the page shows a rough risk score and the red flags it found. The link is never opened.

## Usage

```bash
cargo run
```

Then open http://127.0.0.1:3000 in your browser.

## API

| Method | Path | Description |
|---|---|---|
| GET | `/` | The web page |
| POST | `/check` | Body: `{"url": "..."}`. Returns the score, verdict, and flags as JSON |

## Notes

- This is a rule-based heuristic, not a real phishing database.
- A URL with no red flags can still be malicious.
