# Day 04: File Integrity Checker

Saves SHA-256 hashes of every file in a folder as a baseline, then detects files that were modified, deleted, or added later.

## Usage

```bash
# 1. Create a baseline
python3 main.py init <folder> --db baseline.json

# 2. Later, check for changes
python3 main.py check --db baseline.json
```

## Example output

```
MODIFIED  a.txt
MISSING   b.txt
NEW       c.txt

1 modified, 1 missing, 1 new
```

## How it works

- `init` walks the folder, hashes each file with SHA-256, and writes the results to a JSON file.
- `check` recomputes the hashes and compares them with the JSON file.
- Large files are read in 64 KB chunks.

## Notes

- Keep the baseline JSON somewhere safe. If an attacker can change both the files and the JSON, the check can be fooled.