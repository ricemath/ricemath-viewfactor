"""Gate check for workflow action pins.

Fails when a workflow pins pypa/gh-action-pypi-publish to the commit
aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b (that commit does not exist upstream),
or when a `uses: owner/repo@<ref>` line has a ref that is not a 40-character
lowercase hex commit sha. Offline: no network access.

Usage:
  check_action_pins.py FILE...      check the named workflow files
  check_action_pins.py --self-test  run the built-in cases
"""

import re
import sys
from pathlib import Path

BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
GOOD_PYPI_PIN = "pypa/gh-action-pypi-publish@7245906fb61fa33a13554f9d5fb856fe61758086"
USES_RE = re.compile(r"^\s*(?:-\s+)?uses:\s*([A-Za-z0-9_.-]+/[A-Za-z0-9_./-]+)@(\S+)")
SHA_RE = re.compile(r"^[0-9a-f]{40}$")


def problems(name: str, text: str) -> list[str]:
    """Return the problem strings found in one workflow text."""
    found: list[str] = []
    for number, line in enumerate(text.splitlines(), start=1):
        if BAD_PYPI_PIN in line:
            found.append(
                f"{name}:{number}: pins {BAD_PYPI_PIN} "
                f"(commit does not exist; use {GOOD_PYPI_PIN})"
            )
            continue
        match = USES_RE.match(line)
        if match and not SHA_RE.match(match.group(2)):
            found.append(
                f"{name}:{number}: action {match.group(1)} "
                f"ref {match.group(2)!r} is not a 40-character lowercase hex sha"
            )
    return found


def self_test() -> int:
    """Run the three built-in cases: bad pin, short sha, correct file."""
    bad_pin = "    - uses: " + BAD_PYPI_PIN + " # v1.14.3\n"
    short_sha = "    - uses: actions/checkout@v4\n"
    good = (
        "    - uses: " + GOOD_PYPI_PIN + " # v1.14.3\n"
        "    - uses: actions/checkout@08eba0b27e820071cde6df949e0beb9ba4906955 # v4\n"
    )
    cases = [
        ("bad pin", bad_pin, 1),
        ("short sha", short_sha, 1),
        ("correct file", good, 0),
    ]
    for label, text, expected in cases:
        got = problems("case", text)
        if len(got) != expected:
            print(
                f"check_action_pins: self-test FAILED: {label}: "
                f"expected {expected} problem(s), got {got}",
                file=sys.stderr,
            )
            return 1
    print("check_action_pins: self-test ok (3 cases)")
    return 0


def main(argv: list[str]) -> int:
    """Check the named files, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if not argv:
        print("usage: check_action_pins.py FILE... | --self-test", file=sys.stderr)
        return 2
    failures: list[str] = []
    for path in argv:
        try:
            text = Path(path).read_text(encoding="utf-8")
        except OSError as exc:
            print(f"check_action_pins: {path} cannot be read: {exc}", file=sys.stderr)
            return 1
        failures.extend(problems(path, text))
    for failure in failures:
        print(f"gate: ERROR: {failure}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
