"""Generate perpendicular offset fixtures; run with --date YYYY-MM-DD (offline packages)."""

import argparse
import itertools
import math
import pathlib
import platform
from collections.abc import Callable
from importlib import import_module

import numpy as np

# Oracle packages are needed only when regenerating, not by the offline gate.
mp = import_module("mpmath")
scipy = import_module("scipy")
quad = import_module("scipy.integrate").quad
Num = float | mp.mpf | np.float32 | np.float64
Op = Callable[[Num], Num]
Ops = tuple[Callable[[Num, Num], Num], Op, Op]

ROOT = pathlib.Path(__file__).resolve().parents[2]
NAME = "perpendicular_rectangles_offset"
CORNERS = list(itertools.product(range(2), repeat=4))


def primitive(x: Num, z: Num, d: Num, ops: Ops) -> Num:
    """Evaluate the corner primitive, including both zero limits."""
    hypot, log, atan = ops
    r = hypot(x, z)
    q = r * r + d * d
    if q == 0:
        return q
    angle = r * d * atan(d / r) if r != 0 else q * 0
    return (d * d - r * r) * log(q) / 4 + angle


def corner_sum(a: list[Num], ops: Ops, pi: Num) -> tuple[Num, Num]:
    """Return the normalized sum and absolute-term scale in the supplied arithmetic."""
    x0, x1, y0, y1, z0, z1, v0, v1 = a
    s = max(x1, z1, y1 - y0, v1 - v0, abs(v1 - y0), abs(v0 - y1))
    terms = []
    for i, j, k, m in CORNERS:
        x = (x0, x1)[i] / s
        z = (z0, z1)[k] / s
        d = ((v0, v1)[m] - (y0, y1)[j]) / s
        terms.append((-1 if (i + j + k + m) % 2 else 1) * primitive(x, z, d, ops))
    area = ((x1 - x0) / s) * ((y1 - y0) / s)
    return sum(terms) / (2 * pi * area), sum(map(abs, terms)) / (2 * pi * area)


def integral(a: list[Num], integrate: Callable[[Op, Num, Num], Num], log: Op, pi: Num) -> Num:
    """Integrate x/z analytically and y/v by overlap convolution of the defining integral."""
    x0, x1, y0, y1, z0, z1, v0, v1 = a
    knots = sorted({v0 - y1, v0 - y0, v1 - y1, v1 - y0, a[0] * 0})

    def integrand(d: Num) -> Num:
        weight = max(0, min(y1, v1 - d) - max(y0, v0 - d))
        if weight == 0 or (d == x0 == z0 == 0):
            return d * 0
        logs = sum((-1 if (i + k) % 2 else 1) * log(x * x + z * z + d * d)
                   for i, x in enumerate((x0, x1)) for k, z in enumerate((z0, z1)))
        return -weight * logs / (4 * pi * (x1 - x0) * (y1 - y0))

    return sum(integrate(integrand, lo, hi) for lo, hi in itertools.pairwise(knots))


def invalid(a: list[Num]) -> str:
    """Apply coordinate, ordering and sign checks in the public contract order."""
    for start, name in ((0, "r1"), (4, "r2")):
        x0, x1, y0, y1 = a[start:start + 4]
        if not all(map(math.isfinite, (x0, x1, y0, y1))) or x0 >= x1 or y0 >= y1:
            return f"InvalidInput:{name}"
    for start, name in ((0, "r1"), (4, "r2")):
        if a[start] < 0:
            return f"InvalidInput:{name}"
    return "-"


def generate(date: str) -> None:
    """Write both files, with rounded f32 inputs and mirror-derived per-type bounds."""
    base = [0., 1., 0., 1., 0., 1., 0., 1.]
    grid = [base, [0., 2., 0., 3., 0., .5, 0., 3.],
            [.2, 1., -1., 1., .3, 2., -.5, 2.],
            [1., 2., 0., 1., 2., 3., 2., 3.],
            [0., 1., 0., 1., .5, 2., 0., 1.],
            [.5, 1., -2., -1., 0., 1., -1.5, -.5],
            [0., 1., 0., 1., 0., 2., 1., 2.],
            [.1, 2., 0., 3., .2, 1., 1., 2.]]
    grid += [[v * s for v in row] for s in (1e-8, 1e8) for row in grid[:4]]
    grid += [[0., 1., 0., 1., 0., 1., gap, gap + 1.] for gap in (-3., -.5, .5, 3., 1e6)]
    grid += [[0., w, 0., 1., 0., h, 0., 1.] for w, h in ((1e-8, 1.), (1., 1e-8),
             (1e8, 1.), (1., 1e8), (1e-6, 1e-6))]
    grid += [[0., 1e-30, 0., 1e-30, 0., 1e30, 0., 1e30],
             [0., 1e-200, 0., 1e-200, 0., 1e200, 0., 1e200]]
    grid += [[*base[:i], bad, *base[i + 1:]] for i, bad in enumerate((math.nan, math.inf) * 4)]
    grid += [[*base[:i], bad, *base[i + 1:]] for i, bad in ((0, -1.), (4, -1.),
             (1, 0.), (7, 0.))]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows, worst, s_errors = [], 0., []
        with np.errstate(all="ignore"):
            for index, row in enumerate(grid):
                a = list(map(dtype, row))
                error = invalid(a)
                values = ["-"] * 5
                if error == "-":
                    mirror, _ = corner_sum(a, (np.hypot, np.log, np.arctan), dtype(np.pi))
                    if not np.isfinite(mirror):
                        error = "NoValue"
                    else:
                        with mp.workdps(70):
                            ma = [mp.mpf(float(v)) for v in a]
                            o, scale = corner_sum(ma, (mp.hypot, mp.log, mp.atan), mp.pi)
                            worst = max(worst, float(abs(mp.mpf(float(mirror)) - o)
                                                    / (mp.mpf(float(np.finfo(dtype).eps)) * scale)))
                            values = [repr(float(o)), mp.nstr(o, 30), repr(float(scale)), "K", "-"]
                        for route in ("S", "X") if index < 8 else ():
                            if route == "X" and dtype == np.float32:
                                continue
                            with mp.workdps(30):
                                use_mp = route == "S"
                                integrate = (lambda f, lo, hi: mp.quad(f, [lo, hi])) if use_mp else (
                                    lambda f, lo, hi: quad(f, lo, hi, epsabs=1e-12)[0])
                                value = integral(ma if use_mp else list(map(float, a)), integrate,
                                                 mp.log if use_mp else math.log,
                                                 mp.pi if use_mp else math.pi)
                                delta = abs(value - o) / (abs(o) if use_mp else scale)
                                if delta > (mp.mpf("1e-20") if use_mp else 1e-6):
                                    msg = f"route {route} disagreement {index}: {delta}"
                                    raise ValueError(msg)
                                if use_mp:
                                    s_errors.append(float(delta))
                                else:
                                    values[-1] = repr(value)
                rows.append("\t".join([NAME, *(repr(float(v)) for v in a), "-", error, *values]))
        k = 2 ** math.ceil(math.log2(max(16., 4 * worst)))
        header = [("# generator: tools/oracle/gen_perp_offset.py 1.0; "
                   f"python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                   f"scipy {scipy.__version__}; date {date}"),
                  "# O: 70-digit mpmath; f32 inputs rounded first; o nearest f64; o_dec 30 digits.",
                  ("# S: defining integral, mpmath.quad 30 digits, eight rows per type; "
                  f"maximum relative error {max(s_errors):.3g}."),
                  ("# O bound: abs(y-o)<=k*eps*scale; eps=2^-52 or 2^-23; "
                   "scale=sum(abs(H))/(2*pi*A1)."),
                  (f"# k={k}: power of two >= max(16,4*worst numpy mirror error); "
                   f"worst={worst:.6g} eps*scale."),
                  "# X: scipy quadrature, first eight f64 rows; abs(y-x)<=k*eps*scale+abs(x-o).",
                  "# Error names checked; NoValue for nonfinite arithmetic; - means absent.",
                  "\t".join(["function", *(f"a{i}" for i in range(1, 10)),
                             "error", "o", "o_dec", "scale", "k", "x"])]
        path = ROOT / "tests" / "data" / f"perp_offset{suffix}.tsv"
        path.parent.mkdir(exist_ok=True)
        path.write_text("\n".join(header + [r.replace("\tK\t", f"\t{k}\t") for r in rows]) + "\n")
        print(f"{path.name}: {len(rows)} rows, k={k}, route S passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
