# Day 06: Secure Password Generator (Rust)

Generates random passwords using a cryptographically secure random number generator.

## Usage

```bash
cargo run -- --length 20
cargo run -- -l 12 --no-symbols
```

## Options

| Flag | Description |
|---|---|
| `-l, --length` | Password length (default: 16) |
| `--no-symbols` | Exclude symbols |

## Notes

- Each password includes at least one lowercase letter, one uppercase letter, one digit, and (unless `--no-symbols`) one symbol.
- Uses `rand` (ThreadRng), which is seeded from the OS and suitable for security use.