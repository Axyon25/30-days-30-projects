# Day 03: File Hash Generator

Generates MD5, SHA-1 and SHA-256 hashes for any file. Large files are read in chunks, so memory usage stays low.

## Usage

```bash
python3 main.py <file>
python3 main.py <file> --algorithm sha256
```

## Example

```bash
python3 main.py test.txt
# MD5     b1946ac92492d2347c6235b4d2611184
# SHA1    f572d396fae9206628714fb2ce00f72e94f2258f
# SHA256  5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03
```

## Notes

- MD5 and SHA-1 are broken for security purposes (collisions are possible). They are useful for checking accidental corruption, but use SHA-256 for anything security-related.