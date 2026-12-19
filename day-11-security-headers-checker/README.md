# Day 11: Security Headers Checker (Rust)

Sends a GET request to a URL and reports which common security headers are present or missing.

## Usage

```bash
cargo run -- https://example.com
cargo run -- http://127.0.0.1:8000
```

## Checked headers

- Strict-Transport-Security
- Content-Security-Policy
- X-Content-Type-Options
- X-Frame-Options
- Referrer-Policy
- Permissions-Policy

## Notes

- Only sends a normal GET request. Check sites you own or public test sites.
- Missing headers are not always a vulnerability, but they are a useful checklist.
