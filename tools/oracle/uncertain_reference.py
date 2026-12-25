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
import operator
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
common_edge = run_path(str(Path(__file__).with_name("formulas.py")))["o_strips_common_edge"]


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


def sgn(v: Num) -> Num:
    """Sign, with 1 at zero (the corner function is odd and smooth, so its value at 0 is 0)."""
    return -1 if v < 0 else 1


def el_par(a: Num, b: Num, c: Num) -> Num:
    """Differential element to the parallel rectangle at a corner (a, b) at height c."""
    x, y = a / c, b / c
    sx, sy = mp.sqrt(1 + x * x), mp.sqrt(1 + y * y)
    return (x / sx * mp.atan(y / sx) + y / sy * mp.atan(x / sy)) / (2 * mp.pi)


def el_perp(a: Num, b: Num, c: Num) -> Num:
    """Differential element to the perpendicular rectangle at a corner (a, b), distance c."""
    x, y = a / c, b / c
    s = mp.sqrt(1 + y * y)
    u = s - 1
    return (mp.atan(x * u / (s + x * x)) + mp.atan(x / s) * u / s) / (2 * mp.pi)


def el_par_off(x0: Num, x1: Num, y0: Num, y1: Num, c: Num) -> Num:
    """Signed sum of the parallel corners."""

    def k(a: Num, b: Num) -> Num:
        return sgn(a) * sgn(b) * el_par(abs(a), abs(b), c)

    return k(x1, y1) - k(x0, y1) - k(x1, y0) + k(x0, y0)


def el_perp_off(d: Num, y0: Num, y1: Num, z0: Num, z1: Num) -> Num:
    """Signed sum of the perpendicular corners."""

    def k(a: Num, b: Num) -> Num:
        return sgn(a) * el_perp(abs(a), b, d)

    return k(y1, z1) - k(y0, z1) - k(y1, z0) + k(y0, z0)


def disk_off(r: Num, h: Num, e: Num) -> Num:
    """Element to a parallel disk with offset e: (1 - (h^2 + e^2 - r^2) / s) / 2."""
    s = mp.sqrt((h * h + (r - e) ** 2) * (h * h + (r + e) ** 2))
    return (1 - (h * h + e * e - r * r) / s) / 2


def par_rect(a: Num, b: Num, c: Num) -> Num:
    """Equal opposed rectangles, catalogue form."""
    x, y = a / c, b / c
    sx, sy = mp.sqrt(1 + x * x), mp.sqrt(1 + y * y)
    bracket = (
        mp.log(mp.sqrt((1 + x * x) * (1 + y * y) / (1 + x * x + y * y)))
        + x * sy * mp.atan(x / sy)
        + y * sx * mp.atan(y / sx)
        - x * mp.atan(x)
        - y * mp.atan(y)
    )
    return 2 / (mp.pi * x * y) * bracket


def perp_rect(w: Num, h: Num, ell: Num) -> Num:
    """Rectangles with a common edge, catalogue form."""
    x, y = w / ell, h / ell
    r = mp.sqrt(x * x + y * y)
    a = (1 + x * x) * (1 + y * y) / (1 + x * x + y * y)
    b = x * x * (1 + x * x + y * y) / ((1 + x * x) * r * r)
    c = y * y * (1 + x * x + y * y) / ((1 + y * y) * r * r)
    bracket = (
        x * mp.atan(1 / x)
        + y * mp.atan(1 / y)
        - r * mp.atan(1 / r)
        + (mp.log(a) + x * x * mp.log(b) + y * y * mp.log(c)) / 4
    )
    return bracket / (mp.pi * x)


def par_off(*v: Num) -> Num:
    """Parallel rectangles, catalogue sum over the 16 corners; inputs r1 (x0 x1 y0 y1), r2, z."""
    z = v[8]

    def g(x: Num, y: Num) -> Num:
        sy, sx = mp.sqrt(y * y + z * z), mp.sqrt(x * x + z * z)
        return (
            x * sy * mp.atan(x / sy)
            + y * sx * mp.atan(y / sx)
            - z * z / 2 * mp.log(x * x + y * y + z * z)
        )

    total = 0
    for i, xi in enumerate(v[0:2]):
        for j, yj in enumerate(v[2:4]):
            for k, uk in enumerate(v[4:6]):
                for m, vm in enumerate(v[6:8]):
                    total += (-1) ** (i + j + k + m) * g(uk - xi, vm - yj)
    return total / (2 * mp.pi) / ((v[1] - v[0]) * (v[3] - v[2]))


def perp_off(*v: Num) -> Num:
    """Perpendicular rectangles, 16-corner sum of the corner primitive; r1 (x0 x1 y0 y1), r2."""

    def h(x: Num, z: Num, d: Num) -> Num:
        r = mp.sqrt(x * x + z * z)
        q = r * r + d * d
        if q == 0:
            return Num(0)
        return (d * d - r * r) / 4 * mp.log(q) + (r * d * mp.atan(d / r) if r else 0)

    total = 0
    for i, xi in enumerate(v[0:2]):
        for j, yj in enumerate(v[2:4]):
            for k, zk in enumerate(v[4:6]):
                for m, vm in enumerate(v[6:8]):
                    total += (-1) ** (i + j + k + m) * h(xi, zk, vm - yj)
    return total / (2 * mp.pi) / ((v[1] - v[0]) * (v[3] - v[2]))


def rerad(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num) -> Num:
    """Gray exchange with one re-radiating surface (space conductance, normalized by a1)."""
    f21 = f12 * a1 / a2
    space = f12 + 1 / (1 / (1 - f12) + a1 / (a2 * (1 - f21)))
    return 1 / ((1 - e1) / e1 + 1 / space + (1 - e2) / e2 * a1 / a2)


def two_surf(e1: Num, e2: Num, a1: Num, a2: Num, f12: Num) -> Num:
    """Gray exchange of two surfaces."""
    return 1 / ((1 - e1) / e1 + 1 / f12 + (1 - e2) / e2 * a1 / a2)


def lateral(r1: Num, r2: Num, h: Num) -> Num:
    """Frustum lateral to lateral, summation rule."""
    e1, _ = frustum(r1, r2, h)
    e2, _ = frustum(r2, r1, h)
    area = (r1 + r2) * mp.sqrt(h * h + (r1 - r2) ** 2)
    return 1 - (r1 * r1 * e1 + r2 * r2 * e2) / area


# name, function, points
def corner_s(a: Num, b: Num, h: Num) -> Num:
    """Sphere to a rectangle corner: solid angle over 4 pi."""
    return mp.atan(a * b / (h * mp.sqrt(h * h + a * a + b * b))) / (4 * mp.pi)


def sph_off(x0: Num, x1: Num, y0: Num, y1: Num, h: Num) -> Num:
    """Sphere to an offset rectangle: signed sum of corner terms."""
    return (
        corner_s(x1, y1, h)
        - corner_s(x0, y1, h)
        - corner_s(x1, y0, h)
        + corner_s(x0, y0, h)
    )


def strips_off(w1: Num, w2: Num, s: Num, h: Num) -> Num:
    """Hottel crossed strings for two parallel offset strips."""

    def dist(a: Num, b: Num) -> Num:
        return mp.sqrt((a - b) ** 2 + h * h)

    a0, a1, b0, b1 = 0, w1, s, s + w2
    return ((dist(a0, b1) + dist(a1, b0)) - (dist(a0, b0) + dist(a1, b1))) / (2 * w1)


def tube_row(d: Num, s: Num) -> Num:
    """Howell: a plane to a row of tubes."""
    x = d / s
    return 1 - mp.sqrt(1 - x * x) + x * mp.atan(mp.sqrt(s * s - d * d) / d)


def cyl_unequal(r1: Num, r2: Num, d: Num) -> Num:
    """Hottel belt lengths, crossed minus open, over twice the belt of cylinder 1."""
    s = r1 + r2
    w = r2 - r1
    crossed = 2 * mp.sqrt(d * d - s * s) + s * (mp.pi + 2 * mp.asin(s / d))
    opened = (
        2 * mp.sqrt(d * d - w * w)
        + r1 * (mp.pi - 2 * mp.asin(w / d))
        + r2 * (mp.pi + 2 * mp.asin(w / d))
    )
    return (crossed - opened) / (4 * mp.pi * r1)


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
    ("frustum_lateral_to_lateral", lateral, [[1, 2, 1.5], [2, 0.5, 3]]),
    ("element_to_parallel_rectangle", el_par, [[1, 2, 1.5], [0.4, 3, 0.7]]),
    ("element_to_perpendicular_rectangle", el_perp, [[1, 2, 1.5], [0.4, 3, 0.7]]),
    (
        "element_to_coaxial_disk",
        lambda r, h: r * r / (r * r + h * h),
        [[1, 1.5], [3, 0.4]],
    ),
    ("element_to_sphere", lambda r, d: (r / d) ** 2, [[1, 2.5], [0.4, 0.9]]),
    (
        "element_to_parallel_rectangle_offset",
        el_par_off,
        [[-1, 2, -0.5, 1.5, 1.2], [0.5, 2, 1, 3, 0.8], [0, 1, -1, 0, 1]],
    ),
    (
        "element_to_perpendicular_rectangle_offset",
        el_perp_off,
        [[1, -1, 2, 0.5, 1.5], [0.7, 0.5, 2, 0, 1]],
    ),
    (
        "element_to_parallel_disk_offset",
        disk_off,
        [[1, 1.5, 0.5], [1, 0.5, 2], [1, 1, 0.7]],
    ),
    (
        "element_to_parallel_annulus_offset",
        lambda ri, ro, h, e: disk_off(ro, h, e) - disk_off(ri, h, e),
        [[0.5, 1, 1.5, 0.5], [0.4, 1, 0.5, 2]],
    ),
    ("parallel_rectangles", par_rect, [[1, 2, 1.5], [0.4, 3, 0.7]]),
    ("perpendicular_rectangles", perp_rect, [[1, 2, 1.5], [0.4, 3, 0.7]]),
    (
        "parallel_rectangles_offset",
        par_off,
        [[0, 1, 0, 1, 0.5, 1.5, -0.5, 1, 1], [-1, 1, 0, 2, 0.5, 2, 0.5, 1.5, 1.3]],
    ),
    (
        "perpendicular_rectangles_offset",
        perp_off,
        [
            [0.5, 1.5, 0, 1, 0.25, 1, -0.5, 1.5],
            [0.3, 1, 0, 1, 0.2, 1, 0, 1],
            [0.2, 0.9, -1, 0.5, 0.6, 2, 0.1, 1.2],
        ],
    ),
    ("reciprocity", lambda f, a, b: f * a / b, [[0.3, 1, 2], [0.5, 2, 3]]),
    ("two_surface_exchange", two_surf, [[0.8, 0.6, 1, 2, 0.4], [0.5, 0.9, 2, 3, 0.7]]),
    ("reradiating_exchange", rerad, [[0.8, 0.6, 1, 2, 0.4], [0.5, 0.9, 2, 3, 0.7]]),
    (
        "shielded_plates_exchange",
        lambda e1, e2, es: 1 / (1 / e1 + 1 / e2 - 1 + 2 * (2 / es - 1)),
        [[0.8, 0.6, 0.3], [0.5, 0.9, 0.7]],
    ),
    (
        "sphere_to_coaxial_disk",
        lambda r, h: (1 - h / mp.sqrt(h * h + r * r)) / 2,
        [[1, 1.5], [3, 0.4]],
    ),
    ("sphere_to_rectangle_corner", corner_s, [[1, 2, 1.5], [0.4, 3, 0.7]]),
    ("concentric_spheres", lambda ri, ro: (ri / ro) ** 2, [[1, 2], [0.4, 0.9]]),
    (
        "sphere_to_parallel_rectangle_offset",
        sph_off,
        [[-1, 2, -0.5, 1.5, 1.2], [0.5, 2, 1, 3, 0.8]],
    ),
    (
        "sphere_to_coaxial_annulus",
        lambda ri, ro, h: (
            (h / mp.sqrt(h * h + ri * ri) - h / mp.sqrt(h * h + ro * ro)) / 2
        ),
        [[0.5, 1, 1.5], [0.25, 2, 0.5]],
    ),
    (
        "crossed_strings",
        lambda c, u, w: (c - u) / (2 * w),
        [[3, 2, 1], [2.5, 1.5, 0.9]],
    ),
    (
        "parallel_strips",
        lambda w, h: (mp.sqrt(h * h + w * w) - h) / w,
        [[1, 1.5], [3, 0.4]],
    ),
    ("strips_common_edge", common_edge, [[1, 2, 1], [0.5, 0.75, 2.5]]),
    ("parallel_strips_offset", strips_off, [[1, 2, 0.5, 1.5], [0.7, 0.4, -1, 2]]),
    (
        "parallel_cylinders",
        lambda r, d: (
            (mp.sqrt((d / (2 * r)) ** 2 - 1) + mp.asin(2 * r / d) - d / (2 * r)) / mp.pi
        ),
        [[1, 3], [0.5, 4]],
    ),
    ("concentric_cylinders", operator.truediv, [[1, 2], [0.4, 0.9]]),
    ("plane_to_tube_row", tube_row, [[1, 2.5], [0.3, 0.8]]),
    (
        "strip_to_cylinder",
        lambda r, b1, b2, c: r / (b2 - b1) * (mp.atan(b2 / c) - mp.atan(b1 / c)),
        [[1, -1, 2, 3], [0.5, 0.25, 1.5, 2]],
    ),
    ("parallel_cylinders_unequal", cyl_unequal, [[1, 2, 4], [0.5, 1.5, 3]]),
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
            x = [mp.mpf(v) for v in point]
            u = [abs(v) / 100 for v in x]
            grad = []
            for i in range(len(x)):

                def one(
                    t: Num, i: int = i, x: list = x, fn: Callable[..., Num] = fn
                ) -> Num:
                    y = x.copy()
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
