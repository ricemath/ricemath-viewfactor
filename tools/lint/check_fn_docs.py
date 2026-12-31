"""Check that every handwritten public function in src/**/*.rs has its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function returns a
Result. Prints `file:line: name: missing ...` and exits 1 when any is missing.
Standard library only.
"""

import re
import sys
from collections.abc import Iterator
from pathlib import Path

FN_RE = re.compile(r"^\s*pub\s+(?:const\s+)?(?:unsafe\s+)?fn\s+(\w+)")
SECTIONS = ("Usage", "Examples", "See also")


def signature(lines: list[str], start: int) -> str:
    """Return the text of the signature from the `fn` line up to the body or semicolon."""
    parts = []
    for line in lines[start:]:
        parts.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    return " ".join(parts)


def doc_block(lines: list[str], start: int) -> list[str]:
    """Return the `///` lines directly above line index `start`, skipping attributes."""
    i = start - 1
    while i >= 0 and lines[i].strip().startswith("#["):
        i -= 1
    block = []
    while i >= 0 and lines[i].strip().startswith("///"):
        block.append(lines[i].strip()[3:].strip())
        i -= 1
    return block


def check_text(text: str) -> Iterator[tuple[int, str, list[str]]]:
    """Yield (line number, name, missing list) for each public function with gaps."""
    lines = text.splitlines()
    for idx, line in enumerate(lines):
        match = FN_RE.match(line)
        if not match:
            continue
        block = doc_block(lines, idx)
        heads = {b[1:].strip() for b in block if b.startswith("# ")}
        need: list[str] = list(SECTIONS)
        if re.search(r"->\s*(?:[\w:]*)?Result\b", signature(lines, idx)):
            need.append("Errors")
        missing = [s for s in need if s not in heads]
        if missing:
            yield idx + 1, match.group(1), missing


def main() -> int:
    """Scan src/ and report every public function with missing sections."""
    bad = 0
    for path in sorted(Path("src").rglob("*.rs")):
        # Generated number forms inherit documentation from their plain functions.
        if path.is_relative_to(Path("src/generated")):
            continue
        for lineno, name, missing in check_text(path.read_text(encoding="utf-8")):
            print(f"{path}:{lineno}: {name}: missing # " + ", # ".join(missing))
            bad += 1
    if bad:
        print(f"{bad} public function(s) lack rustdoc sections")
        return 1
    return 0


def self_test() -> int:
    """Prove the check passes a complete block and flags an incomplete one."""
    good = "/// # Usage\n/// # Examples\n/// # See also\npub fn a() {}\n"
    if list(check_text(good)):
        return 1
    bad = "/// # Usage\npub fn a() -> Result<(), E> {}\n"
    got = list(check_text(bad))
    if [g[2] for g in got] != [["Examples", "See also", "Errors"]]:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv else main())
