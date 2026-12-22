use std::collections::{HashMap, HashSet};
use std::env;
use std::fs;

const STOP_WORDS: &[&str] = &[
    "the", "and", "for", "with", "you", "your", "are", "will", "have", "has", "this", "that",
    "from", "our", "who", "what", "about", "not", "can", "must", "should", "all", "any", "also",
    "such", "using", "use", "into", "over", "they", "their", "them", "were", "was", "been",
];

struct Report {
    matched: Vec<String>,
    missing: Vec<String>,
}

fn tokenize(text: &str) -> Vec<String> {
    text.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '+' && c != '#')
                .to_lowercase()
        })
        .filter(|w| w.len() >= 3 && !STOP_WORDS.contains(&w.as_str()))
        .collect()
}

fn match_keywords(resume: &str, job: &str) -> Report {
    let resume_words: HashSet<String> = tokenize(resume).into_iter().collect();

    let mut freq: HashMap<String, usize> = HashMap::new();
    for word in tokenize(job) {
        *freq.entry(word).or_insert(0) += 1;
    }

    let mut keywords: Vec<(String, usize)> = freq.into_iter().collect();
    // Most frequent first. Ties are sorted alphabetically.
    keywords.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));

    let mut matched = Vec::new();
    let mut missing = Vec::new();
    for (word, _) in keywords {
        if resume_words.contains(&word) {
            matched.push(word);
        } else {
            missing.push(word);
        }
    }

    Report { matched, missing }
}

fn read_file(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("Error: could not read {path}: {e}");
        std::process::exit(1);
    })
}

fn print_list(title: &str, items: &[String]) {
    println!("{title}");
    if items.is_empty() {
        println!("  (none)");
    } else {
        let shown: Vec<&str> = items.iter().take(10).map(|s| s.as_str()).collect();
        println!("  {}", shown.join(", "));
    }
    println!();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: day-14-resume-matcher <resume.txt> <job.txt>");
        std::process::exit(1);
    }

    let resume = read_file(&args[1]);
    let job = read_file(&args[2]);
    let report = match_keywords(&resume, &job);

    let total = report.matched.len() + report.missing.len();
    if total == 0 {
        println!("No keywords found in the job description.");
        return;
    }

    let percent = report.matched.len() * 100 / total;
    println!(
        "Matched {} of {} job keywords ({}%)\n",
        report.matched.len(),
        total,
        percent
    );
    print_list("Found in resume:", &report.matched);
    print_list("Missing from resume (most important first):", &report.missing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenize_drops_stop_words_and_short_words() {
        assert_eq!(
            tokenize("The Rust and C++ developer"),
            vec!["rust", "c++", "developer"]
        );
    }

    #[test]
    fn finds_matched_and_missing_keywords() {
        let resume = "Built REST APIs in Python and deployed with Docker.";
        let job = "We need Python, Docker and Kubernetes experience. Python is key.";
        let report = match_keywords(resume, job);
        assert!(report.matched.contains(&"python".to_string()));
        assert!(report.matched.contains(&"docker".to_string()));
        assert!(report.missing.contains(&"kubernetes".to_string()));
    }

    #[test]
    fn most_frequent_keyword_comes_first() {
        let report = match_keywords("", "rust rust rust python python");
        assert_eq!(report.missing, vec!["rust", "python"]);
    }
}