import argparse
import base64
import binascii
import sys
from pathlib import Path


def read_input(args: argparse.Namespace) -> bytes:
    """Read input from --file if given, otherwise from the text argument."""
    if args.file:
        if not args.file.is_file():
            raise ValueError(f"File not found: {args.file}")
        return args.file.read_bytes()
    if args.text is None:
        raise ValueError("Give some text or use --file.")
    return args.text.encode("utf-8")


def write_output(result: bytes, args: argparse.Namespace) -> None:
    """Save to --output if given, otherwise print to the terminal."""
    if args.output:
        args.output.write_bytes(result)
        print(f"Wrote {len(result)} bytes to {args.output}")
        return
    try:
        print(result.decode("utf-8"))
    except UnicodeDecodeError:
        sys.exit("Output is not UTF-8 text. Use --output to save it as a file.")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Encode and decode Base64 text or files")
    subparsers = parser.add_subparsers(dest="command", required=True)

    encode = subparsers.add_parser("encode", help="encode data to Base64")
    decode = subparsers.add_parser("decode", help="decode Base64 data")

    for sub in (encode, decode):
        sub.add_argument("text", nargs="?", help="input text")
        sub.add_argument("--file", type=Path, help="read input from a file")
        sub.add_argument("--output", type=Path, help="write result to a file")

    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()

    try:
        data = read_input(args)
        if args.command == "encode":
            result = base64.b64encode(data)
        else:
            result = base64.b64decode(data.strip(), validate=True)
    except binascii.Error as error:
        parser.error(f"Invalid Base64 input: {error}")
    except ValueError as error:
        parser.error(str(error))

    write_output(result, args)


if __name__ == "__main__":
    main()