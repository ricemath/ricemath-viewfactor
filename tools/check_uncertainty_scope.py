"""Gate check: each function that docs/uncertainty-scope.md names as in scope has a C form.

For the function `module::name` the C header ricemath_viewfactor_propagate.h must declare
`rm_viewfactor_<name>_propagate` and `..._propagate_f32`, and the header
ricemath_viewfactor_measured.h must declare `rm_viewfactor_<name>_u` and `..._f32_u`.
Standard library only. Exit 1 with one line per missing form.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def in_scope_names(page: str) -> list[str]:
    """Return the function names of the rows whose decision is exactly `in scope`."""
    return re.findall(r"^\| `(?:\w+::)?(\w+)` \| in scope \|", page, re.MULTILINE)


def missing(page: str, propagate: str, measured: str) -> list[str]:
    """Return the C names that an in-scope function lacks."""
    result = []
    for name in in_scope_names(page):
        for form, header in (
            (f"rm_viewfactor_{name}_propagate(", propagate),
            (f"rm_viewfactor_{name}_propagate_f32(", propagate),
            (f"rm_viewfactor_{name}_u(", measured),
            (f"rm_viewfactor_{name}_f32_u(", measured),
        ):
            if form not in header:
                result.append(form[:-1])
    return result


def self_test() -> int:
    """Return 0 when a removed form is found and a complete set passes."""
    page = "| `m::f` | in scope | x | y |\n| `m::g` | not in scope: z | x | y |\n"
    full_p = "rm_viewfactor_f_propagate(a); rm_viewfactor_f_propagate_f32(a);"
    full_m = "rm_viewfactor_f_u(a); rm_viewfactor_f_f32_u(a);"
    ok = not missing(page, full_p, full_m)
    cut = missing(page, full_p.replace("rm_viewfactor_f_propagate(", ""), full_m)
    cut_u = missing(page, full_p, full_m.replace("_f32_u(", "_x("))
    return 0 if ok and cut == ["rm_viewfactor_f_propagate"] and len(cut_u) == 1 else 1


def main() -> int:
    """Check the repository files."""
    if self_test() != 0:
        print("self-test of the scope check failed", file=sys.stderr)
        return 1
    page = (ROOT / "docs/uncertainty-scope.md").read_text(encoding="utf-8")
    inc = ROOT / "capi/include"
    propagate = (inc / "ricemath_viewfactor_propagate.h").read_text(encoding="utf-8")
    measured = (inc / "ricemath_viewfactor_measured.h").read_text(encoding="utf-8")
    if not in_scope_names(page):
        print("no in-scope row found in docs/uncertainty-scope.md", file=sys.stderr)
        return 1
    lacks = missing(page, propagate, measured)
    for name in lacks:
        print(f"in scope but not in the C header: {name}", file=sys.stderr)
    return 1 if lacks else 0


if __name__ == "__main__":
    sys.exit(main())
