# Day 09: Markdown Previewer (Rust)

Converts a Markdown file to HTML and opens it in your default browser.

## Usage

```bash
cargo run -- notes.md
cargo run -- notes.md --no-open
```

## Supported syntax

- Headings, bold, italic, lists, links, code blocks
- Tables, strikethrough, and task lists

## Notes

- Output is saved next to the input file with a `.html` extension.
- Opening the browser uses `xdg-open`, which works on Linux desktops.
