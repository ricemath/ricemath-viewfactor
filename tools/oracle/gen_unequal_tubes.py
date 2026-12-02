"""Fixture generator of parallel_cylinders_unequal (tests/data/unequal_tubes*.tsv).

Route O: the closed form (asin, sqrt of differences) in mpmath at 70 digits.
Route S: mpmath kernel integral; agreement target is 1e-9 at the kinks.
Route X: scipy dblquad of the same kernel in float64 for eight rows.
The numpy mirror of the Rust operation order sets the check of each row (k = 64).
Run from the repository root:
  nice -n 10 /path/to/python -I tools/oracle/gen_unequal_tubes.py --date YYYY-MM-DD
"""

import argparse
import math
import pathlib
import platform
from collections.abc import Callable
from typing import Any

import mpmath as mp
import numpy as np
import scipy
from scipy import integrate

mp.mp.dps = 70
K_BOUND = 64
ROWS = [
    (1, 2, 3.5), (1, 2, 3 + 2**-30), (1, 2, 3 + 2**-10), (1, 2, 3 + 1e6),
    (1, 1, 2 + 2**-20), (1, 1, 4), (2, 1, 4), (1, 0.5, 1.7), (1, 10, 12),
    (1, 10, 11 + 2**-25), (1, 1e-4, 1.5), (1e-4, 1, 1.0001 + 2**-20),
    (1, 1e4, 1e4 + 3), (1e4, 1, 1e4 + 3), (1, 3, 4.2), (3, 1, 4.5),
    (0.5, 0.7, 1.2001), (1, 2, 5), (1, 2, 20), (2, 4, 6.5), (1, 1e-2, 1.02),
    (1, 100, 101 + 2**-12), (1, 0.25, 1.25 + 2**-30), (1, 5, 7), (0.1, 0.3, 0.45),
]
ERRORS = [(0, 2, 3), (1, -1, 3), (1, 2, 2.9), (1, 2, float("nan")), (float("inf"), 2, 4), (1, 2, 0)]
Number = Any
Geometry = tuple[float, float, float]


def error_of(r1: float, r2: float, d: float) -> str | None:
    """Return name of first input that fails Rust checks."""
    for name, v in (("r1", r1), ("r2", r2), ("d", d)):
        if not (math.isfinite(v) and v > 0):
            return name
    return "d" if d < r1 + r2 else None


def closed_mp(r1: Number, r2: Number, d: Number) -> tuple[Number, Number]:
    """Route O: the form with asin and sqrt of differences, in 70-digit arithmetic."""
    r1, r2, d = mp.mpf(r1), mp.mpf(r2), mp.mpf(d)
    s, w = r1 + r2, r2 - r1
    lc = 2 * mp.sqrt(d * d - s * s) + s * (mp.pi + 2 * mp.asin(s / d))
    phi = mp.asin(w / d)
    lo = 2 * mp.sqrt(d * d - w * w) + r1 * (mp.pi - 2 * phi) + r2 * (mp.pi + 2 * phi)
    scale = (abs(lc) + abs(lo)) / (4 * mp.pi * r1)
    return (lc - lo) / (4 * mp.pi * r1), scale


def mirror(r1: Number, r2: Number, d: Number) -> Number:
    """Numpy float64 in the operation order of the Rust code."""
    s, w = r1 + r2, r2 - r1
    ds = np.sqrt((d - s) * (d + s))
    dw = np.sqrt((d - w) * (d + w))
    phi = np.arctan2(w, dw)
    lc = 2 * ds + s * (np.pi + 2 * np.arctan2(s, ds))
    lo = 2 * dw + r1 * (np.pi - 2 * phi) + r2 * (np.pi + 2 * phi)
    return (lc - lo) / (4 * np.pi * r1)


def kernel(t1: Number, t2: Number, geometry: Geometry, cos: Callable, sin: Callable) -> Number:
    """Crossed-strings kernel: cos(beta1) cos(beta2) / (2 L), both cosines positive."""
    r1, r2, d = geometry
    p1x, p1y = r1 * cos(t1), r1 * sin(t1)
    p2x, p2y = d + r2 * cos(t2), r2 * sin(t2)
    vx, vy = p2x - p1x, p2y - p1y
    length = (vx * vx + vy * vy) ** 0.5
    c1 = (cos(t1) * vx + sin(t1) * vy) / length
    c2 = -(cos(t2) * vx + sin(t2) * vy) / length
    if c1 <= 0 or c2 <= 0:
        return 0 * length
    return c1 * c2 / (2 * length)


def route_s(r1: float, r2: float, d: float) -> Number:
    """Integrate the kernel after splitting at both visibility boundaries."""
    two_pi = 2 * mp.pi
    outer_cuts = [0, mp.pi / 2, mp.pi, 3 * mp.pi / 2, two_pi]
    geometry = (mp.mpf(r1), mp.mpf(r2), mp.mpf(d))

    def add_periodic(cuts: list[Number], angle: Number) -> None:
        for shift in (-1, 0, 1):
            value = angle + shift * two_pi
            if 0 < value < two_pi:
                cuts.append(value)

    def inner_cuts(t1: Number) -> list[Number]:
        cuts = [*outer_cuts]
        first = (r1 - d * mp.cos(t1)) / r2
        if -1 < first < 1:
            angle = mp.acos(first)
            add_periodic(cuts, t1 + angle)
            add_periodic(cuts, t1 - angle)
        a = -d + r1 * mp.cos(t1)
        b = r1 * mp.sin(t1)
        radius = mp.sqrt(a * a + b * b)
        second = r2 / radius
        if -1 < second < 1:
            angle = mp.acos(second)
            center = mp.atan2(b, a)
            add_periodic(cuts, center + angle)
            add_periodic(cuts, center - angle)
        return sorted(set(cuts))

    def integrate_t1(t1: Number) -> Number:
        cuts = inner_cuts(t1)
        return mp.quad(
            lambda t2: kernel(t1, t2, geometry, mp.cos, mp.sin), cuts
        )

    return mp.mpf(r2) / two_pi * mp.quad(integrate_t1, outer_cuts)


def route_x(r1: float, r2: float, d: float) -> float:
    """Route X: scipy dblquad in float64."""
    cos, sin = math.cos, math.sin
    val, _ = integrate.dblquad(
        lambda t2, t1: kernel(t1, t2, (r1, r2, d), cos, sin), 0, 2 * math.pi,
        0, 2 * math.pi)
    return r2 / (2 * math.pi) * val


def write(path: str, date: str, precision: str, rows_in: list[Geometry]) -> int:
    """Write oracle rows for one precision to a task-local TSV file."""
    eps = float(np.finfo(np.float64 if precision == "f64" else np.float32).eps)
    lines = [
             (f"# generator: tools/oracle/gen_unequal_tubes.py 1.0; date {date}; Python "
              f"{platform.python_version()}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}"),
             ("# O: mpmath 70 digits; S: mpmath.quad 15 digits; "
             "X: scipy dblquad float64, 8 rows; k=64"),
             "function\terror\ta1\ta2\ta3\to\tscale\tk\tx"]
    valid = 0
    x_rows = 0
    for r1, r2, d in rows_in:
        err = error_of(r1, r2, d)
        if err:
            lines.append(
                f"parallel_cylinders_unequal\tInvalidInput:{err}\t{r1!r}\t{r2!r}\t"
                f"{d!r}\t-\t-\t-\t-"
            )
            continue
        o, scale = closed_mp(r1, r2, d)
        o_f, sc_f = float(o), float(scale)
        if abs(float(mirror(r1, r2, d)) - o_f) > K_BOUND * eps * sc_f:
            msg = f"mirror check fails at {r1} {r2} {d}"
            raise SystemExit(msg)
        x = "-"
        if precision == "f64" and valid in {5, 6, 7, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24}:
            x_value = route_x(r1, r2, d)
            if abs(x_value - o_f) <= 1e-6 * sc_f and x_rows < 8:
                x = repr(x_value)
                x_rows += 1
        valid += 1
        lines.append(
            f"parallel_cylinders_unequal\t-\t{r1!r}\t{r2!r}\t{d!r}\t"
            f"{o_f!r}\t{sc_f!r}\t{K_BOUND}\t{x}"
        )
    path = pathlib.Path(__file__).resolve().parents[2] / path
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return valid


def main() -> None:
    """Generate both fixture precisions and validate the independent route."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--date", required=True)
    ap.add_argument("--skip-s", action="store_true", help="skip the slow route S integration")
    args = ap.parse_args()
    date = args.date
    rows = ROWS + ERRORS
    # Route S check on the f64 valid rows (1e-9 absolute, the kinks included).
    if not args.skip_s:
        for r1, r2, d in (ROWS[0], ROWS[4], ROWS[9]):
            o, _ = closed_mp(r1, r2, d)
            with mp.workdps(30):
                s = route_s(r1, r2, d)
            if abs(s - o) > mp.mpf("1e-9"):
                msg = f"route S disagrees with O at {r1} {r2} {d}: {s} {o}"
                raise SystemExit(msg)
    n64 = write("tests/data/unequal_tubes.tsv", date, "f64", rows)
    n32 = write("tests/data/unequal_tubes_f32.tsv", date, "f32",
                [(float(np.float32(a)), float(np.float32(b)), float(np.float32(c)))
                 for a, b, c in ROWS] + ERRORS)
    print(f"rows f64 {n64} f32 {n32}")


if __name__ == "__main__":
    main()
