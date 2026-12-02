"""Generate finite coaxial-cylinder O/S/X references and numpy-measured bounds."""
import argparse
import math
import pathlib
import platform
from importlib import import_module
from types import ModuleType

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
quad = import_module("scipy.integrate").quad
Num = float | mp.mpf | np.float32 | np.float64
NAMES = ["coaxial_cylinders_" + s for s in
         ("outer_to_inner", "inner_to_outer", "outer_to_self", "outer_to_end")]


def forms(r: Num, length: Num, m: ModuleType) -> list[Num]:
    """Evaluate closed forms in mpmath (O) or the numpy operation-order mirror."""
    if m is np and r.dtype == np.dtype("float32"):
        values = forms(np.float64(r), np.float64(length), np)
        f21, f22 = np.float32(values[0]), np.float32(values[2])
        return [f21, r*f21, f22, (np.float32(1)-f21-f22)/np.float32(2)]
    one, two = type(r)(1), type(r)(2)
    pi = type(r)(str(mp.pi)) if m is mp else type(r)(np.pi)
    gap = (r-one)*(r+one)
    a, b = length*length+gap, length*length-gap
    d = m.sqrt((length*length+(r-one)*(r-one))*(length*length+(r+one)*(r+one)))
    w = m.sqrt(gap)
    atan2 = mp.atan2 if m is mp else np.arctan2
    asin = mp.asin if m is mp else np.arcsin
    f21 = one/r-(atan2(two*length*w, b)-(d*atan2(w*d, b)+b*asin(one/r)
                  -pi*a/two)/(two*length))/(pi*r)
    h = length/(two*r)
    q = m.sqrt(one+h*h)
    f22 = two/pi*(pi/two*(one+h-q)-atan2(h*r, w)/r-h*asin(one/r)
                  +q*atan2(h, q*w))
    return [f21, r*f21, f22, (one-f21-f22)/two]


def integrals(r: Num, length: Num, *, numeric: bool = False) -> list[Num]:
    """Integrate inner-to-end and end-to-end, split at the inner shadow edge (S/X).

    For displacement d parallel to x, the visible overlap width is 2*(a-b-d)
    below the shadow edge y=1, and 2*a-d above it. Integrating the displacement
    kernel analytically leaves d-L*atan(d/L); quadrature remains only over y.
    """
    m = math if numeric else mp
    integrate = (lambda f, a, b: quad(f, float(a), float(b), epsabs=2e-12,
                                    epsrel=2e-12)[0]) if numeric else (
        lambda f, a, b: mp.quad(f, [a, b]))
    f1e = integrate(lambda u: m.atan((m.sqrt(r*r-u*u)-m.sqrt(1-u*u))/length), 0, 1)/m.pi
    def kernel(d: Num) -> Num:
        return d-length*m.atan(d/length)
    ee = 2/(m.pi*(r*r-1))*(2*integrate(
        lambda y: kernel(m.sqrt(r*r-y*y)-m.sqrt(1-y*y)), 0, 1)
        +integrate(lambda y: kernel(2*m.sqrt(r*r-y*y)), 1, r))
    f21 = (1-2*f1e)/r
    f22 = 1-f21-(r*r-1)/(r*length)*(1-ee-2*length/(r*r-1)*f1e)
    return [f21, r*f21, f22, (1-f21-f22)/2]


def generate(date: str) -> None:
    """Generate 20 value rows per function and explicit input/overflow errors."""
    grid = [(1.1, .2), (1.5, 1.), (2., .5), (2., 1.), (3., 2.),
            (5., 1.), (2., 5.), (10., 10.), (1+2**-20, 1.),
            (1+2**-20, 1e-4), (1+2**-20, 1e4), (1.01, 100.),
            (2., 1e-4), (2., 1e4), (1e4, 1e-4), (1e4, 1.),
            (1e4, 1e4), (10., 1e-4), (100., 100.), (100., 1e4)]
    for dtype, suffix in ((np.float64, ""), (np.float32, "_f32")):
        rows = [[] for _ in NAMES]
        for index, (raw_r, raw_l) in enumerate(grid):
            r, length = dtype(raw_r), dtype(raw_l)
            mr, ml = mp.mpf(float(r)), mp.mpf(float(length))
            oracle = forms(mr, ml, mp)
            independent = integrals(mr, ml)
            assert all(abs(o-s) <= mp.mpf("1e-20")*max(abs(o), mp.mpf("1e-40"))
                       for o, s in zip(oracle, independent, strict=True)), (r, length)
            x = (integrals(float(r), float(length), numeric=True)
                 if index < 8 and not suffix else [None]*4)
            with np.errstate(all="ignore"):
                mirror = forms(r, length, np)
            for i, (o, v, xv) in enumerate(zip(oracle, mirror, x, strict=True)):
                assert np.isfinite(v), (r, length, v)
                # Include cancellation terms: large aspect ratios magnify roundoff.
                scale = max(abs(o), mp.mpf(1), ml/mr, mr/ml)
                if i == 1:
                    scale *= mr  # Reciprocity multiplies every cancellation term by R.
                units = abs(mp.mpf(float(v))-o)/(mp.mpf(float(np.finfo(dtype).eps))*scale)
                k = 2**math.ceil(math.log2(max(32., 4*float(units))))
                if xv is not None:
                    assert abs(xv-float(o)) <= 1e-6*float(scale)
                rows[i].append([NAMES[i], "1.0", repr(float(r)), repr(float(length)), "-",
                                repr(float(o)), mp.nstr(o, 40), repr(float(scale)), str(k),
                                "-" if xv is None else repr(xv)])
        errors = [([0., 2., 1.], "InvalidInput:r_inner"),
                  ([1., 0., 1.], "InvalidInput:r_outer"),
                  ([1., 2., 0.], "InvalidInput:l"),
                  ([1., 1., 1.], "InvalidInput:r_outer"),
                  ([2., 1., 1.], "InvalidInput:r_outer"),
                  ([np.finfo(dtype).tiny, np.finfo(dtype).max, 1.], "NoValue")]
        for position, name in enumerate(("r_inner", "r_outer", "l")):
            for bad in (-1., math.nan, math.inf, -math.inf):
                args = [1., 2., 1.]
                args[position] = bad
                errors.append((args, "InvalidInput:"+name))
        for name, group in zip(NAMES, rows, strict=True):
            for args, error in errors:
                group.append([name, *(repr(float(dtype(v))) for v in args), error, *["-"]*5])
        header = [(f"# generator: tools/oracle/gen_coaxial_cylinders.py 1.0; date {date}; "
                  f"Python {platform.python_version()}; mpmath {mp.__version__}; "
                  f"numpy {np.__version__}; scipy {scipy.__version__}; precision 70 digits"),
                  "# Bound: abs(y-o) <= k*eps*scale; k >= 32 and >= 4*numpy mirror error units.",
                  "# scale=max(abs(o),1,L/R,R/L), times R for F12; X bound=1e-6*scale.",
                  "function\tr_inner\tr_outer\tl\terror\to\to_dec\tscale\tk\tx"]
        path = pathlib.Path(f"tests/data/coaxial_cylinders{suffix}.tsv")
        path.write_text("\n".join(header+["\t".join(row) for group in rows for row in group])+"\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(70):
        generate(parser.parse_args().date)
