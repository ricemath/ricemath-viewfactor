"""Check that every workflow file of a folder is valid YAML with a `jobs` mapping.

Usage: check_workflow_yaml.py <folder>   or   check_workflow_yaml.py --self-test
Prints file, line and reason for each bad file and exits 1 if there is one.
PyYAML reads the key `on` as True; that is not refused.
"""

import sys
from pathlib import Path

import yaml


def problem(text: str) -> tuple[int, str] | None:
    """Return (line, reason) for the first fault of the text, or None."""
    try:
        data = yaml.safe_load(text)
    except yaml.YAMLError as err:
        mark = getattr(err, "problem_mark", None)
        line = mark.line + 1 if mark else 0
        reason = getattr(err, "problem", None) or str(err)
        return line, reason
    if not isinstance(data, dict) or not isinstance(data.get("jobs"), dict):
        return 0, "no `jobs` mapping"
    return None


def check_folder(folder: str) -> int:
    """Print each bad file of the folder; return 1 if there is one, else 0."""
    bad = 0
    files = sorted(p for p in Path(folder).iterdir() if p.suffix in (".yml", ".yaml"))
    for path in files:
        found = problem(path.read_text(encoding="utf-8"))
        if found:
            print(f"{path}: line {found[0]}: {found[1]}")
            bad += 1
    return 1 if bad else 0


GOOD = (
    "on: push\njobs:\n  a:\n    steps:\n      - run: |\n"
    '          python3 -c "import sys\n          print(1)"\n'
)
BAD = (
    "on: push\njobs:\n  a:\n    steps:\n      - run: |\n"
    '          python3 -c "import sys\nprint(1)"\n'
)


def self_test() -> int:
    """Prove on texts in memory that a column 1 program line is refused."""
    assert problem(GOOD) is None, "indented program line must pass"
    found = problem(BAD)
    assert found is not None, "program line at column 1 must be refused"
    assert found[0] > 0, "the line must be named"
    assert problem("on: push\n") is not None, "missing jobs must be refused"
    print("self-test ok")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check the folder named in argv."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_workflow_yaml.py <folder> | --self-test")
        return 2
    return check_folder(argv[0])


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
