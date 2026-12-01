"""Generate offset element references from closed forms and independent integrals."""

import argparse
import math
import pathlib
import platform
from importlib import import_module, util

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
dblquad = import_module("scipy.integrate").dblquad
Num = float | mp.mpf | np.float32 | np.float64


def load(name: str):
    """Load an existing oracle module even with isolated Python (-I)."""
    spec = util.spec_from_file_location(name, pathlib.Path(__file__).with_name(f"{name}.py"))
    assert spec is not None and spec.loader is not None
    module = util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


F, M = load("formulas"), load("mirror")


def corners(a: list[Num], dtype: type | None = None, *, perpendicular: bool) -> tuple[Num, Num]:
    """Return signed corner sum and absolute-term scale in mpmath or numpy arithmetic."""
    name = f"element_to_{'perpendicular' if perpendicular else 'parallel'}_rectangle"
    method = getattr(F, f"o_{name}") if dtype is None else getattr(M, name)
    if perpendicular:
        c, x0, x1, y0, y1 = a
    else:
        x0, x1, y0, y1, c = a
    terms = []
    for raw_x, raw_y, sign in ((x1, y1, 1), (x0, y1, -1), (x1, y0, -1), (x0, y0, 1)):
        value = 0
        if 0 not in (raw_x, raw_y):
            args = (abs(raw_x), abs(raw_y), c)
            value = method(*args) if dtype is None else method(dtype, *args)
        direction = -1 if (raw_x < 0) != (raw_y < 0) else 1
        terms.append(value * direction * sign)
    return ((terms[0] + terms[1]) + terms[2]) + terms[3], sum(map(abs, terms))


def invalid(a: list[Num], *, perpendicular: bool) -> str:
    """Return the first invalid argument in signature order."""
    names = ("d", "y0", "y1", "z0", "z1") if perpendicular else (
        "x0", "x1", "y0", "y1", "c")
    for i, (name, value) in enumerate(zip(names, a, strict=True)):
        bad = not math.isfinite(value)
        if name in {"c", "d"}:
            bad |= value <= 0
        if name == "z0":
            bad |= value < 0
        if name in {"x1", "y1", "z1"}:
            bad |= value <= a[i - 1]
        if bad:
            return f"InvalidInput:{name}"
    return "-"


def integrals(a: list[Num], *, perpendicular: bool) -> tuple[Num, float]:
    """Integrate cos(theta1)*cos(theta2)/(pi*S^2) over the target, routes S/X."""
    if perpendicular:
        c, x0, x1, y0, y1 = a
    else:
        x0, x1, y0, y1, c = a
    def kernel(y: Num, x: Num, pi: Num) -> Num:
        return c * (y if perpendicular else c) / (pi * (x*x + y*y + c*c)**2)
    with mp.workdps(30):
        s = mp.quad(lambda x: mp.quad(lambda y: kernel(y, x, mp.pi), [y0, y1]), [x0, x1])
    x = dblquad(lambda y, x: float(kernel(y, x, math.pi)), float(x0), float(x1),
                float(y0), float(y1), epsabs=1e-12, epsrel=1e-12)[0]
    return s, x


def generate(date: str) -> None:
    """Write per-type rounded-input rows with bounds measured from the numpy mirror."""
    parallel = [[0., 1., 0., 1., 1.], [-1., 1., -2., 2., 1.],
                [.2, 1., .3, 2., 1.], [-2., -.5, -.7, 1., 2.],
                [-2., -1., -3., -1., 1.], [0., 2., -1., 0., 3.],
                [-.1, .2, -.3, .4, .5], [1., 2., 2., 3., .5]]
    perp = [[1., 0., 1., 0., 1.], [1., -1., 1., 0., 2.],
            [1., .2, 1., .3, 2.], [2., -2., -.5, 0., 1.],
            [1., -2., -1., 1., 3.], [3., -1., 0., 0., 2.],
            [.5, -.1, .2, .3, .4], [.5, 1., 2., 2., 3.]]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        for perpendicular, first in ((False, parallel), (True, perp)):
            name = f"element_to_{'perpendicular' if perpendicular else 'parallel'}_rectangle_offset"
            grid = first + [[v*s for v in first[1]] for s in (1e-30, 1e30)]
            for size in (1e-8, 1e-4, 1e4, 1e8):
                grid.append([1., -size, size, 0., size] if perpendicular else
                            [-size, size, -size, size, 1.])
            grid += [[1., 1e6, 1e6+1., 1., 2.] if perpendicular else
                     [1e6, 1e6+1., 1e6, 1e6+1., 1.]]
            base = first[0]
            grid += [[*base[:i], bad, *base[i+1:]] for i in range(5)
                     for bad in (math.nan,)]
            grid += ([[0., 0., 1., 0., 1.], [1., 1., 0., 0., 1.],
                      [1., 0., 1., -1., 1.], [1., 0., 1., 1., 0.],
                      [1e-30, 0., 1e30, 0., 1e30]] if perpendicular else
                     [[1., 0., 0., 1., 1.], [0., 1., 1., 0., 1.],
                      [0., 1., 0., 1., 0.], [0., 1., 0., 1., -1.],
                      [0., 1e30, 0., 1e30, 1e-30]])
            function_rows, worst = [], 0.
            for index, row in enumerate(grid):
                a = list(map(dtype, row))
                error, values = invalid(a, perpendicular=perpendicular), ["-"]*5
                if error == "-":
                    with np.errstate(all="ignore"), mp.workdps(70):
                        mirror, _ = corners(a, dtype, perpendicular=perpendicular)
                        ma = [mp.mpf(float(v)) for v in a]
                        o, scale = corners(ma, perpendicular=perpendicular)
                        if not np.isfinite(mirror):
                            error = "NoValue"
                        else:
                            worst = max(worst, float(abs(mp.mpf(float(mirror))-o) /
                                (mp.mpf(float(np.finfo(dtype).eps))*scale)))
                            values = [repr(float(o)), mp.nstr(o, 30), repr(float(scale)), "K", "-"]
                            if index < 8 and dtype == np.float64:
                                s, x = integrals(ma, perpendicular=perpendicular)
                                assert abs(s-o) <= abs(o)*mp.mpf("1e-20"), (name, a, s, o)
                                assert abs(x-float(o)) <= float(scale)*1e-6
                                values[-1] = repr(x)
                function_rows.append("\t".join([name, *(repr(float(v)) for v in a),
                                                *["-"]*4, error, *values]))
            k = 2**math.ceil(math.log2(max(16., 4*worst)))
            rows += [row.replace("\tK\t", f"\t{k}\t") for row in function_rows]
        header = [(f"# generator: tools/oracle/gen_element_offset.py 1.0; date {date}; "
                  f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                  "# O: 70 digits; S: defining surface integral, 30 digits, 8/function f64",
                  "# f32 inputs rounded before O; o nearest f64; o_dec 30 digits; errors in order",
                  "# |y-o| <= k*eps*scale; eps=2^-52 or 2^-23; scale=sum(abs(corner terms))",
                  "# k: power of two >= max(16,4*worst numpy error/(eps*scale)), per function/type",
                  "# X: dblquad, 8/function f64; |y-x| <= k*eps*scale+|x-o|; '-' absent",
                  "function\t" + "\t".join(f"a{i}" for i in range(1, 10)) +
                  "\terror\to\to_dec\tscale\tk\tx"]
        path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
        (path / f"element_offset{suffix}.tsv").write_text(
            "\n".join(header+rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
