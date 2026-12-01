"""Generate gray exchange fixtures with independent radiosity solves; --date YYYY-MM-DD."""

import argparse
import math
import pathlib
import platform
from collections.abc import Callable, Iterator
from importlib import import_module

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
NAMES = ("two_surface_exchange", "reradiating_exchange", "shielded_plates_exchange")
Num = float | mp.mpf | np.float32 | np.float64
Cast = Callable[[Num], Num]


def closed(kind: int, a: list[float], cast: Cast) -> tuple[Num, Num]:
    """Compute closed form and scale in mpmath or the numpy float mirror."""
    one, two = cast(1), cast(2)
    e1, e2, p, q, f = map(cast, a)
    if kind == 2:
        resistance = one / e1 + one / e2 - one + q * (two / p - one)
    else:
        ratio = p / q
        if kind == 1:
            left, right = one - f, one - f * ratio
            if left > 0 and right > 0:
                f = f + left * right / (left * ratio + right)
        resistance = (one - e1) / e1 + one / f + (one - e2) / e2 * ratio
    value = one / resistance
    return value, abs(value)


def radiosity(kind: int, a: list[float], *, high: bool) -> Num:
    """Solve radiosities and shield energy balances, independent of the closed forms."""
    cast = mp.mpf if high else float
    e1, e2, p, q, f = map(cast, a)
    if kind == 2:
        n = int(q)
        sides = 2 * n + 2
        size = sides + n
        matrix = [[cast(0) for _ in range(size)] for _ in range(size)]
        rhs = [cast(0) for _ in range(size)]
        for i in range(sides):
            e = e1 if i == 0 else e2 if i == sides - 1 else p
            neighbor = i + 1 if i % 2 == 0 else i - 1
            matrix[i][i], matrix[i][neighbor] = 1, -(1 - e)
            if i == 0:
                rhs[i] = e
            elif i != sides - 1:
                matrix[i][sides + (i - 1) // 2] = -e
        for j in range(n):
            row = sides + j
            matrix[row][row] = 2
            matrix[row][2 * j] = -1
            matrix[row][2 * j + 3] = -1
    else:
        reverse = p * f / q
        if kind == 0 or f == reverse == 1:
            matrix = [
                [e1 + (1 - e1) * f, -(1 - e1) * f],
                [-(1 - e2) * reverse, e2 + (1 - e2) * reverse],
            ]
        else:
            g1, g2 = p * (1 - f), q * (1 - reverse)
            matrix = [
                [1, -(1 - e1) * f, -(1 - e1) * (1 - f)],
                [-(1 - e2) * reverse, 1, -(1 - e2) * (1 - reverse)],
                [-g1 / (g1 + g2), -g2 / (g1 + g2), 1],
            ]
        rhs = [e1, cast(0)] + ([cast(0)] if len(matrix) == 3 else [])
    solution = mp.lu_solve(matrix, rhs) if high else np.linalg.solve(matrix, rhs)
    if kind == 2:
        return solution[0] - solution[1]
    irradiation = f * solution[1] + (1 - f) * (solution[0] if len(matrix) == 2 else solution[2])
    return solution[0] - irradiation


def cases(kind: int) -> Iterator[tuple[list[float], str]]:
    """Yield boundary and interior inputs, followed by named input errors."""
    for i in range(20):
        e1, e2 = [(1, 1), (1e-6, 0.8), (0.2, 1e-6), (0.3, 0.7), (0.999999, 1)][i % 5]
        yield (
            [
                e1,
                e2,
                [1, 1e-6, 0.4, 0.999999, 0.1][i % 5] if kind == 2 else [1e-6, 0.1, 1, 1][i // 5],
            ([0, 1, 10, 100][i // 5] if i < 16 else i - 15) if kind == 2 else 1,
                0 if kind == 2 else [1e-6, 0.2, 0.9, 1][i // 5],
            ],
            "-",
        )
    names = ["e1", "e2", "e_shield"] if kind == 2 else ["e1", "e2", "a1", "a2", "f12"]
    for i, name in enumerate(names):
        bads = [0, -1, math.nan, math.inf, -math.inf]
        if name not in {"a1", "a2"}:
            bads += [1.01]
        for bad in bads:
            a = [0.5, 0.8, 0.4, 1, 0.2]
            a[i] = bad
            yield a, f"InvalidInput:{name}"
    if kind != 2:
        yield [0.5, 0.8, 2, 1, 1], "NoValue"


def generate(date: str, dtype: type[np.float32] | type[np.float64]) -> None:
    """Write only generated rows; calibrate bounds from the numpy mirror."""
    eps = float(np.finfo("float32" if dtype == np.float32 else "float64").eps)
    rows = []
    worst = [0.0] * 3
    for kind, name in enumerate(NAMES):
        for args, error in cases(kind):
            a = [float(dtype(v)) for v in args]
            prefix = [name, *[str(int(v)) if kind == 2 and i == 3 else repr(v)
                             for i, v in enumerate(a[:4] if kind == 2 else a)],
                      *["-"] * (5 if kind == 2 else 4), error]
            if error != "-":
                rows.append((kind, prefix, ["-"] * 5))
                continue
            o, scale = closed(kind, a, mp.mpf)
            s = radiosity(kind, a, high=True)
            if abs(o - s) > mp.mpf("1e-55") * scale:
                message = f"route S mismatch: {name} {a}"
                raise ValueError(message)
            x = float(radiosity(kind, a, high=False))
            if abs(x - float(o)) > 1e-6 * float(scale):
                message = f"route X mismatch: {name} {a}"
                raise ValueError(message)
            y, _ = closed(kind, a, dtype)
            worst[kind] = max(worst[kind], float(abs(mp.mpf(float(y)) - o) / (eps * scale)))
            rows.append(
                (kind, prefix, [repr(float(o)), mp.nstr(o, 30), repr(float(scale)), "", repr(x)])
            )
    ks = [max(16, 2 ** math.ceil(math.log2(max(1, 4 * v)))) for v in worst]
    header = [
        f"# generator gen_gray_exchange.py 1.0; python {platform.python_version()}; date {date}",
        f"# mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; dps 70",
        "# O: mpmath closed form of exact binary inputs, rounded to file type first.",
        "# S: independent mpmath radiosity lu_solve; checked to 1e-55 scale.",
        "# O: |y-o| <= k eps scale; eps = file type epsilon; scale = |o| (positive terms).",
        f"# k >= 16, power of two >= 4 times worst numpy mirror error / (eps scale): {worst}",
        "# X: numpy.linalg.solve radiosity/energy equations; |y-x| <= k eps scale + |x-o|.",
        "# X checked within 1e-6 scale of O; o nearest f64; o_dec 30 digits.",
        "# error: '-' value, InvalidInput:<argument>, or NoValue; unused arguments '-'.",
        "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\ta9\terror\to\to_dec\tscale\tk\tx",
    ]
    for kind, prefix, tail in rows:
        if tail[0] != "-":
            tail[3] = str(ks[kind])
        header.append("\t".join(prefix + tail))
    suffix = "_f32" if dtype == np.float32 else ""
    target = (
        pathlib.Path(__file__).resolve().parents[2]
        / "tests"
        / "data"
        / f"gray_exchange{suffix}.tsv"
    )
    target.write_text("\n".join(header) + "\n", encoding="utf-8")


def main() -> None:
    """Generate both precisions with an explicit reproducible date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(70):
        for dtype in (np.float64, np.float32):
            generate(date, dtype)


if __name__ == "__main__":
    main()
