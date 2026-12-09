import argparse
import string

ALPHABET = string.ascii_lowercase


def shift_char(char: str, shift: int) -> str:
    """Shift a single letter, keeping its case. Non-letters are returned as-is."""
    if char.isalpha():
        base = ord("A") if char.isupper() else ord("a")
        return chr((ord(char) - base + shift) % 26 + base)
    return char


def caesar(text: str, shift: int, decrypt: bool = False) -> str:
    """Caesar cipher: every letter shifts by the same amount."""
    if decrypt:
        shift = -shift
    return "".join(shift_char(c, shift) for c in text)


def vigenere(text: str, key: str, decrypt: bool = False) -> str:
    """Vigenere cipher: each letter shifts by the matching letter of the key."""
    key = "".join(c for c in key.lower() if c.isalpha())
    if not key:
        raise ValueError("Key must contain at least one letter.")

    result = []
    key_index = 0
    for char in text:
        if char.isalpha():
            shift = ALPHABET.index(key[key_index % len(key)].lower())
            if decrypt:
                shift = -shift
            result.append(shift_char(char, shift))
            key_index += 1
        else:
            result.append(char)
    return "".join(result)


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Caesar and Vigenere cipher tool")
    parser.add_argument("cipher", choices=["caesar", "vigenere"], help="cipher to use")
    parser.add_argument("mode", choices=["encrypt", "decrypt"], help="encrypt or decrypt")
    parser.add_argument("text", help="text to process")
    parser.add_argument(
        "--shift",
        type=int,
        default=3,
        help="shift amount for Caesar (default: 3)",
    )
    parser.add_argument(
        "--key",
        help="key for Vigenere (letters only)",
    )
    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()
    decrypt = args.mode == "decrypt"

    try:
        if args.cipher == "caesar":
            result = caesar(args.text, args.shift, decrypt)
        else:
            if not args.key:
                parser.error("Vigenere needs --key")
            result = vigenere(args.text, args.key, decrypt)
    except ValueError as error:
        parser.error(str(error))

    print(result)


if __name__ == "__main__":
    main()