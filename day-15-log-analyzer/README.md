# Day 15: Failed Login Log Analyzer (Rust)

Reads a log file, counts failed SSH password attempts, and lists the IP addresses with the most attempts.

## Usage

```bash
cargo run -- auth.log
cargo run -- auth.log 10
```

The second argument is how many IPs to show (default: 5).

## How it works

- Looks for lines containing `Failed password`.
- Takes the word after `from` and checks that it is a valid IP address.
- Counts attempts per IP and prints the top ones.

## Notes

- Works with OpenSSH-style log lines, such as `/var/log/auth.log`.
- Real system logs may need `sudo` to read. Analyze only logs you own or have permission to read.
