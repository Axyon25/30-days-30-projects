use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use clap::Parser;
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};

/// Decode a JWT's header and payload (does NOT verify the signature)
#[derive(Parser)]
struct Cli {
    /// The JWT string (header.payload.signature)
    token: String,
}

fn split_token(token: &str) -> Result<(&str, &str, &str), String> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    match parts.as_slice() {
        [header, payload, signature] => Ok((*header, *payload, *signature)),
        _ => Err(format!(
            "a JWT has 3 parts separated by '.', found {}",
            parts.len()
        )),
    }
}

fn decode_part(part: &str, name: &str) -> Result<Value, String> {
    let bytes = URL_SAFE_NO_PAD
        .decode(part.trim_end_matches('='))
        .map_err(|e| format!("{name} is not valid base64url: {e}"))?;
    serde_json::from_slice(&bytes).map_err(|e| format!("{name} is not valid JSON: {e}"))
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn expiry_status(payload: &Value) -> Option<String> {
    let exp = payload.get("exp")?.as_u64()?;
    let now = now_unix();
    if exp < now {
        Some(format!("EXPIRED (exp {exp}, now {now})"))
    } else {
        Some(format!("valid for {} more seconds (exp {exp})", exp - now))
    }
}

fn run(token: &str) -> Result<(), String> {
    let (header_b64, payload_b64, signature) = split_token(token)?;
    let header = decode_part(header_b64, "header")?;
    let payload = decode_part(payload_b64, "payload")?;

    println!("HEADER");
    println!("{}\n", serde_json::to_string_pretty(&header).map_err(|e| e.to_string())?);

    println!("PAYLOAD");
    println!("{}\n", serde_json::to_string_pretty(&payload).map_err(|e| e.to_string())?);

    match expiry_status(&payload) {
        Some(status) => println!("Expiry: {status}"),
        None => println!("Expiry: no 'exp' claim"),
    }

    println!("Signature: {} characters (NOT verified)", signature.len());
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    if let Err(message) = run(&cli.token) {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_three_parts() {
        let (h, p, s) = split_token("aaa.bbb.ccc").unwrap();
        assert_eq!((h, p, s), ("aaa", "bbb", "ccc"));
    }

    #[test]
    fn rejects_wrong_part_count() {
        assert!(split_token("only.two").is_err());
    }

    #[test]
    fn decodes_sample_payload() {
        // {"sub":"123"} encoded as base64url without padding
        let value = decode_part("eyJzdWIiOiIxMjMifQ", "payload").unwrap();
        assert_eq!(value["sub"], "123");
    }
}