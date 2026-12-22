# Day 14: Resume Keyword Matcher (Rust)

Compares a resume with a job description and shows which important job keywords the resume contains and which ones are missing.

## Usage

```bash
cargo run -- resume.txt job.txt
```

## How it works

- Splits both texts into words, lowercases them, and removes common words like "the" and "with".
- Ignores words shorter than 3 characters. `C++` and `C#` are kept.
- Counts how often each keyword appears in the job description.
- Checks which keywords also appear in the resume.
- Lists missing keywords with the most frequent ones first.

## Notes

- This is a keyword check only. It does not judge the quality of the resume.
- Use it as a checklist, and only add skills you actually have.
