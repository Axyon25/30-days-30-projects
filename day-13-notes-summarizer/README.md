# Day 13: Offline Notes Summarizer (Rust)

Reads a text file and picks the most important sentences using word frequency. Works fully offline and uses only the standard library.

## Usage

```bash
cargo run -- notes.txt
cargo run -- notes.txt 2
```

The second argument is how many sentences to show (default: 3).

## How it works

- Splits the text into sentences at `.`, `!`, `?` and new lines.
- Counts how often each word appears, ignoring common words like "the" and "is".
- Scores each sentence by the average frequency of its words.
- Prints the top sentences in their original order.

## Notes

- Decimal numbers like `3.5` are split into two sentences.
- This is a simple heuristic, not an AI model. It works best on text where important words repeat.
