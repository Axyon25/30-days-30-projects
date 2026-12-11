import argparse
import hashlib
import json
import sys
from pathlib import Path

CHUNK_SIZE = 64 * 1024
DEFAULT_DB = Path("integrity.json")


def hash_file(path: Path) -> str:
    """Return the SHA-256 hex digest of a file."""
    hasher = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(CHUNK_SIZE), b""):
            hasher.update(chunk)
    return hasher.hexdigest()


def scan(folder: Path, db_path: Path) -> dict[str, str]:
    """Hash every file under folder. Keys are relative paths. The baseline file itself is skipped."""
    hashes = {}
    db_resolved = db_path.resolve()
    for path in sorted(folder.rglob("*")):
        if path.is_file() and path.resolve() != db_resolved:
            key = path.relative_to(folder).as_posix()
            hashes[key] = hash_file(path)
    return hashes


def cmd_init(args: argparse.Namespace) -> None:
    hashes = scan(args.folder, args.db)
    data = {"folder": str(args.folder.resolve()), "files": hashes}
    args.db.write_text(json.dumps(data, indent=2), encoding="utf-8")
    print(f"Saved {len(hashes)} file hashes to {args.db}")


def cmd_check(args: argparse.Namespace) -> None:
    if not args.db.exists():
        sys.exit(f"No baseline found at {args.db}. Run 'init' first.")

    baseline = json.loads(args.db.read_text(encoding="utf-8"))
    folder = Path(baseline["folder"])
    if not folder.is_dir():
        sys.exit(f"Folder from baseline not found: {folder}")

    saved = baseline["files"]
    current = scan(folder, args.db)

    modified = [f for f in saved if f in current and saved[f] != current[f]]
    missing = [f for f in saved if f not in current]
    new = [f for f in current if f not in saved]

    if not (modified or missing or new):
        print("OK: no changes detected.")
        return

    for f in modified:
        print(f"MODIFIED  {f}")
    for f in missing:
        print(f"MISSING   {f}")
    for f in new:
        print(f"NEW       {f}")
    print(f"\n{len(modified)} modified, {len(missing)} missing, {len(new)} new")


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description="Detect file changes using SHA-256 hashes")
    subparsers = parser.add_subparsers(dest="command", required=True)

    init = subparsers.add_parser("init", help="save hashes of a folder as the baseline")
    init.add_argument("folder", type=Path, help="folder to protect")
    init.add_argument("--db", type=Path, default=DEFAULT_DB, help="baseline JSON file")
    init.set_defaults(func=cmd_init)

    check = subparsers.add_parser("check", help="compare the folder with the baseline")
    check.add_argument("--db", type=Path, default=DEFAULT_DB, help="baseline JSON file")
    check.set_defaults(func=cmd_check)

    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()

    if args.command == "init" and not args.folder.is_dir():
        parser.error(f"Not a folder: {args.folder}")

    args.func(args)


if __name__ == "__main__":
    main()