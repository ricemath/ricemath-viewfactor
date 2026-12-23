"""Reference derivatives and std_dev of the uncertain forms, at 50 digits (mpmath).

python3 -I tools/oracle/uncertain_reference.py --write

Writes tests/data/uncertain_reference.tsv. Each function is the closed form of the plain call
written again here from the view-factor definitions (classical coaxial-disk factor, reciprocity,
summation rule) in mpmath; the derivatives are taken with mpmath's numerical differentiation at
50 digits, not from the Rust code. The coaxial-cylinder forms come from the existing oracle
`gen_coaxial_cylinders.forms` (route O).

Columns: name, inputs, std_devs, gradient, std_dev. Lists are comma separated. The inputs are
binary64 values written with 17 digits; the std_devs are 1 percent of each input. The test
`tests/uncertain_u.rs` replays the file at a relative tolerance of 1e-9 (a derivative that is
zero is compared with an absolute tolerance of 1e-12).
"""

from __future__ import annotations

import argparse
from importlib import import_module
from pathlib import Path
from runpy import run_path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

mp = import_module("mpmath")
Num = mp.mpf
ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "tests" / "data" / "uncertain_reference.tsv"
cox = run_path(str(Path(__file__).with_name("gen_coaxial_cylinders.py")))["forms"]


def disk(r1: Num, r2: Num, h: Num) -> Num:
    """Classical factor from disk 1 to coaxial disk 2."""
    s = 1 + (1 + (r2 / h) ** 2) / (r1 / h) ** 2
    return (s - mp.sqrt(s * s - 4 * (r2 / r1) ** 2)) / 2


def annulus(r1: Num, ri: Num, ro: Num, h: Num) -> Num:
    """Disk 1 to the annulus, as a difference of two disks."""
    return disk(r1, ro, h) - (disk(r1, ri, h) if ri > 0 else 0)


def cyl(r: Num, h: Num) -> tuple[Num, Num, Num, Num]:
    """End to end, end to side, side to end, side to self."""
    ee = disk(r, r, h)
    es = 1 - ee
    se = r / (2 * h) * es
    return ee, es, se, 1 - 2 * se


def coax(ri: Num, ro: Num, length: Num) -> list[Num]:
    """Outer to inner, inner to outer, outer to self, outer to end."""
    return cox(ro / ri, length / ri, mp)


def frustum(r_end: Num, r_other: Num, h: Num) -> tuple[Num, Num]:
    """End to lateral, lateral to end."""
    e = 1 - disk(r_end, r_other, h)
    slant = mp.sqrt(h * h + (r_end - r_other) ** 2)
    return e, r_end**2 * e / ((r_end + r_other) * slant)


def ann_disk(ri: Num, ro: Num, r2: Num, h: Num) -> Num:
    """Annulus to a disk, by reciprocity."""
    inner = ri * ri * disk(ri, r2, h) if ri > 0 else 0
    return (ro * ro * disk(ro, r2, h) - inner) / (ro * ro - ri * ri)


def ann_ann(a_i: Num, a_o: Num, b_i: Num, b_o: Num, h: Num) -> Num:
    """Annulus to an annulus."""
    inner = a_i * a_i * annulus(a_i, b_i, b_o, h) if a_i > 0 else 0
    return (a_o * a_o * annulus(a_o, b_i, b_o, h) - inner) / (a_o * a_o - a_i * a_i)


# name, function, points
CASES: list[tuple[str, Callable[..., Num], list[list[float]]]] = [
    ("cone_lateral_to_base", mp.sin, [[0.5], [1.2]]),
    ("cone_lateral_to_lateral", lambda a: 1 - mp.sin(a), [[0.5], [1.2]]),
    (
        "frustum_end_to_lateral",
        lambda a, b, c: frustum(a, b, c)[0],
        [[1, 2, 1.5], [2, 0.5, 3]],
    ),
    (
        "frustum_lateral_to_end",
        lambda a, b, c: frustum(a, b, c)[1],
        [[1, 2, 1.5], [2, 0.5, 3]],
    ),
    ("cylinder_end_to_end", lambda r, h: cyl(r, h)[0], [[1, 2.5], [3, 0.4]]),
    ("cylinder_end_to_side", lambda r, h: cyl(r, h)[1], [[1, 2.5], [3, 0.4]]),
    ("cylinder_side_to_end", lambda r, h: cyl(r, h)[2], [[1, 2.5], [3, 0.4]]),
    ("cylinder_side_to_self", lambda r, h: cyl(r, h)[3], [[1, 2.5], [3, 0.4]]),
    (
        "coaxial_cylinders_outer_to_inner",
        lambda a, b, c: coax(a, b, c)[0],
        [[1, 2, 3], [1, 1.5, 0.5]],
    ),
    (
        "coaxial_cylinders_inner_to_outer",
        lambda a, b, c: coax(a, b, c)[1],
        [[1, 2, 3], [1, 1.5, 0.5]],
    ),
    (
        "coaxial_cylinders_outer_to_self",
        lambda a, b, c: coax(a, b, c)[2],
        [[1, 2, 3], [1, 1.5, 0.5]],
    ),
    (
        "coaxial_cylinders_outer_to_end",
        lambda a, b, c: coax(a, b, c)[3],
        [[1, 2, 3], [1, 1.5, 0.5]],
    ),
    ("coaxial_disks", disk, [[1, 0.7, 1.2], [2, 3, 0.5]]),
    ("disk_to_coaxial_annulus", annulus, [[1, 0.5, 2, 1.2], [1, 0.25, 0.75, 2]]),
    ("annulus_to_coaxial_disk", ann_disk, [[0.5, 2, 1, 1.2], [0.25, 0.75, 1, 2]]),
    (
        "annulus_to_coaxial_annulus",
        ann_ann,
        [[0.5, 1, 0.4, 2, 1.2], [0.25, 0.75, 1, 1.5, 2]],
    ),
]


def fmt(v: Num) -> str:
    """Write a number with 25 digits."""
    return mp.nstr(v, 25)


@mp.workdps(50)
def generate() -> str:
    """Return the text of the table."""
    rows = ["function\tinputs\tstd_devs\tgradient\tstd_dev"]
    for name, fn, points in CASES:
        for point in points:
            x = [mp.mpf(float(v)) for v in point]
            u = [v / 100 for v in x]
            grad = []
            for i in range(len(x)):

                def one(
                    t: Num, i: int = i, x: list = x, fn: Callable[..., Num] = fn
                ) -> Num:
                    y = list(x)
                    y[i] = t
                    return fn(*y)

                grad.append(mp.diff(one, x[i]))
            std = mp.sqrt(mp.fsum((g * s) ** 2 for g, s in zip(grad, u, strict=True)))
            rows.append(
                "\t".join(
                    [
                        name,
                        ",".join(repr(float(v)) for v in x),
                        ",".join(repr(float(v)) for v in u),
                        ",".join(fmt(g) for g in grad),
                        fmt(std),
                    ]
                )
            )
    return "\n".join(rows) + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    text = generate()
    if args.write:
        OUT.parent.mkdir(parents=True, exist_ok=True)
        OUT.write_text(text)
    else:
        print(text, end="")
