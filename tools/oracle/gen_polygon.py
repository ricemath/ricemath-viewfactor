"""Generate polygon view-factor references with mpmath; never call the Rust implementation.

Each row has two polygons (corner points x y z, flattened) and F_ab. The values come from the
closed forms of tools/oracle/formulas.py (rectangles, disks), from the corner-function sum, and
from route S: a nested mpmath integral of the contour form (no closed form of the inner integral).
"""

import argparse
import pathlib
import platform
import runpy
from importlib import import_module
from typing import Any as _Any

Num = _Any
mp = import_module("mpmath")
HERE = pathlib.Path(__file__).resolve().parent
FORMULAS = runpy.run_path(str(HERE / "formulas.py"))


def poly(points: list[list[Num]]) -> str:
    """Return the flattened corner list."""
    return " ".join(mp.nstr(c, 30) for p in points for c in p)


def rect_xy(x0: Num, x1: Num, y0: Num, y1: Num, z: Num, up: bool) -> list[list[Num]]:
    """Return a rectangle in a plane z = const, front up (counterclockwise from +z) or down."""
    pts = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]
    return pts if up else pts[::-1]


def contour_s(a: list[list[Num]], b: list[list[Num]]) -> Num:
    """Route S: F_ab = 1/(2 pi A) sum of the double line integrals of ln(r) e_i.e_j (nested quad)."""

    def sub(p: list[Num], q: list[Num]) -> list[Num]:
        return [p[i] - q[i] for i in range(3)]

    def dot(p: list[Num], q: list[Num]) -> Num:
        return sum(p[i] * q[i] for i in range(3))

    n = len(a)
    area_vec = [0, 0, 0]
    for i in range(n):
        p, q = sub(a[i], a[0]), sub(a[(i + 1) % n], a[0])
        c = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
        area_vec = [area_vec[k] + c[k] for k in range(3)]
    area = mp.sqrt(dot(area_vec, area_vec)) / 2
    total = mp.mpf(0)
    for i in range(n):
        da = sub(a[(i + 1) % n], a[i])
        for j in range(len(b)):
            db = sub(b[(j + 1) % len(b)], b[j])
            w = dot(da, db)  # (e_i.e_j) ds dt = (da.db) du dv with s = u |da|, t = v |db|

            def f(u: Num, v: Num, i: int = i, j: int = j, da: list[Num] = da, db: list[Num] = db) -> Num:
                p = [a[i][k] + u * da[k] for k in range(3)]
                q = [b[j][k] + v * db[k] for k in range(3)]
                d = sub(p, q)
                return mp.log(dot(d, d)) / 2

            total += w * mp.quad(f, [0, 1], [0, 1])
    return total / (2 * mp.pi * area)


def rotate(points: list[list[Num]], shift: list[Num]) -> list[list[Num]]:
    """Return the points turned about three axes and moved (the same rotation for both polygons)."""
    ax, ay, az = mp.mpf("0.7"), mp.mpf("-0.4"), mp.mpf("1.1")
    out = []
    for x, y, z in points:
        y, z = y * mp.cos(ax) - z * mp.sin(ax), y * mp.sin(ax) + z * mp.cos(ax)
        x, z = x * mp.cos(ay) + z * mp.sin(ay), -x * mp.sin(ay) + z * mp.cos(ay)
        x, y = x * mp.cos(az) - y * mp.sin(az), x * mp.sin(az) + y * mp.cos(az)
        out.append([x + shift[0], y + shift[1], z + shift[2]])
    return out


def regular(n: int, r: Num, z: Num, up: bool) -> list[list[Num]]:
    """Return a regular n-gon of circumradius r about the z axis."""
    pts = [[r * mp.cos(2 * mp.pi * k / n), r * mp.sin(2 * mp.pi * k / n), z] for k in range(n)]
    return pts if up else pts[::-1]


def rows() -> list[str]:
    """Return the fixture rows: case, tolerance, polygon a, polygon b, F_ab."""
    out = []

    def add(case: str, tol: str, a: list[list[Num]], b: list[list[Num]], v: Num) -> None:
        out.append("\t".join(["polygon_view_factor", case, tol, poly(a), poly(b), repr(float(v)), mp.nstr(v, 30)]))

    one, two, half = mp.mpf(1), mp.mpf(2), mp.mpf("0.5")
    with mp.workdps(40):
        for w, h, c in ((1, 1, 1), (2, 1, 0.5), (1, 3, 2), (0.25, 0.5, 4)):
            w, h, c = mp.mpf(w), mp.mpf(h), mp.mpf(c)
            v = FORMULAS["o_parallel_rectangles"](w, h, c)
            add("parallel", "1e-12", rect_xy(0, w, 0, h, 0, True), rect_xy(0, w, 0, h, c, False), v)
            add("parallel_rotated", "1e-12", rotate(rect_xy(0, w, 0, h, 0, True), [3, -2, 5]),
                rotate(rect_xy(0, w, 0, h, c, False), [3, -2, 5]), v)
        for w, h, el in ((1, 1, 1), (2, 1, 1), (0.5, 3, 2)):
            w, h, el = mp.mpf(w), mp.mpf(h), mp.mpf(el)
            a = rect_xy(0, w, 0, el, 0, True)
            b = [[0, 0, 0], [0, el, 0], [0, el, h], [0, 0, h]]
            v = FORMULAS["o_perpendicular_rectangles"](w, h, el)
            add("perpendicular", "1e-12", a, b, v)
            # b reaches below the plane of a, a reaches behind the plane of b: both are cut.
            b_low = [[0, 0, -one], [0, el, -one], [0, el, h], [0, 0, h]]
            add("cut_b", "1e-12", a, b_low, v)
            a_back = rect_xy(-one, w, 0, el, 0, True)
            add("cut_a", "1e-12", a_back, b, v * w / (w + one))
        for off in ((0.5, 0.25), (-1.0, 0.75)):
            ox, oy = mp.mpf(off[0]), mp.mpf(off[1])
            r1 = (mp.mpf(0), one, mp.mpf(0), two)
            r2 = (ox, ox + two, oy, oy + one)
            v = FORMULAS["corner_sum"](r1, r2, one)[0]
            add("parallel_offset", "1e-12", rect_xy(*r1, 0, True), rect_xy(*r2, one, False), v)
        for n, r, h in ((64, 1, 1), (64, 1, 2)):
            v = FORMULAS["o_coaxial_disks"](mp.mpf(r), mp.mpf(r), mp.mpf(h))
            add("disk64", "2e-3", regular(n, mp.mpf(r), 0, True), regular(n, mp.mpf(r), mp.mpf(h), False), v)
        with mp.workdps(15):
            sq = rect_xy(0, one, 0, one, 0, True)
            tri = [[mp.mpf("0.2"), mp.mpf("0.1"), mp.mpf("1.3")], [mp.mpf("1.4"), mp.mpf("0.3"), mp.mpf("0.9")],
                   [mp.mpf("0.6"), mp.mpf("1.2"), mp.mpf("1.8")]]
            if (lambda p, q, r: ((q[0]-p[0])*(r[1]-p[1]) - (q[1]-p[1])*(r[0]-p[0])))(*tri) > 0:
                tri = tri[::-1]  # the front of b faces down towards a
            add("skew_triangle", "1e-12", sq, tri, contour_s(sq, tri))
    return out


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    stamp = f"date {date}; Python {platform.python_version()}; mpmath {mp.__version__}"
    header = [
        "# generator: tools/oracle/gen_fixtures.py 1.0 (polygon, by gen_polygon.py); " + stamp,
        "# O: closed forms of formulas.py at 40 digits; S: nested mpmath integral of the contour form",
        "function\tcase\ttol\tpoly_a\tpoly_b\tf_ab\tf_ab_dec",
    ]
    pathlib.Path("tests/fixtures/polygon.tsv").write_text(
        "\n".join(header + rows()) + "\n", encoding="utf-8"
    )
