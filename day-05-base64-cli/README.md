# Day 05: Base64 Encoder and Decoder CLI

Encode and decode Base64 text or files from the command line.

## Usage

```bash
python3 main.py encode "some text"
python3 main.py decode "c29tZSB0ZXh0"
python3 main.py encode --file input.bin --output encoded.txt
python3 main.py decode --file encoded.txt --output decoded.bin
```

## Notes

- Base64 is encoding, not encryption. Anyone can decode it, so never use it to hide passwords or secrets.
- Decoding uses strict validation, so invalid input gives an error instead of wrong output.