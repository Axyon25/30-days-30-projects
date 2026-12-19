use clap::Parser;
use reqwest::blocking::Client;
use reqwest::header::HeaderMap;
use std::time::Duration;

/// Check a website's security headers
#[derive(Parser)]
struct Cli {
    /// URL to check, for example https://example.com
    url: String,

    /// Request timeout in seconds
    #[arg(long, default_value_t = 10)]
    timeout: u64,
}

struct Check {
    header: &'static str,
    why: &'static str,
}

const CHECKS: &[Check] = &[
    Check { header: "strict-transport-security", why: "forces HTTPS for future visits" },
    Check { header: "content-security-policy", why: "limits where scripts and content can load from" },
    Check { header: "x-content-type-options", why: "stops browsers from guessing content types" },
    Check { header: "x-frame-options", why: "blocks the page from being embedded in iframes (clickjacking)" },
    Check { header: "referrer-policy", why: "controls how much URL info is sent to other sites" },
    Check { header: "permissions-policy", why: "restricts browser features like camera and geolocation" },
];

fn validate_url(url: &str) -> Result<(), String> {
    if url.starts_with("http://") || url.starts_with("https://") {
        Ok(())
    } else {
        Err("URL must start with http:// or https://".to_string())
    }
}

fn fetch_headers(url: &str, timeout: Duration) -> Result<HeaderMap, String> {
    let client = Client::builder()
        .timeout(timeout)
        .user_agent("day-11-security-headers-checker")
        .build()
        .map_err(|e| e.to_string())?;

    let response = client
        .get(url)
        .send()
        .map_err(|e| format!("request failed: {e}"))?;

    println!("Status: {}\n", response.status());
    Ok(response.headers().clone())
}

fn check_headers(headers: &HeaderMap) -> Vec<(&'static Check, bool)> {
    CHECKS
        .iter()
        .map(|check| (check, headers.contains_key(check.header)))
        .collect()
}

fn main() {
    let cli = Cli::parse();

    if let Err(message) = validate_url(&cli.url) {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }

    println!("URL: {}", cli.url);

    let headers = match fetch_headers(&cli.url, Duration::from_secs(cli.timeout)) {
        Ok(headers) => headers,
        Err(message) => {
            eprintln!("Error: {message}");
            std::process::exit(1);
        }
    };

    let results = check_headers(&headers);
    let passed = results.iter().filter(|(_, ok)| *ok).count();

    for (check, ok) in &results {
        if *ok {
            println!("[PASS] {}", check.header);
        } else {
            println!("[MISS] {}", check.header);
            println!("       {}", check.why);
        }
    }

    println!("\n{passed}/{} security headers present", results.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    #[test]
    fn detects_present_and_missing_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-frame-options", HeaderValue::from_static("DENY"));

        let results = check_headers(&headers);
        let frame = results.iter().find(|(c, _)| c.header == "x-frame-options").unwrap();
        let csp = results.iter().find(|(c, _)| c.header == "content-security-policy").unwrap();

        assert!(frame.1);
        assert!(!csp.1);
    }

    #[test]
    fn rejects_url_without_scheme() {
        assert!(validate_url("example.com").is_err());
        assert!(validate_url("https://example.com").is_ok());
    }
}