# Day 21: Phishing URL Checker (Rust)

Checks a URL for common phishing red flags and gives a rough risk score. It does not open the link.

## Usage

```bash
cargo run -- "https://www.rust-lang.org/learn"
cargo run -- "http://192.168.1.10/secure-login/verify?account=1"
```

## Checks

- Uses http instead of https
- Has text before `@` (hides the real host)
- Host is an IP address
- Many subdomain levels, punycode (`xn--`), or many hyphens in the domain
- Non-standard port
- Very long URL
- Words often used in phishing, such as "login", "verify", "account"

## Notes

- This is a rule-based heuristic, not a real malware or phishing database.
- A URL with no red flags can still be malicious. Never enter passwords on a site you reached through an unverified link.
