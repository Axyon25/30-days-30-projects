use clap::Parser;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const LOCALHOST: &str = "127.0.0.1";

/// Scan TCP ports on localhost only
#[derive(Parser)]
struct Cli {
    /// First port to scan
    #[arg(long, default_value_t = 1)]
    start: u16,

    /// Last port to scan (inclusive)
    #[arg(long, default_value_t = 1024)]
    end: u16,

    /// Connection timeout in milliseconds
    #[arg(long, default_value_t = 200)]
    timeout_ms: u64,
}

fn is_open(port: u16, timeout: Duration) -> bool {
    let addr: SocketAddr = format!("{LOCALHOST}:{port}")
        .parse()
        .expect("valid localhost address");
    TcpStream::connect_timeout(&addr, timeout).is_ok()
}

fn scan(start: u16, end: u16, timeout: Duration) -> Vec<u16> {
    (start..=end)
        .filter(|&port| is_open(port, timeout))
        .collect()
}

fn main() {
    let cli = Cli::parse();

    if cli.start == 0 || cli.start > cli.end {
        eprintln!("Error: invalid port range {}-{}", cli.start, cli.end);
        std::process::exit(1);
    }

    let timeout = Duration::from_millis(cli.timeout_ms);
    println!("Scanning {LOCALHOST} ports {}-{}...", cli.start, cli.end);

    let open = scan(cli.start, cli.end, timeout);

    if open.is_empty() {
        println!("No open ports found.");
    } else {
        println!("Open ports:");
        for port in open {
            println!("  {port}/tcp open");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn detects_open_port() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_open(port, Duration::from_millis(500)));
    }

    #[test]
    fn closed_port_is_not_open() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);
        assert!(!is_open(port, Duration::from_millis(500)));
    }
}