use std::collections::HashMap;
use std::env;
use std::fs;

const STOP_WORDS: &[&str] = &[
    "a", "an", "and", "are", "as", "at", "be", "but", "by", "for", "from", "has", "have",
    "in", "is", "it", "of", "on", "or", "that", "the", "this", "to", "was", "were", "will", "with",
];

fn split_sentences(text: &str) -> Vec<String> {
    text.split(|c: char| matches!(c, '.' | '!' | '?' | '\n'))
        .map(|s| s.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|s| !s.is_empty())
        .collect()
}

fn words(sentence: &str) -> Vec<String> {
    sentence
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_lowercase())
        .filter(|w| !STOP_WORDS.contains(&w.as_str()))
        .collect()
}

fn word_frequencies(sentences: &[String]) -> HashMap<String, usize> {
    let mut freq = HashMap::new();
    for sentence in sentences {
        for word in words(sentence) {
            *freq.entry(word).or_insert(0) += 1;
        }
    }
    freq
}

/// Average frequency of the sentence's words. Averaging stops long sentences from winning just by length.
fn score(sentence: &str, freq: &HashMap<String, usize>) -> f64 {
    let ws = words(sentence);
    if ws.is_empty() {
        return 0.0;
    }
    let total: usize = ws.iter().map(|w| freq.get(w).copied().unwrap_or(0)).sum();
    total as f64 / ws.len() as f64
}

fn summarize(text: &str, count: usize) -> Vec<String> {
    let sentences = split_sentences(text);
    let freq = word_frequencies(&sentences);

    let mut ranked: Vec<(usize, f64)> = sentences
        .iter()
        .enumerate()
        .map(|(i, s)| (i, score(s, &freq)))
        .collect();

    // Highest score first. On a tie, the earlier sentence wins.
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));

    let mut chosen: Vec<usize> = ranked.iter().take(count).map(|(i, _)| *i).collect();
    chosen.sort(); // restore the original order

    chosen.into_iter().map(|i| sentences[i].clone()).collect()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 || args.len() > 3 {
        eprintln!("Usage: day-13-notes-summarizer <file> [number of sentences]");
        std::process::exit(1);
    }

    let count: usize = match args.get(2) {
        Some(n) => match n.parse() {
            Ok(v) if v > 0 => v,
            _ => {
                eprintln!("Error: sentence count must be a positive number");
                std::process::exit(1);
            }
        },
        None => 3,
    };

    let text = match fs::read_to_string(&args[1]) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("Error: could not read {}: {e}", args[1]);
            std::process::exit(1);
        }
    };

    let summary = summarize(&text, count);
    if summary.is_empty() {
        println!("No sentences found.");
        return;
    }
    for sentence in summary {
        println!("- {sentence}.");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_on_punctuation_and_newlines() {
        let s = split_sentences("One two. Three! Four?\nFive");
        assert_eq!(s, vec!["One two", "Three", "Four", "Five"]);
    }

    #[test]
    fn stop_words_are_ignored() {
        assert_eq!(words("The cat is on the mat"), vec!["cat", "mat"]);
    }

    #[test]
    fn picks_top_sentences_in_original_order() {
        let text = "Rust is fast. Cats sleep a lot. Rust is safe and fast. Dogs bark.";
        let summary = summarize(text, 2);
        assert_eq!(summary, vec!["Rust is fast", "Rust is safe and fast"]);
    }
}