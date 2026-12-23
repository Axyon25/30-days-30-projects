use std::collections::HashMap;
use std::env;
use std::fs;
use std::net::IpAddr;

const FAILED_MARKER: &str = "Failed password";

/// Returns the IP that follows the word "from", if the line is a failed login.
fn failed_login_ip(line: &str) -> Option<IpAddr> {
    if !line.contains(FAILED_MARKER) {
        return None;
    }
    let mut words = line.split_whitespace();
    while let Some(word) = words.next() {
        if word == "from" {
            return words.next()?.parse().ok();
        }
    }
    None
}

/// Returns the total number of failed login lines and the count of attempts per IP.
fn count_failed_logins(text: &str) -> (usize, HashMap<IpAddr, usize>) {
    let mut total = 0;
    let mut per_ip: HashMap<IpAddr, usize> = HashMap::new();

    for line in text.lines() {
        if line.contains(FAILED_MARKER) {
            total += 1;
        }
        if let Some(ip) = failed_login_ip(line) {
            *per_ip.entry(ip).or_insert(0) += 1;
        }
    }
    (total, per_ip)
}

fn top_ips(per_ip: &HashMap<IpAddr, usize>, n: usize) -> Vec<(IpAddr, usize)> {
    let mut list: Vec<(IpAddr, usize)> = per_ip.iter().map(|(ip, c)| (*ip, *c)).collect();
    // Most attempts first. Ties are sorted by IP address.
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: day-15-log-analyzer <logfile> [top N]");
        std::process::exit(1);
    }

    let top_n: usize = match args.get(2) {
        Some(n) => match n.parse() {
            Ok(v) if v > 0 => v,
            _ => {
                eprintln!("Error: top N must be a positive number");
                std::process::exit(1);
            }
        },
        None => 5,
    };

    let text = match fs::read_to_string(&args[1]) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Error: could not read {}: {e}", args[1]);
            std::process::exit(1);
        }
    };

    let (total, per_ip) = count_failed_logins(&text);
    println!("Failed login attempts: {total}");
    println!("Unique source IPs: {}", per_ip.len());

    if per_ip.is_empty() {
        println!("No failed logins with a valid IP found.");
        return;
    }

    println!("\nTop {} source IPs:", top_n.min(per_ip.len()));
    for (ip, count) in top_ips(&per_ip, top_n) {
        println!("  {:<18} {count}", ip.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_ip_after_from() {
        let line = "Dec 22 sshd[1]: Failed password for root from 203.0.113.5 port 22 ssh2";
        assert_eq!(failed_login_ip(line), Some("203.0.113.5".parse::<IpAddr>().unwrap()));
    }

    #[test]
    fn ignores_successful_logins() {
        let line = "Dec 22 sshd[2]: Accepted password for abhi from 198.51.100.7 port 22";
        assert_eq!(failed_login_ip(line), None);
    }

    #[test]
    fn counts_and_ranks_ips() {
        let log = "Failed password for root from 203.0.113.5 port 1\n\
                   Failed password for admin from 203.0.113.5 port 2\n\
                   Failed password for test from 198.51.100.9 port 3\n\
                   Accepted password for abhi from 198.51.100.7 port 4";
        let (total, per_ip) = count_failed_logins(log);
        assert_eq!(total, 3);

        let top = top_ips(&per_ip, 1);
        assert_eq!(top[0].0.to_string(), "203.0.113.5");
        assert_eq!(top[0].1, 2);
    }
}