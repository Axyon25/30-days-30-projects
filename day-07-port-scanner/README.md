# Day 07: Localhost Port Scanner (Rust)

Checks which TCP ports are open on your own machine (`127.0.0.1`).

## Usage

```bash
cargo run
cargo run -- --start 8000 --end 9000
cargo run -- --timeout-ms 500
```

## Options

| Flag | Default | Description |
|---|---|---|
| `--start` | 1 | First port to scan |
| `--end` | 1024 | Last port to scan (inclusive) |
| `--timeout-ms` | 200 | Connection timeout per port |

## Notes

- Only scans `127.0.0.1`. Do not scan machines you do not own or have permission to test.
- A port is marked open if a TCP connection succeeds within the timeout.
