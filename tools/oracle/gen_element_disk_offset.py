"""Generate off-axis disk/annulus O/S/X references and numpy tolerance bounds."""
import argparse
import math
import pathlib
import platform
from importlib import import_module

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
dblquad = import_module("scipy.integrate").dblquad
Num = float | mp.mpf | np.float32 | np.float64


def closed(a: list[Num], *, annulus: bool) -> Num:
    """Route O: direct disk form at 70 digits, subtracting for the annulus."""
    ri, ro, h, e = a if annulus else (mp.mpf(0), *a[:3])
    q = h*h + e*e
    values = [(1 - (q-r*r)/mp.sqrt((h*h+(r-e)**2)*(h*h+(r+e)**2)))/2
              for r in (ro, ri)]
    return values[0] - values[1]


def mirror(a: list[Num], D: type, *, annulus: bool) -> Num:
    """Mirror the normalized arithmetic and rationalized annulus operation order."""
    inner, outer, h, e = a if annulus else (D(0), *a[:3])
    scale = max(outer, h, e)
    ri, ro, h, e = inner/scale, outer/scale, h/scale, e/scale
    q = h*h + e*e
    parts = [(e*e+(h-r)*(h+r) if h > e else h*h+(e-r)*(e+r),
              np.hypot(h, r-e)*np.hypot(h, r+e)) for r in (ri, ro)]
    (ai, si), (ao, so) = parts
    if not annulus:
        return D(2)*ro*ro*h*h/(so*(so+ao)) if ao >= 0 else (D(1)-ao/so)*D(.5)
    d = ((outer-inner)/scale)*(ro+ri)
    if ai >= 0 >= ao:
        return D(.5)*(d/(si+so))*(D(1)-(ai/si)*(ao/so)+D(4)*h*h*(q/si)/so)
    return D(2)*h*h*(d/si)*((ai*q+ri*ri*ao)/(ai*so+ao*si))/so


def integrals(a: list[Num], *, annulus: bool) -> tuple[Num, float]:
    """Independent polar surface kernel h²*rho/(pi*S⁴), routes S and X."""
    ri, ro, h, e = a if annulus else (mp.mpf(0), *a[:3])
    with mp.workdps(30):
        s = mp.quad(lambda phi: mp.quad(
            lambda rho: h*h*rho/(mp.pi*(h*h+e*e+rho*rho-2*e*rho*mp.cos(phi))**2),
            [ri, ro]), [0, mp.pi, 2*mp.pi])
    hf, ef = float(h), float(e)
    x = dblquad(lambda rho, phi: hf*hf*rho/(math.pi*(hf*hf+ef*ef+rho*rho-
                2*ef*rho*math.cos(phi))**2), 0., 2*math.pi, float(ri), float(ro),
                epsabs=1e-13, epsrel=1e-12)[0]
    return s, x


def value_rows(grid: list[list[float]], D: type, *, annulus: bool, name: str) -> list[str]:
    """Validate O/S/X and derive the mirror bound for one function and float type."""
    worst, function_rows = 0., []
    for index, raw in enumerate(grid):
        a = list(map(D, raw))
        with mp.workdps(70), np.errstate(all="ignore"):
            ma = [mp.mpf(float(v)) for v in a]
            o, y = closed(ma, annulus=annulus), mirror(a, D, annulus=annulus)
            assert np.isfinite(y), (name, raw)
            units = float(abs(mp.mpf(float(y))-o)/(float(np.finfo(D).eps)*abs(o)))
            worst = max(worst, units)
            x = "-"
            if index < 8 and np.float64 == D:
                s, value = integrals(ma, annulus=annulus)
                assert abs(s-o) < abs(o)*mp.mpf("1e-20"), (name, raw, s, o)
                assert abs(value-float(o)) < abs(float(o))*1e-10
                x = repr(value)
            function_rows.append([name, *(repr(float(v)) for v in a), "-",
                                  repr(float(o)), mp.nstr(o, 30),
                                  repr(float(abs(o))), "K", x])
    k = 2**math.ceil(math.log2(max(16., 4*worst)))
    return ["\t".join(str(k) if v == "K" else v for v in row) for row in function_rows]


def generate(date: str) -> None:
    """Write two rounded-input datasets; all values originate in these definitions."""
    first = [(h, e) for h in (.5, 2.) for e in (0., .5, 1., 2.)]
    extra = [(h, e) for h in (1e-6, 1e6) for e in (0., .5, 1., 2., 1e6)]
    for D, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = []
        for annulus in (False, True):
            name = "element_to_parallel_" + ("annulus" if annulus else "disk") + "_offset"
            grid = [[.5, 1., h, e] if annulus else [1., h, e, 0.]
                    for h, e in first + extra]
            grid += [[v*scale for v in grid[1]] for scale in (1e-30, 1e30)]
            if annulus:
                grid += [[1., 1.+gap, 1., e] for gap, e in
                         ((1e-6, 0.), (1e-6, 1.), (1e-6, 2.), (2*np.finfo(D).eps, .5))]
                grid += [[1., 2., 1., math.sqrt(3.)]]
            else:
                grid += [[1., 1., e, 0.] for e in (1e-6, .999999, 1.000001, 1e6, 1e-3)]
            assert len(grid) == 25
            rows += value_rows(grid, D, annulus=annulus, name=name)
            base = [.5, 1., 1., 0.] if annulus else [1., 1., 0., 0.]
            names = ["r_inner", "r_outer", "h", "e"] if annulus else ["r", "h", "e"]
            for i, arg in enumerate(names):
                for bad in (-1., math.nan, math.inf, -math.inf, *([] if arg == "e" else [0.])):
                    a = base.copy()
                    a[i] = bad
                    rows.append("\t".join([name, *map(repr, a), f"InvalidInput:{arg}", *["-"]*5]))
            if annulus:
                rows.append("\t".join([name, "1.", "1.", "1.", "0.",
                                       "InvalidInput:r_outer", *["-"]*5]))
            a = ([1., 2., float(np.nextafter(D(0), D(1))), 1.] if annulus else
                 [1., 1e-300 if np.float64 == D else 1e-30, 1., 0.])
            with np.errstate(all="ignore"):
                assert not np.isfinite(mirror(list(map(D, a)), D, annulus=annulus))
            rows.append("\t".join([name, *map(repr, a), "NoValue", *["-"]*5]))
        header = [(f"# generator: tools/oracle/gen_element_disk_offset.py 1.0; date {date}; Python "
                  f"{platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}"),
                  "# O: 70 digits; S: polar surface integral, 30 digits, 8/function f64",
                  "# f32 inputs rounded before O; all error rows check argument names",
                  "# |y-o| <= k*eps*scale; scale=abs(o); eps=2^-52 or 2^-23; o_dec: 30 digits",
                  "# k: power of two >= max(16,4*worst numpy error/(eps*scale)), per function/type",
                  "# X: dblquad, 8/function f64; |y-x| <= k*eps*scale+|x-o|; '-' absent",
                  "function\ta1\ta2\ta3\ta4\terror\to\to_dec\tscale\tk\tx"]
        path = pathlib.Path(f"tests/data/element_disk_offset{suffix}.tsv")
        path.write_text("\n".join(header+rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    generate(parser.parse_args().date)
