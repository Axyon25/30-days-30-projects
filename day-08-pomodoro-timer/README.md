# Day 08: Pomodoro Timer (Rust)

A terminal Pomodoro timer. It runs focus sessions with short breaks in between.

## Usage

```bash
cargo run
cargo run -- --work 50 --short-break 10 --cycles 3
```

## Options

| Flag | Default | Description |
|---|---|---|
| `--work` | 25 | Focus session length in minutes |
| `--short-break` | 5 | Break length in minutes |
| `--cycles` | 4 | Number of focus sessions |

## Notes

- No break is taken after the last session.
- Ends with a terminal bell when each phase completes.