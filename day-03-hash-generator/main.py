import argparse
import hashlib
from pathlib import Path

CHUNK_SIZE = 64 * 1024  # read 64 KB at a time, so large files don't fill memory
ALGORITHMS = ["md5", "sha1", "sha256"]


def hash_file(path: Path, algorithm: str) -> str:
    """Return the hex digest of a file using the given algorithm."""
    hasher = hashlib.new(algorithm)
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(CHUNK_SIZE), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Generate MD5, SHA-1 and SHA-256 hashes of a file")
    parser.add_argument("file", type=Path, help="path to the file")
    parser.add_argument(
        "--algorithm",
        choices=ALGORITHMS,
        help="compute only this algorithm (default: all three)",
    )
    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()

    if not args.file.is_file():
        parser.error(f"File not found: {args.file}")

    algorithms = [args.algorithm] if args.algorithm else ALGORITHMS
    for algorithm in algorithms:
        digest = hash_file(args.file, algorithm)
        print(f"{algorithm.upper():<8}{digest}")


if __name__ == "__main__":
    main()