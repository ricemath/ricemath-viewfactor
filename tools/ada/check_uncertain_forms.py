"""Print each C function that has an uncertainty form but none in the Ada specifications.

Usage: check_uncertain_forms.py [--header PATH_OR_DIR] [--ada DIR]

A C function has an uncertainty form when the header declares `rm_viewfactor_<name>_u`
or `rm_viewfactor_<name>_propagate`, with an optional `_f32` or `_f64` before the suffix
(the f32 and f64 forms count as one function). An Ada function has one when a package
specification declares `function <Name> (...) return Uncertain_Result`.
The check reads both trees on every run and saves nothing. Names print in name order.
"""
import argparse
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
C_FORM = re.compile(r"\brm_viewfactor_([a-z0-9_]+?)(?:_f32|_f64)?_(?:u|propagate)\s*\(")
ADA_FORM = re.compile(
    r"\bfunction\s+([A-Za-z0-9_]+)\s*(?:\((?:[^()]|\([^()]*\))*\))?\s*return\s+(?:[A-Za-z0-9_.]*\.)?Uncertain_Result\b",
    re.IGNORECASE | re.DOTALL,
)


def c_names(path: pathlib.Path) -> set[str]:
    """Names of the C functions that have an uncertainty form."""
    files = sorted(path.glob("*.h")) if path.is_dir() else [path]
    names = set()
    for f in files:
        names.update(C_FORM.findall(f.read_text(encoding="utf-8")))
    return names


def ada_names(path: pathlib.Path) -> set[str]:
    """Lower-case names of the Ada functions that return Uncertain_Result."""
    names = set()
    for f in sorted(path.rglob("*.ads")):
        text = re.sub(r"--[^\n]*", "", f.read_text(encoding="utf-8"))
        names.update(m.lower() for m in ADA_FORM.findall(text))
    return names


def missing(header: pathlib.Path, ada: pathlib.Path) -> list[str]:
    """C functions with no Ada uncertainty form, in name order."""
    return sorted(c_names(header) - ada_names(ada))


def main(argv: list[str] | None = None) -> int:
    """Print the missing function names; return the exit status."""
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--header", default=str(ROOT / "capi" / "include"))
    p.add_argument("--ada", default=str(ROOT / "ada"))
    args = p.parse_args(argv)
    for name in missing(pathlib.Path(args.header), pathlib.Path(args.ada)):
        print(name)
    return 0


if __name__ == "__main__":
    sys.exit(main())
