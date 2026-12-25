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


def rect_xy(box: tuple[Num, Num, Num, Num], z: Num, *, up: bool) -> list[list[Num]]:
    """Return a rectangle (x0, x1, y0, y1) in a plane z = const, front up (counterclockwise)."""
    x0, x1, y0, y1 = box
    pts = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]]
    return pts if up else pts[::-1]


def sub(p: list[Num], q: list[Num]) -> list[Num]:
    """Return p - q."""
    return [p[i] - q[i] for i in range(3)]


def dot(p: list[Num], q: list[Num]) -> Num:
    """Return p . q."""
    return sum(p[i] * q[i] for i in range(3))


def segment_log(p0: list[Num], da: list[Num], q0: list[Num], db: list[Num]) -> Num:
    """Return the nested quad of ln r over two segments p0 + u da and q0 + v db."""

    def f(u: Num, v: Num) -> Num:
        d = [p0[k] + u * da[k] - q0[k] - v * db[k] for k in range(3)]
        return mp.log(dot(d, d)) / 2

    return mp.quad(f, [0, 1], [0, 1])


def contour_s(a: list[list[Num]], b: list[list[Num]]) -> Num:
    """Route S: F_ab = 1/(2 pi A) sum of the double line integrals of ln(r) e_i.e_j (nested quad)."""
    n = len(a)
    area_vec = [mp.mpf(0)] * 3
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
            # (e_i . e_j) ds dt = (da . db) du dv with s = u |da|, t = v |db|
            total += dot(da, db) * segment_log(a[i], da, b[j], db)
    return total / (2 * mp.pi * area)


def rotate(points: list[list[Num]], shift: list[Num]) -> list[list[Num]]:
    """Return the points turned about three axes and moved (the same motion for both polygons)."""
    ax, ay, az = mp.mpf("0.7"), mp.mpf("-0.4"), mp.mpf("1.1")
    out = []
    for x0, y0, z0 in points:
        y1, z1 = y0 * mp.cos(ax) - z0 * mp.sin(ax), y0 * mp.sin(ax) + z0 * mp.cos(ax)
        x2, z2 = x0 * mp.cos(ay) + z1 * mp.sin(ay), -x0 * mp.sin(ay) + z1 * mp.cos(ay)
        x3, y3 = x2 * mp.cos(az) - y1 * mp.sin(az), x2 * mp.sin(az) + y1 * mp.cos(az)
        out.append([x3 + shift[0], y3 + shift[1], z2 + shift[2]])
    return out


def regular(n: int, r: Num, z: Num, *, up: bool) -> list[list[Num]]:
    """Return a regular n-gon of circumradius r about the z axis."""
    pts = [[r * mp.cos(2 * mp.pi * k / n), r * mp.sin(2 * mp.pi * k / n), z] for k in range(n)]
    return pts if up else pts[::-1]


def rows() -> list[str]:
    """Return the fixture rows: function, case, tolerance, polygon a, polygon b, F_ab."""
    out = []

    def add(case: str, tol: str, a: list[list[Num]], b: list[list[Num]], v: Num) -> None:
        cols = ["polygon_view_factor", case, tol, poly(a), poly(b)]
        out.append("\t".join([*cols, repr(float(v)), mp.nstr(v, 30)]))

    zero, one, two = mp.mpf(0), mp.mpf(1), mp.mpf(2)
    exact = "1e-12"
    with mp.workdps(40):
        for dims in ((1, 1, 1), (2, 1, 0.5), (1, 3, 2), (0.25, 0.5, 4)):
            w, h, c = (mp.mpf(t) for t in dims)
            v = FORMULAS["o_parallel_rectangles"](w, h, c)
            low, high = (
                rect_xy((zero, w, zero, h), zero, up=True),
                rect_xy((zero, w, zero, h), c, up=False),
            )
            add("parallel", exact, low, high, v)
            move = [3, -2, 5]
            add("parallel_rotated", exact, rotate(low, move), rotate(high, move), v)
        for dims in ((1, 1, 1), (2, 1, 1), (0.5, 3, 2)):
            w, h, el = (mp.mpf(t) for t in dims)
            a = rect_xy((zero, w, zero, el), zero, up=True)
            b = [[0, 0, 0], [0, el, 0], [0, el, h], [0, 0, h]]
            v = FORMULAS["o_perpendicular_rectangles"](w, h, el)
            add("perpendicular", exact, a, b, v)
            # b reaches below the plane of a, a reaches behind the plane of b: both are cut.
            add("cut_b", exact, a, [[0, 0, -one], [0, el, -one], [0, el, h], [0, 0, h]], v)
            add("cut_a", exact, rect_xy((-one, w, zero, el), zero, up=True), b, v * w / (w + one))
        for off in ((0.5, 0.25), (-1.0, 0.75)):
            ox, oy = mp.mpf(off[0]), mp.mpf(off[1])
            r1 = (zero, one, zero, two)
            r2 = (ox, ox + two, oy, oy + one)
            v = FORMULAS["corner_sum"](r1, r2, one)[0]
            add("parallel_offset", exact, rect_xy(r1, zero, up=True), rect_xy(r2, one, up=False), v)
        for h in (1, 2):
            v = FORMULAS["o_coaxial_disks"](one, one, mp.mpf(h))
            add(
                "disk64",
                "2e-3",
                regular(64, one, zero, up=True),
                regular(64, one, mp.mpf(h), up=False),
                v,
            )
        with mp.workdps(15):
            sq = rect_xy((zero, one, zero, one), zero, up=True)
            tri = [
                [mp.mpf(t) for t in p]
                for p in (("0.2", "0.1", "1.3"), ("1.4", "0.3", "0.9"), ("0.6", "1.2", "1.8"))
            ]
            turn = (tri[1][0] - tri[0][0]) * (tri[2][1] - tri[0][1]) - (tri[1][1] - tri[0][1]) * (
                tri[2][0] - tri[0][0]
            )
            if turn > 0:
                tri = tri[::-1]  # the front of b faces down towards a
            add("skew_triangle", exact, sq, tri, contour_s(sq, tri))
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
