"""Generate annulus superposition references; never call the Rust implementation."""
import argparse
import math
import pathlib
import platform
from collections.abc import Callable
from importlib import import_module

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
tplquad = import_module("scipy.integrate").tplquad
Num = float | mp.mpf | np.float32 | np.float64


def disk(a: Num, b: Num, h: Num, sqrt: Callable[[Num], Num]) -> Num:
    """Independent rationalized coaxial disk formula, also used as the float mirror."""
    x, y = a/h, b/h
    return 2*y*y/(((1+x*x)+y*y)+sqrt(1+(x-y)*(x-y))*sqrt(1+(x+y)*(x+y)))


def terms(a: list[Num], sqrt: Callable[[Num], Num]) -> tuple[Num, Num]:
    """Keep target subtraction order; return value and absolute-term scale."""
    ri, ro, ti, to, h = a
    def target(r: Num) -> tuple[Num, Num]:
        inner = disk(r, ti, h, sqrt) if ti > 0 else 0*r
        outer = disk(r, to, h, sqrt)
        return outer-inner, abs(outer)+abs(inner)
    go, so = target(ro)
    gi, si = target(ri) if ri > 0 else (0*ro, 0*ro)
    area = (ro-ri)*(ro+ri)
    return (ro*ro*go-ri*ri*gi)/area, (ro*ro*so+ri*ri*si)/area


def integral(a: list[Num]) -> float:
    """S/X: axial symmetry reduction of the defining double surface integral."""
    ri, ro, ti, to, h = map(float, a)
    area = (ro-ri)*(ro+ri)
    return tplquad(lambda phi, r2, r1: 2*r1*r2*h*h/(math.pi*area*
                   (h*h+r1*r1+r2*r2-2*r1*r2*math.cos(phi))**2), ri, ro,
                   lambda _: ti, lambda _: to, lambda *_: 0., lambda *_: 2*math.pi,
                   epsabs=1e-11, epsrel=1e-10)[0]


def rows(D: type, *, annulus: bool) -> list[str]:
    """Eight value rows and four errors per function, with measured bounds."""
    name = "annulus_to_coaxial_" + ("annulus" if annulus else "disk")
    grid = [[0., 1., 0., 2., .5], [.2, 1., .4, 1.5, 1.],
            [.5, 2., .2, 1., 2.], [1., 1.1, .5, 2., 1.],
            [.5, 1., .2, 2., .001], [.5, 1., .2, 2., 1e6],
            [1., 1.000001, .2, 2., 1.], [.5, 1., 1., 1.000001, 1.]]
    output, worst = [], 0.
    for index, raw in enumerate(grid):
        if not annulus:
            raw[2] = 0.
        a = list(map(D, raw))
        with mp.workdps(50), np.errstate(all="ignore"):
            o, scale = terms([mp.mpf(float(v)) for v in a], mp.sqrt)
            y, _ = terms(a, np.sqrt)
            worst = max(worst, float(abs(mp.mpf(float(y))-o)/(float(np.finfo(D).eps)*scale)))
            x = integral(a) if index < 4 and np.float64 == D else None
            if x is not None:
                assert abs(x-float(o)) <= 1e-9*float(abs(o)), (a, x, o)
            args = a if annulus else [a[0], a[1], a[3], a[4], D(0)]
            output.append([name, *(repr(float(v)) for v in args), "-", repr(float(o)),
                           mp.nstr(o, 30), repr(float(scale)), "K", "-" if x is None else repr(x)])
    k = str(2**math.ceil(math.log2(max(16., 4*worst))))
    output = ["\t".join(k if v == "K" else v for v in row) for row in output]
    base = [.5, 1., .2, 2., 1.] if annulus else [.5, 1., 2., 1., 0.]
    errors = [(0, math.nan, "r1_inner" if annulus else "r_inner"),
              (1, .5, "r1_outer" if annulus else "r_outer"),
              (3 if annulus else 2, .2 if annulus else 0., "r2_outer" if annulus else "r2")]
    for index, bad, arg in errors:
        a = base.copy()
        a[index] = bad
        output.append("\t".join([name, *map(repr, a), f"InvalidInput:{arg}", *["-"]*5]))
    huge = [D(0), D(np.finfo(D).max), D(0), D(1), D(1)]
    with np.errstate(all="ignore"):
        assert not np.isfinite(terms(huge, np.sqrt)[0])
    args = huge if annulus else [huge[0], huge[1], huge[3], huge[4], D(0)]
    output.append("\t".join([name, *(repr(float(v)) for v in args), "NoValue", *["-"]*5]))
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for D, suffix in ((np.float64, ""), (np.float32, "_f32")):
        header = [(f"# generator: tools/oracle/gen_annulus_pairs.py 1.0; date {date}; Python "
                   f"{platform.python_version()}; mpmath {mp.__version__}; "
                   f"numpy {np.__version__}; scipy {scipy.__version__}"),
                  "# O: mpmath 50 digits; f32 inputs rounded first; o_dec: 30 digits",
                  "# S/X: scipy tplquad defining integral, eight f64 rows; - absent",
                  ("# |y-o| <= k*eps*scale; eps=2^-52 or 2^-23; "
                   "scale=sum absolute weighted disk terms/source area difference"),
                  ("# k=power of two >= max(16,4*worst numpy error/(eps*scale)), per function/type; "
                   "|y-x|<=k*eps*scale+|x-o|"),
                  "function\ta1\ta2\ta3\ta4\ta5\terror\to\to_dec\tscale\tk\tx"]
        pathlib.Path(f"tests/data/annulus_pairs{suffix}.tsv").write_text(
            "\n".join(header+rows(D, annulus=False)+rows(D, annulus=True))+"\n", encoding="utf-8")
