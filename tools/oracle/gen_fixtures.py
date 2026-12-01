"""Write the fixtures of ricemath-viewfactor and their MANIFEST.

Run from the repository root with a Python that has mpmath, numpy and scipy (about 1 minute):

    nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has one (or a value where the oracle has none), or when a row
cannot be computed.

`--density K --out DIR` (K > 1) writes the two value files with denser grids to DIR instead; it
writes no MANIFEST and does not touch tests/fixtures/.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import itertools
import math
import pathlib
import platform
import sys
from typing import TYPE_CHECKING

import mpmath as mp
import numpy as np
import scipy

if TYPE_CHECKING:
    from types import ModuleType

HERE = pathlib.Path(__file__).resolve().parent


def load(name: str) -> ModuleType:
    """Import a sibling module of this script by its path (python3 -I does not add the folder)."""
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


F = load("formulas")
M = load("mirror")

VERSION = "1.0"
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
O_DPS = 70  # route O precision (decimal digits)
S_DPS = 30  # route S precision
S_TOL = {"parallel_cylinders": 1e-9, "plane_to_tube_row": 1e-9}  # relative to the scale
S_TOL_DEFAULT = 1e-20
S_ROWS = {"plane_to_tube_row": 3, "parallel_rectangles_offset": 2, "parallel_cylinders": 4}
S_F64_ONLY = {"plane_to_tube_row", "parallel_rectangles_offset"}  # slow route S: f64 file only
S_ROWS_DEFAULT = 8
NOT_SCALED = {
    "reciprocity",
    "summation_remainder",
    "concentric_spheres",
    "concentric_cylinders",
    "crossed_strings",
}
X_TOL = 1e-6  # a route X value farther than X_TOL * scale from o is dropped
MIRROR_LIMIT = 1e7  # a mirror error above this many units of eps * scale stops the generator
N_ARGS = 9
COLUMNS = ["function", *(f"a{i}" for i in range(1, N_ARGS + 1)), "error", "o", "o_dec"]
COLUMNS += ["scale", "k", "x"]
NAN, INF = math.nan, math.inf
PI = math.pi

# ---------------------------------------------------------------- grids

D7 = [1e-6, 0.01, 0.3, 1.0, 3.0, 100.0, 1e6]
R9 = [1e-8, 1e-4, 0.01, 0.5, 1.0, 2.0, 100.0, 1e4, 1e8]
SCALES = [1e-30, 1e-10, 1e10, 1e30]


def three(extra: list[list[float]] | None = None) -> list[list[float]]:
    """Return the grid (a, b, 1) over D7 x D7, the scale rows and the extra rows."""
    rows = [[a, b, 1.0] for a, b in itertools.product(D7, D7)]
    rows += [[s, 2 * s, 1.5 * s] for s in SCALES]
    return rows + (extra or [])


def two(extra: list[list[float]] | None = None) -> list[list[float]]:
    """Return the grid (r, 1) over R9, the scale rows and the extra rows."""
    rows = [[r, 1.0] for r in R9] + [[0.7 * s, s] for s in SCALES]
    return rows + (extra or [])


def near(v: float) -> list[float]:
    """Return v and the next binary64 values below and above it (f32 rounds them to v)."""
    return [math.nextafter(v, -INF), v, math.nextafter(v, INF)]


GRID: dict[str, list[list[float]]] = {
    "reciprocity": [
        *(
            [f, a1, a2]
            for f, a1, a2 in itertools.product(
                [0.0, 0.1, 0.5, 1.0], [1e-6, 1.0, 3.0, 1e6], [1e-6, 1.0, 2.0, 1e6]
            )
        ),
        [0.5, 2.0, 1.0],
        [0.3, 1e-30, 1e-30],
        [0.25, 4e30, 1e30],
    ],
    "summation_remainder": [
        [],
        [0.0],
        [0.25],
        [1.0],
        [0.5, 0.25, 0.25],
        [0.1, 0.2, 0.3],
        [0.3, 0.3, 0.3],
        [0.1] * 9,
        [1e-8] * 5,
        [0.999999, 1e-7],
        [0.6, 0.5],
        [0.75, 0.25, 1e-3],
        [0.25, 0.25, 0.25, 0.25],
    ],
    "parallel_rectangles": three(
        [[a, b, 1.0] for a in [*near(0.25), 0.2499999, 0.2500001] for b in [1e-3, 1.0, 1e3]]
        + [[1e-8, 1e-8, 1.0], [1e8, 1e8, 1.0], [1e-8, 1e8, 1.0]]
    ),
    "perpendicular_rectangles": three(
        [
            [1.0, 1.0, 1.0],
            [math.nextafter(1.0, 0.0), 5.0, 1.0],
            [math.nextafter(1.0, 2.0), 5.0, 1.0],
            [0.9999999, 5.0, 1.0],
            [1.0000001, 5.0, 1.0],
            [1e-8, 1e-8, 1.0],
            [1e8, 1e8, 1.0],
            [1e8, 1e-8, 1.0],
            [1e-8, 1e8, 1.0],
        ]
    ),
    "coaxial_disks": [
        *(
            [r1, r2, 1.0]
            for r1, r2 in itertools.product(
                [1e-4, 0.1, 1.0, 10.0, 1e4], [1e-4, 0.1, 1.0, 10.0, 1e4]
            )
        ),
        *([0.7 * s, s, 1.3 * s] for s in SCALES),
        [1.0, 1.0000001, 1.0],
        [1e8, 1e8, 1.0],
        [1e-8, 1e-8, 1.0],
    ],
    "disk_to_coaxial_annulus": [
        *(
            [r1, ri, ro, 1.0]
            for r1, (ri, ro) in itertools.product(
                [0.1, 1.0, 10.0],
                [
                    (0.0, 1.0),
                    (0.5, 1.0),
                    (0.999999, 1.0),
                    (1.0, 1.000001),
                    (1e-4, 2e-4),
                    (10.0, 1e4),
                ],
            )
        ),
        *([s, 0.5 * s, 2 * s, s] for s in SCALES),
    ],
    "cylinder_end_to_end": two(),
    "cylinder_end_to_side": two(),
    "cylinder_side_to_end": two(),
    "cylinder_side_to_self": two(),
    "sphere_to_coaxial_disk": two(),
    "sphere_to_rectangle_corner": three(),
    "concentric_spheres": [[1.0, 2.0], [0.1, 1.0], [0.999999, 1.0], [1e-6, 1e6], [3.0, 7.0]]
    + [[0.5 * s, s] for s in SCALES],
    "crossed_strings": [
        [2.0, 1.0, 1.0],
        [3.0, 1.0, 1.0],
        [5.0, 4.999999, 1.0],
        [1.0, 1.0, 1.0],
        [4.0, 1.0, 1.0],
        [1.0, 2.0, 1.0],
        [2.5e30, 1e30, 1e30],
        [3e-30, 2e-30, 1e-30],
        [1e6 + 1.0, 1e6, 0.5],
    ],
    "parallel_strips": two(),
    "strips_common_edge": [
        [w1, w2, ang]
        for w1, w2, ang in itertools.product(
            [0.01, 1.0, 100.0], [0.01, 1.0, 100.0], [1e-6, 0.5, PI / 2, 2.5, PI - 1e-6]
        )
    ]
    + [[s, 2 * s, 1.0] for s in SCALES],
    "parallel_strips_offset": [
        [w1, w2, s, h]
        for w1, w2, s, h in itertools.product(
            [0.1, 1.0, 10.0], [1.0, 10.0], [-5.0, -1.0, 0.0, 0.5, 3.0, 1e3], [0.01, 1.0, 100.0]
        )
    ]
    + [[s, s, 3 * s, s] for s in SCALES],
    "parallel_cylinders": [[1.0, d] for d in [2.0, 2.0000001, 2.0000003, 2.01, 3.0, 10.0, 1e3, 1e6]]
    + [[s, 3 * s] for s in SCALES],
    "concentric_cylinders": [[1.0, 2.0], [0.1, 1.0], [0.999999, 1.0], [1e-6, 1e6], [3.0, 7.0]]
    + [[0.5 * s, s] for s in SCALES],
    "plane_to_tube_row": [[1.0, s] for s in [1.0, 1.0000001, 1.0000003, 1.5, 2.0, 10.0, 1e3, 1e6]]
    + [[s, 2.5 * s] for s in SCALES],
    "strip_to_cylinder": [
        [r, b1, b2, c]
        for r, (b1, b2), c in itertools.product(
            [0.1, 0.9],
            [(-1.0, 1.0), (0.0, 1.0), (2.0, 3.0), (-5.0, -4.0), (1.0, 1.000001), (-1e3, 1e3)],
            [1.0, 10.0],
        )
    ]
    + [[0.5 * s, -s, 2 * s, s] for s in SCALES],
    "element_to_parallel_rectangle": three(),
    "element_to_perpendicular_rectangle": three(
        [[1.0, 1e-8, 1.0], [1e8, 1e-8, 1.0], [1e-8, 1e-8, 1.0]]
    ),
    "element_to_coaxial_disk": two(),
    "element_to_sphere": [[1.0, 2.0], [0.1, 1.0], [0.999999, 1.0], [1e-6, 1e6], [3.0, 7.0]]
    + [[0.5 * s, s] for s in SCALES],
    "parallel_rectangles_offset": [
        [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, z] for z in [0.01, 0.1, 1.0, 10.0, 100.0]
    ]
    + [
        [0.0, 1.0, 0.0, 2.0, 0.5, 1.5, -1.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, 100.0, 101.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, -10.0, 10.0, -10.0, 10.0, 0.1],
        [-5.0, 5.0, -5.0, 5.0, -0.5, 0.5, -0.5, 0.5, 2.0],
        [0.0, 2.0, 0.0, 3.0, 1.0, 4.0, 2.0, 6.0, 0.5],
        [0.0, 1.0, 0.0, 1.0, 1.0, 2.0, 1.0, 2.0, 1e-3],
        [0.0, 1e-3, 0.0, 1e-3, 0.0, 1e-3, 0.0, 1e-3, 1.0],
        [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1e3],
    ]
    + [[0.0, s, 0.0, 2 * s, s, 3 * s, 0.0, s, s] for s in SCALES],
}

BAD = {
    "gt0": [0.0, -1.0, NAN, INF],
    "ge0": [-1.0, NAN, INF],
    "frac": [-0.5, 1.5, NAN, INF],
    "fin": [NAN, INF, -INF],
    "angle": [0.0, -1.0, 3.2, NAN],
}

# Error rows of the relations between arguments, written out.
RELATION_ERRORS: dict[str, list[list[float]]] = {
    "disk_to_coaxial_annulus": [[1.0, 1.0, 1.0, 1.0], [1.0, 2.0, 1.0, 1.0]],
    "concentric_spheres": [[1.0, 1.0], [2.0, 1.0]],
    "concentric_cylinders": [[1.0, 1.0], [2.0, 1.0]],
    "parallel_cylinders": [[1.0, 1.9999999], [1.0, 1.0]],
    "plane_to_tube_row": [[1.0, 0.9999999], [2.0, 1.0]],
    "strip_to_cylinder": [
        [0.5, 1.0, 1.0, 2.0],
        [0.5, 2.0, 1.0, 2.0],
        [1.0, 0.0, 1.0, 1.0],
        [2.0, 0.0, 1.0, 1.0],
    ],
    "element_to_sphere": [[1.0, 1.0], [2.0, 1.0]],
    "summation_remainder": [[NAN], [-0.1], [1.5], [0.2, INF], [0.5, -0.0001, 0.2]],
    "parallel_rectangles_offset": [
        [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, NAN, 0.0, 1.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 2.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, INF, 1.0, 0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0],
        [0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, NAN],
    ],
}


def error_rows(name: str) -> list[list[float]]:
    """Return the input error rows: each bad value of each argument in the first grid row."""
    rows = list(RELATION_ERRORS.get(name, []))
    if name in {"summation_remainder", "parallel_rectangles_offset"}:
        return rows
    base = GRID[name][len(GRID[name]) // 2]
    done: set[str] = set()
    for arg_name, rule, _ in M.CHECKS[name]:
        if arg_name in done or rule not in BAD:
            continue
        done.add(arg_name)
        i = M.position(name, arg_name)
        for bad in BAD[rule]:
            row = list(base)
            row[i] = bad
            rows.append(row)
    return rows


# ---------------------------------------------------------------- density


def between(a: float, b: float, t: float) -> float:
    """Return the point a fraction t from a to b: geometric for one sign, else linear."""
    if a == b:
        return a
    if a * b > 0:
        return math.copysign(abs(a) ** (1 - t) * abs(b) ** t, a)
    return a + (b - a) * t


def refine(rows: list[list[float]], density: int) -> list[list[float]]:
    """Return the rows, then up to density - 1 new points per row between it and its neighbors.

    A neighbor is the next (for the last row: previous) row of the same length when argument
    number `axis` varies fastest; the axes take turns. A row with no other row of its length
    is refined toward zero (a shorter list of known view factors).
    """
    out = list(rows)
    if density == 1:
        return out
    seen = {tuple(r) for r in rows}
    for n in sorted({len(r) for r in rows} - {0}):
        group = [r for r in rows if len(r) == n]
        if len(group) == 1:
            group.append([0.0] * n)
        for axis in range(min(n, density - 1)):
            order = sorted(group, key=lambda r: (r[:axis] + r[axis + 1 :], r[axis]))
            for i, row in enumerate(order):
                other = order[i + 1] if i + 1 < len(order) else order[i - 1]
                for j in range(axis + 1, density, n):
                    new = [between(a, b, j / density) for a, b in zip(row, other, strict=True)]
                    if tuple(new) not in seen:
                        seen.add(tuple(new))
                        out.append(new)
    return out


# ---------------------------------------------------------------- scales


def scale_of(name: str, a: list[mp.mpf], o: mp.mpf) -> mp.mpf:
    """Return the scale of the bound of a value row (|o| or the size of a difference)."""
    if name == "summation_remainder":
        return 1 + mp.fsum(abs(v) for v in a)
    if name == "disk_to_coaxial_annulus":
        inner = F.o_coaxial_disks(a[0], a[1], a[3]) if a[1] > 0 else 0
        return F.o_coaxial_disks(a[0], a[2], a[3]) + inner
    if name == "crossed_strings":
        return (a[0] + a[1]) / (2 * a[2])
    if name == "parallel_strips_offset":
        w1, w2, s, h = a

        def d(x1: mp.mpf, x2: mp.mpf) -> mp.mpf:
            return mp.sqrt((x2 - x1) ** 2 + h * h)

        return (d(0, s + w2) + d(w1, s) + d(0, s) + d(w1, s + w2)) / (2 * w1)
    if name == "parallel_rectangles_offset":
        return F.corner_sum(a[0:4], a[4:8], a[8])[1]
    return abs(o)


# ---------------------------------------------------------------- rows


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float, or '-'."""
    return "-" if v is None else repr(float(v))


def pow2_at_least(v: float) -> int:
    """Return the smallest power of two >= v, at least 16."""
    k = 16
    while k < v:
        k *= 2
    return k


def pick(rows: list[list[float]], n: int) -> set[int]:
    """Return the indices of up to n rows, evenly spread, whose arguments differ by <= 1e4."""
    ok = []
    for i, r in enumerate(rows):
        mags = [abs(v) for v in r if v != 0 and math.isfinite(v)]
        if mags and max(mags) / min(mags) <= 1e4:
            ok.append(i)
    if len(ok) <= n:
        return set(ok)
    return {ok[round(j * (len(ok) - 1) / (n - 1))] for j in range(n)}


class RowError(SystemExit):
    """A row fails a check: it stops the generator, or drops a new point of a dense grid."""


class Gen:
    """The rows of one fixture file (one float type)."""

    def __init__(self, D: type, density: int = 1) -> None:
        """Start an empty file for the type D (np.float64 or np.float32)."""
        self.D = D
        self.density = density
        self.eps = float(np.finfo(D).eps)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.s_diff: dict[str, float] = {}
        self.s_rows = 0
        self.x_kept: dict[str, list[int]] = {}
        self.dropped = 0

    def typed(self, args: list[float]) -> list[float]:
        """Return the arguments rounded to the type of the file."""
        return [float(self.D(v)) for v in args]

    def value(self, name: str, ar: list[float], *, with_s: bool) -> tuple[list[str], float]:
        """Return the cells after the arguments, and the mirror error, of one row."""
        D = self.D
        err = M.check(D, name, [D(v) for v in ar])
        if err is not None:
            return [f"InvalidInput:{err}", "-", "-", "-", "-", "-"], 0.0
        mp.mp.dps = O_DPS
        am = [mp.mpf(v) for v in ar]
        o = F.O_TABLE[name](*am)
        mv = M.METHODS[name](D, *[D(v) for v in ar])
        if o is None:
            if mv is not None and np.isfinite(mv):
                msg = f"{name} {ar}: the mirror gives {mv}, the oracle no value"
                raise RowError(msg)
            return ["NoValue", "-", "-", "-", "-", "-"], 0.0
        sc = scale_of(name, am, o)
        if mv is None or not np.isfinite(mv):
            msg = f"{name} {ar}: the mirror gives no value, the oracle {o}"
            raise RowError(msg)
        unit = self.eps * float(sc)
        e = abs(float(mp.mpf(float(mv)) - o)) / unit if unit > 0 else (0.0 if mv == o else INF)
        if e > MIRROR_LIMIT:
            msg = f"{name} {ar}: mirror error {e} units"
            raise RowError(msg)
        x = None
        if with_s:
            x = self.route_s_x(name, ar, o, sc)
        return ["-", text(float(o)), mp.nstr(o, 30), text(float(sc)), "K", text(x)], e

    def route_s_x(self, name: str, ar: list[float], o: mp.mpf, sc: mp.mpf) -> float | None:
        """Check route S against o (stop on a difference); return the route X value or None."""
        mp.mp.dps = S_DPS
        am = [mp.mpf(v) for v in ar]
        if name not in NOT_SCALED:
            # A view factor does not change when every length is scaled; route S integrates
            # over lengths of order 1 (mpmath.quad works to an absolute tolerance).
            n = 2 if name == "strips_common_edge" else len(am)
            m = max(abs(v) for v in am[:n] if mp.isfinite(v))
            am = [v / m for v in am[:n]] + am[n:]
        s = F.S_TABLE[name](*am) if name in F.S_TABLE else None
        mp.mp.dps = O_DPS
        if s is None:
            msg = f"{name}: no route S"
            raise RowError(msg)
        rel = float(abs(s - o) / sc) if sc > 0 else float(abs(s - o))
        tol = S_TOL.get(name, S_TOL_DEFAULT)
        if rel > tol:
            msg = f"{name} {ar}: routes O and S differ: {o} {s} (relative {rel})"
            raise RowError(msg)
        self.s_diff[name] = max(self.s_diff.get(name, 0.0), rel)
        self.s_rows += 1
        if self.D is not np.float64 or name not in F.X_TABLE:
            return None
        x = F.X_TABLE[name](*ar)
        kept = self.x_kept.setdefault(name, [0, 0])
        kept[1] += 1
        if abs(x - float(o)) > X_TOL * float(sc):
            return None
        kept[0] += 1
        return x

    def function(self, name: str) -> None:
        """Add the rows of one function."""
        today = [self.typed(r) for r in GRID[name]]
        grid = [self.typed(r) for r in refine(GRID[name], self.density)]
        n_s = S_ROWS.get(name, S_ROWS_DEFAULT)
        if self.D is np.float32 and name in S_F64_ONLY:
            n_s = 0
        # Today's route S rows (the first rows of the grid) stay among the sampled rows.
        chosen = pick(today, n_s)
        if self.density > 1:
            chosen |= pick(grid, n_s * self.density)
        out: list[list[str]] = []
        worst = 0.0
        for i, ar in enumerate([*grid, *(self.typed(r) for r in error_rows(name))]):
            try:
                cells, e = self.value(name, ar, with_s=i in chosen)
            except (RowError, ArithmeticError, ValueError) as fault:
                if not len(today) <= i < len(grid):
                    raise
                self.dropped += 1
                print(f"dropped new point: {name} {ar}: {fault}", file=sys.stderr)
                continue
            worst = max(worst, e)
            args = [text(v) for v in ar] + ["-"] * (N_ARGS - len(ar))
            out.append([name, *args, *cells])
        k = str(pow2_at_least(4 * worst))
        self.worst[name] = worst
        self.rows += [[k if c == "K" else c for c in row] for row in out]


def header(gen: Gen, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    kind = "f64" if gen.D is np.float64 else "f32"
    worst = ", ".join(f"{n} {w:.1f}" for n, w in sorted(gen.worst.items()))
    sdiff = ", ".join(f"{n} {w:.1e}" for n, w in sorted(gen.s_diff.items()))
    xk = ", ".join(f"{n} {a}/{b}" for n, (a, b) in sorted(gen.x_kept.items())) or "none (f32 file)"
    return [
        (
            f"# generator: tools/oracle/gen_fixtures.py {VERSION}; "
            f"python {platform.python_version()}; mpmath {mp.__version__}; "
            f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"
        ),
        (
            f"# file: {kind} values of every function of the plan; {len(gen.rows)} rows"
            + (
                f"; density {gen.density}, {gen.dropped} new points dropped (a check failed)"
                if gen.density > 1
                else ""
            )
        ),
        (
            "# eps = 2^-52 (f64 file) or 2^-23 (f32 file); the inputs of the f32 file are "
            "rounded to f32 and the oracle is computed at the rounded inputs; o is the "
            f"nearest binary64 value of the oracle; route O: the closed form in mpmath at {O_DPS} "
            "digits"
        ),
        (
            "# columns: function, a1 .. a9 the arguments in the order of the signature ('-': "
            "none; summation_remainder: the slice items; parallel_rectangles_offset: r1.x0 "
            "r1.x1 r1.y0 r1.y1 r2.x0 r2.x1 r2.y0 r2.y1 z)"
        ),
        (
            "# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name> "
            "(Error::InvalidInput with that name); o: the oracle value ('-' for an error row); "
            "o_dec: 30 digits"
        ),
        (
            "# route O check: |y - o| <= k * eps * scale. scale: |o|; summation_remainder "
            "1 + sum |known|; disk_to_coaxial_annulus F(outer) + F(inner); crossed_strings "
            "(crossed + uncrossed) / (2 w1); parallel_strips_offset the sum of the four string "
            "lengths / (2 w1); parallel_rectangles_offset the sum of the 16 absolute corner "
            "terms / (2 pi A1)"
        ),
        (
            "# k: the smallest power of two >= 4 * (largest error of the float mirror of the "
            "stated method in this type, tools/oracle/mirror.py, in units of eps * scale) per "
            "function, at least 16"
        ),
        (
            "# x (route X): scipy quadrature (float64) of the defining integral on the route S "
            f"rows; '-': none, or dropped (farther than {X_TOL:g} * scale from o); check "
            "|y - x| <= k * eps * scale + |x - o|"
        ),
        (
            f"# route S (mpmath at {S_DPS} digits, an integral or another exact form) checked "
            f"on {gen.s_rows} rows; largest relative difference of routes O and S per "
            f"function: {sdiff}"
        ),
        f"# largest error of the float mirror per function (units of eps * scale): {worst}",
        f"# route X values kept / computed: {xk}",
    ]


def write(D: type, date: str, density: int, folder: pathlib.Path) -> tuple[str, int]:
    """Write one fixture file into folder; return its name and number of data rows."""
    gen = Gen(D, density)
    for name in GRID:
        gen.function(name)
    name = "values.tsv" if D is np.float64 else "values_f32.tsv"
    lines = header(gen, date) + ["\t".join(COLUMNS)] + ["\t".join(r) for r in gen.rows]
    (folder / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    return name, len(gen.rows)


def sha(path: pathlib.Path) -> str:
    """Return the sha256 of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main() -> None:
    """Write both fixture files and the MANIFEST (with --out: only the files, into that folder)."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    parser.add_argument("--density", type=int, default=1, help="K times denser grids")
    parser.add_argument("--out", type=pathlib.Path, help="output folder; required for K > 1")
    args = parser.parse_args()
    if args.density < 1:
        parser.error("--density must be at least 1")
    if args.density > 1 and args.out is None:
        parser.error("--density above 1 needs --out")
    if args.out is not None and args.out.resolve().is_relative_to(FIX.resolve()):
        parser.error("--out must not be in tests/fixtures/")
    folder = FIX if args.out is None else args.out
    folder.mkdir(parents=True, exist_ok=True)
    done = [write(D, args.date, args.density, folder) for D in (np.float64, np.float32)]
    for n, rows in done:
        print(f"{n}: {rows} rows")
    if args.out is not None:
        return
    lines = [
        (
            "# sha256 of each fixture file and of the generator sources; rows = data rows "
            "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
            "tools/check_fixtures.py."
        )
    ]
    lines += [f"{sha(FIX / n)}  {rows}  tests/fixtures/{n}" for n, rows in done]
    for src in ("formulas.py", "mirror.py", "gen_fixtures.py"):
        lines.append(f"{sha(HERE / src)}  0  tools/oracle/{src}")
    (FIX / "MANIFEST").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
