# Day 02: Caesar and Vigenere Cipher CLI

A command-line tool to encrypt and decrypt text using the Caesar or Vigenere cipher.

## Features

- Caesar cipher with a custom shift (default: 3)
- Vigenere cipher with a letters-only key
- Encrypt and decrypt modes
- Upper and lower case letters are preserved
- Numbers, spaces, and punctuation are left unchanged

## Requirements

- Python 3.10 or newer
- No external libraries

## Usage

```bash
python3 main.py <cipher> <mode> "<text>" [options]
```

| Argument | Values | Description |
|---|---|---|
| `cipher` | `caesar`, `vigenere` | Cipher to use |
| `mode` | `encrypt`, `decrypt` | Operation to perform |
| `text` | any string | Text to process |
| `--shift` | integer | Shift for Caesar (default: 3) |
| `--key` | letters only | Key for Vigenere (required) |

## Examples

Caesar encrypt:
```bash
python3 main.py caesar encrypt "Hello, World!" --shift 3
# Khoor, Zruog!
```

Caesar decrypt:
```bash
python3 main.py caesar decrypt "Khoor, Zruog!" --shift 3
# Hello, World!
```

Vigenere encrypt:
```bash
python3 main.py vigenere encrypt "Attack at dawn" --key lemon
# Lxfopv ef rnhr
```

Vigenere decrypt:
```bash
python3 main.py vigenere decrypt "Lxfopv ef rnhr" --key lemon
# Attack at dawn
```

## How it works

- **Caesar:** Each letter moves forward by a fixed number of positions in the alphabet. Decryption moves it backward by the same amount.
- **Vigenere:** Each letter is shifted by the matching letter of the key. The key repeats across the text. Only letters use up key characters; spaces and punctuation are skipped.

## Note

Caesar and Vigenere are classical ciphers. They are easy to break and must not be used to protect real secrets. This project is for learning how substitution ciphers work.