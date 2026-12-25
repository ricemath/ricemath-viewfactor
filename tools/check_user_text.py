"""Check that the text a user reads has no words from the work on the library.

Fails, with file and line, on:
  - "plan row" or "plan rows";
  - a task name: "VIEWF-" followed by at least three more capitalised words joined by "-";
  - "Row " or "task " before a task name that starts with "VIEWF-".

Scope: README.md, CHANGELOG.md, */README.md, docs/*.md, docs/pages/, docs/guide/,
docs/validation/, the citation fields of spec/*.yaml, and the doc comments of src/.
Not read: cobol/, code blocks, PROVENANCE.md, PLAN.md, docs/planning/, docs/expansion/,
docs/sources/ (names such as RM-...-OK are real COBOL names there).

Usage: python3 -I tools/check_user_text.py [--self-test]
"""
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# Work notes in docs/ that no page links to. Each entry: path relative to the repository, reason.
# They are not read by the check. Keep this list short.
WORK_NOTES = [
    ("docs/worker-notes/", "run notes of the factory worker; no page links to them"),
]

PLAN_ROW_RE = re.compile(r"\bplan rows?\b", re.IGNORECASE)
TASK_NAME_RE = re.compile(r"VIEWF(?:-[A-Z0-9]+){3,}")
ROW_TASK_RE = re.compile(r"\b(?:Row|task) [`\"']?VIEWF-")
CITATION_RE = re.compile(r"^\s*(?:-\s+)?(source|via|read|locator|note):")
DOC_COMMENT_RE = re.compile(r"^\s*(//!|///)")
FENCE_RE = re.compile(r"^\s*(```|~~~)")


def problems_in_line(text: str) -> list[tuple[str, str]]:
    """Return a list of (kind, matched text) for one line of user-facing text."""
    return (
        [("plan row", m.group(0)) for m in PLAN_ROW_RE.finditer(text)]
        + [("task name", m.group(0)) for m in TASK_NAME_RE.finditer(text)]
        + [("row or task word", m.group(0)) for m in ROW_TASK_RE.finditer(text)]
    )


def markdown_files() -> list[Path]:
    """Return the markdown files that a user reads."""
    files = []
    for name in ("README.md", "CHANGELOG.md"):
        p = ROOT / name
        if p.is_file():
            files.append(p)
    files += sorted(ROOT.glob("*/README.md"))
    files += sorted((ROOT / "docs").glob("*.md"))
    for sub in ("docs/pages", "docs/guide", "docs/validation"):
        files += sorted((ROOT / sub).rglob("*.md")) if (ROOT / sub).is_dir() else []
    skipped = {ROOT / rel for rel, _reason in WORK_NOTES}
    return [f for f in files if not any(d in (f, *f.parents) for d in skipped)]


def check_markdown(path: Path, report: list[tuple[Path, int, str, str]]) -> None:
    """Check the user-facing lines of one markdown file."""
    in_fence = False
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        for kind, text in problems_in_line(line):
            report.append((path, n, kind, text))


def check_lines(
    path: Path, report: list[tuple[Path, int, str, str]], start_re: re.Pattern[str]
) -> None:
    """Check the lines of one file that match start_re (citation fields or doc comments)."""
    for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not start_re.match(line):
            continue
        for kind, text in problems_in_line(line):
            report.append((path, n, kind, text))


def run() -> int:
    """Check every user-facing file and print the problems."""
    report = []
    for p in markdown_files():
        check_markdown(p, report)
    for p in sorted((ROOT / "spec").glob("*.yaml")):
        check_lines(p, report, CITATION_RE)
    for p in sorted((ROOT / "src").rglob("*.rs")):
        check_lines(p, report, DOC_COMMENT_RE)
    for path, n, kind, text in report:
        print(f"{path.relative_to(ROOT)}:{n}: {kind}: {text}")
    if report:
        print(f"check_user_text: {len(report)} problem(s)")
        return 1
    print("check_user_text: ok")
    return 0


def self_test() -> int:
    """Run the built-in checks of the rules."""
    # Must fail: a plan row word, a task name, and a task word before a task name.
    assert problems_in_line("see the plan row for this") != []
    assert problems_in_line("the plan rows list") != []
    assert problems_in_line("name VIEWF-POLYGON-CONTOUR-INTEGRAL-RS here") != []
    assert problems_in_line("VIEWF-A-B-C") != []
    assert problems_in_line("Row VIEWF-A-B-C writes this") != []
    assert problems_in_line("task VIEWF-A-B-C asked") != []
    # Must pass: a COBOL name, a plain citation, and a short VIEWF word with only two parts.
    assert problems_in_line("COBOL name RM-ABC-OK is real") == []
    assert problems_in_line("the text that asked for this function") == []
    assert problems_in_line("VIEWF-A-B") == []
    # Citation keys in a spec file are read by the same rules.
    assert CITATION_RE.match('  - source: "x"')
    assert not CITATION_RE.match("row: VIEWF-POLYGON-CONTOUR-INTEGRAL-RS")
    print("check_user_text: self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv[1:]:
        sys.exit(self_test())
    rc = self_test()
    sys.exit(rc or run())
