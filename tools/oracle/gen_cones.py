"""Generate cone and frustum references with mpmath; never call the Rust implementation."""

import argparse
import pathlib
import platform
import runpy
from importlib import import_module
from typing import Any as _Any

Num = _Any
mp = import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
DISKS = runpy.run_path(str(HERE / "formulas.py"))["o_coaxial_disks"]


def frustum(r1: Num, r2: Num, h: Num) -> list[tuple[str, Num]]:
    """Interior frustum factors from the disk form and the enclosure rules."""
    s = mp.sqrt(h * h + (r1 - r2) ** 2)
    lateral = mp.pi * (r1 + r2) * s
    e1 = 1 - DISKS(r1, r2, h)
    e2 = 1 - DISKS(r2, r1, h)
    l1 = mp.pi * r1 * r1 * e1 / lateral
    l2 = mp.pi * r2 * r2 * e2 / lateral
    return [
        ("frustum_end_to_lateral", e1),
        ("frustum_lateral_to_end", l1),
        ("frustum_lateral_to_lateral", 1 - l1 - l2),
    ]


def rows() -> list[str]:
    """Return the fixture rows."""
    out = []
    with mp.workdps(50):
        for alpha in ("0.05", "0.5", "0.785398163397448", "1.2", "1.5"):
            a = mp.mpf(alpha)
            for name, v in (
                ("cone_lateral_to_base", mp.sin(a)),
                ("cone_lateral_to_lateral", 1 - mp.sin(a)),
            ):
                out.append(
                    "\t".join([name, alpha, "-", "-", repr(float(v)), mp.nstr(v, 30)])
                )
        for r1, r2, h in (
            ("1", "2", "1"),
            ("0.5", "1", "2"),
            ("1", "1", "1"),
            ("0.2", "3", "0.5"),
            ("2", "1", "10"),
        ):
            for name, v in frustum(mp.mpf(r1), mp.mpf(r2), mp.mpf(h)):
                out.append("\t".join([name, r1, r2, h, repr(float(v)), mp.nstr(v, 30)]))
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    stamp = f"date {date}; Python {platform.python_version()}; mpmath {mp.__version__}"
    header = [
        "# generator: tools/oracle/gen_fixtures.py 1.0 (cones, by gen_cones.py); "
        + stamp,
        "# O: mpmath 50 digits; cone: sin(alpha); frustum: disk form, reciprocity, summation",
        "function\ta1\ta2\ta3\to\to_dec",
    ]
    pathlib.Path("tests/fixtures/cones.tsv").write_text(
        "\n".join(header + rows()) + "\n", encoding="utf-8"
    )
