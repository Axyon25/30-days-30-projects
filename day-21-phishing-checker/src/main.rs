use std::env;
use url::{Host, Url};

const SUSPICIOUS_WORDS: &[&str] = &[
    "login", "verify", "account", "secure", "update", "bank", "confirm", "signin", "password",
];

/// One red flag: how many points it adds, and why
type Flag = (u32, String);

fn analyze(raw: &str) -> Result<Vec<Flag>, String> {
    let url = Url::parse(raw).map_err(|e| format!("not a valid URL: {e}"))?;
    let mut flags: Vec<Flag> = Vec::new();

    if url.scheme() != "https" {
        flags.push((1, format!("uses {} instead of https", url.scheme())));
    }

    if !url.username().is_empty() {
        flags.push((3, "has text before @, a common trick to hide the real site".to_string()));
    }

    match url.host() {
        Some(Host::Ipv4(_)) | Some(Host::Ipv6(_)) => {
            flags.push((3, "host is an IP address, not a domain name".to_string()));
        }
        Some(Host::Domain(domain)) => {
            let dots = domain.matches('.').count();
            if dots > 3 {
                flags.push((2, format!("many subdomain levels ({dots} dots in host)")));
            }
            if domain.contains("xn--") {
                flags.push((2, "uses punycode (xn--), which can imitate other letters".to_string()));
            }
            if domain.matches('-').count() >= 3 {
                flags.push((1, "many hyphens in the domain name".to_string()));
            }
        }
        None => return Err("URL has no host".to_string()),
    }

    if let Some(port) = url.port() {
        flags.push((1, format!("uses non-standard port {port}")));
    }

    if raw.len() > 75 {
        flags.push((1, format!("very long URL ({} characters)", raw.len())));
    }

    let lowered = raw.to_lowercase();
    let found: Vec<&str> = SUSPICIOUS_WORDS
        .iter()
        .copied()
        .filter(|word| lowered.contains(word))
        .collect();
    if !found.is_empty() {
        // Each word adds a point, but the total from words is capped at 3
        let points = (found.len() as u32).min(3);
        flags.push((
            points,
            format!("contains words often used in phishing: {}", found.join(", ")),
        ));
    }

    Ok(flags)
}

fn verdict(score: u32) -> &'static str {
    match score {
        0..=1 => "LOW risk",
        2..=3 => "SUSPICIOUS",
        _ => "HIGH risk",
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: day-21-phishing-checker <url>");
        std::process::exit(1);
    }

    let url = &args[1];
    let flags = match analyze(url) {
        Ok(flags) => flags,
        Err(message) => {
            eprintln!("Error: {message}");
            std::process::exit(1);
        }
    };

    let score: u32 = flags.iter().map(|(points, _)| points).sum();

    println!("URL: {url}");
    if flags.is_empty() {
        println!("Red flags: none");
    } else {
        println!("Red flags:");
        for (points, reason) in &flags {
            println!("  +{points} {reason}");
        }
    }
    println!("\nScore: {score}");
    println!("Verdict: {}", verdict(score));
    println!(
        "\nRough heuristic only. The link was not opened, and a URL with no red flags can still be malicious."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score_of(url: &str) -> u32 {
        analyze(url).unwrap().iter().map(|(points, _)| points).sum()
    }

    #[test]
    fn normal_site_has_no_flags() {
        assert_eq!(score_of("https://www.rust-lang.org/learn"), 0);
    }

    #[test]
    fn ip_address_with_http_and_login() {
        // http (1) + IP address (3) + "login" (1)
        assert_eq!(score_of("http://192.168.1.10/login"), 5);
    }

    #[test]
    fn username_trick_is_flagged() {
        assert_eq!(score_of("https://paypal.com@evil.example"), 3);
    }

    #[test]
    fn invalid_url_is_an_error() {
        assert!(analyze("example.com").is_err());
    }
}