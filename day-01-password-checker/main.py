import re
import sys
from pathlib import Path

COMMON_FILE = Path(__file__).parent / "common_passwords.txt"


def load_common_passwords() -> set[str]:
    """Load common passwords from the text file, one per line."""
    if not COMMON_FILE.exists():
        return set()
    lines = COMMON_FILE.read_text(encoding="utf-8").splitlines()
    return {line.strip().lower() for line in lines if line.strip()}


def check_strength(password: str, common: set[str]) -> tuple[int, list[str]]:
    """Return a score (0 to 6) and a list of improvement tips."""
    if password.lower() in common:
        return 0, ["This password is too common. Do not use it."]

    score = 0
    tips = []

    if len(password) >= 8:
        score += 1
    else:
        tips.append("Use at least 8 characters.")

    if len(password) >= 12:
        score += 1

    if re.search(r"[a-z]", password):
        score += 1
    else:
        tips.append("Add a lowercase letter.")

    if re.search(r"[A-Z]", password):
        score += 1
    else:
        tips.append("Add an uppercase letter.")

    if re.search(r"\d", password):
        score += 1
    else:
        tips.append("Add a number.")

    if re.search(r"[^\w\s]", password):
        score += 1
    else:
        tips.append("Add a symbol, such as ! @ # $.")

    return score, tips


def label(score: int) -> str:
    """Convert a numeric score into a readable label."""
    if score <= 2:
        return "Weak"
    if score <= 4:
        return "Medium"
    return "Strong"


def main() -> None:
    password = input("Enter your password: ")
    if not password:
        print("No password entered.")
        sys.exit(1)

    common = load_common_passwords()
    score, tips = check_strength(password, common)

    print(f"\nScore: {score}/6 ({label(score)})")
    for tip in tips:
        print(f"- {tip}")


if __name__ == "__main__":
    main()