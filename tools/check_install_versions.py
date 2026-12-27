"""Reject pinned registry versions in public pip and npm install commands."""

import re
import sys
from pathlib import Path

FILES = (
    "README.md",
    "python/README.md",
    "wasm/js/README.md",
    "docs/python.md",
    "docs/python-install.md",
    "docs/wasm.md",
    "docs/excel.md",
    "docs/matlab.md",
    "docs/perl.md",
    "docs/go.md",
)
PIN = re.compile(r"(?:pip|npm)\s+install\b[^\n]*?(?:==|@)\s*v?\d+\.\d+(?:\.\d+)?")


def check(root: Path) -> list[str]:
    """Return pinned registry install commands found in the user-facing pages."""
    errors = []
    for name in FILES:
        path = root / name
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if PIN.search(line):
                errors.append(f"{name}:{number}: pinned registry install command")
    return errors


def self_test() -> None:
    """Check that pinned commands are caught and unpinned commands pass."""
    assert PIN.search("pip install package==0.0.0")
    assert PIN.search("npm install @scope/package@0.0.0")
    assert not PIN.search("pip install package")
    assert not PIN.search("npm install @scope/package")


def main() -> int:
    """Run the install command check or its self-test."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else Path.cwd()
    errors = check(root)
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
