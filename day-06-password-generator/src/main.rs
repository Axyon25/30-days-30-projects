use clap::Parser;
use rand::seq::{IndexedRandom, SliceRandom};

const LOWER: &[u8] = b"abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &[u8] = b"0123456789";
const SYMBOLS: &[u8] = b"!@#$%^&*()-_=+[]{};:,.<>?";

/// Generate a cryptographically secure random password
#[derive(Parser)]
struct Cli {
    /// Password length
    #[arg(short, long, default_value_t = 16)]
    length: usize,

    /// Do not include symbols
    #[arg(long)]
    no_symbols: bool,
}

fn generate(length: usize, use_symbols: bool) -> Result<String, String> {
    let mut pools: Vec<&[u8]> = vec![LOWER, UPPER, DIGITS];
    if use_symbols {
        pools.push(SYMBOLS);
    }
    if length < pools.len() {
        return Err(format!("length must be at least {}", pools.len()));
    }

    let mut rng = rand::rng();
    let all: Vec<u8> = pools.concat();

    // One character from each pool, so every type is always present
    let mut chars: Vec<u8> = pools
        .iter()
        .map(|pool| *pool.choose(&mut rng).expect("pool is not empty"))
        .collect();

    // Fill the rest from all pools combined
    while chars.len() < length {
        chars.push(*all.choose(&mut rng).expect("pool is not empty"));
    }

    // Shuffle so the guaranteed characters are not always at the start
    chars.shuffle(&mut rng);

    Ok(chars.into_iter().map(char::from).collect())
}

fn main() {
    let cli = Cli::parse();

    match generate(cli.length, !cli.no_symbols) {
        Ok(password) => println!("{password}"),
        Err(message) => {
            eprintln!("Error: {message}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_requested_length() {
        assert_eq!(generate(20, true).unwrap().len(), 20);
    }

    #[test]
    fn rejects_too_short() {
        assert!(generate(2, true).is_err());
    }

    #[test]
    fn no_symbols_means_alphanumeric_only() {
        let password = generate(30, false).unwrap();
        assert!(password.chars().all(|c| c.is_ascii_alphanumeric()));
    }
}