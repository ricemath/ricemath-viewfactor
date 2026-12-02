"""Generate sphere solid-angle references; no crate code is called."""
import argparse
import math
import pathlib
import platform
from types import ModuleType
from importlib import import_module

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")
dblquad = import_module("scipy.integrate").dblquad


Num = float | mp.mpf | np.float32 | np.float64


def evaluate(kind: str, a: list[Num], m: ModuleType) -> tuple[Num, Num]:
    """Return closed forms and absolute-term scale with an operation-order mirror."""
    pi = m.pi if m is mp else a[0].dtype.type(math.pi)
    if kind == "rectangle":
        x0, x1, y0, y1, h = a
        terms = []
        for rx, ry in ((x1,y1), (x0,y1), (x1,y0), (x0,y0)):
            x, y = rx/h, ry/h
            terms.append(m.atan(x*y/m.sqrt((1+x*x)+y*y))/(4*pi) if m is mp else
                         m.arctan(x*y/m.sqrt((1+x*x)+y*y))/(4*pi))
        return terms[0]-terms[1]-terms[2]+terms[3], sum(map(abs, terms))
    if kind == "annulus":
        ri, ro, h = a
        scale = max(ro,h)
        delta = (ro-ri)/scale
        ri, ro, h = ri/scale, ro/scale, h/scale
        si, so = m.hypot(h,ri), m.hypot(h,ro)
        f = h*delta*(ro+ri)/(2*si*so*(si+so))
    else:
        p = [a[i:i+3] for i in (0,3,6)]
        p = [[v/max(map(abs,q)) for v in q] for q in p]
        u, v, w = p
        def dot(q: list[Num], r: list[Num]) -> Num:
            return (q[0]*r[0]+q[1]*r[1])+q[2]*r[2]
        cross = [v[1]*w[2]-v[2]*w[1], v[2]*w[0]-v[0]*w[2], v[0]*w[1]-v[1]*w[0]]
        n = [m.hypot(m.hypot(q[0],q[1]),q[2]) for q in p]
        den = ((n[0]*n[1]*n[2]+dot(u,v)*n[2])+dot(u,w)*n[1])+dot(v,w)*n[0]
        atan2 = m.atan2 if m is mp else m.arctan2
        f = atan2(abs(dot(u,cross)), den)/(2*pi)
    return f, abs(f)


def integral(kind: str, a: list[Num]) -> float:
    """Route X: independent surface quadrature of n.p/(4*pi*|p|^3)."""
    a = np.array(a, dtype=float)
    a /= max(abs(a))
    if kind == "rectangle":
        x0,x1,y0,y1,h = a
        return dblquad(lambda y,x: h/(4*math.pi*(x*x+y*y+h*h)**1.5), x0,x1,y0,y1)[0]
    if kind == "annulus":
        ri,ro,h = a
        return dblquad(lambda r,_t: h*r/(4*math.pi*(r*r+h*h)**1.5), 0,2*math.pi,ri,ro)[0]
    p,q,r = a.reshape(3,3)
    u,v = q-p,r-p
    determinant = abs(np.dot(p,np.cross(u,v)))
    return dblquad(lambda t,s: determinant/(4*math.pi*np.linalg.norm(p+s*u+t*v)**3),
                   0,1,0,lambda s: 1-s,epsabs=1e-12,epsrel=1e-12)[0]


def generate(date: str) -> None:
    """Round inputs before O, measure k from numpy, and emit 24 rows per type."""
    grids = {
        "rectangle": [([-1,2,-2,3,1],"-"), ([1,3,2,4,1],"-"), ([0,1,0,2,1],"-"),
                      ([-1e-4,1e-4,-2e-4,2e-4,1],"-"), ([-1e30,2e30,-2e30,3e30,1e30],"-"),
                      ([1,0,0,1,1],"InvalidInput:x1"), 
                      ([0,1,1,0,1],"InvalidInput:y1"), ([0,1,0,1,0],"InvalidInput:h")],
        "annulus": [([0,1,1],"-"), ([1,2,1],"-"), ([1,1.000001,1],"-"),
                    ([1e-30,2e-30,1e-30],"-"), ([1e30,2e30,1e30],"-"),
                    ([-1,2,1],"InvalidInput:r_inner"), ([2,1,1],"InvalidInput:r_outer"), 
                    ([0,1,0],"InvalidInput:h")],
        "triangle": [([1,0,0,0,1,0,0,0,1],"-"), ([-1,-2,1,2,-2,1,2,3,1],"-"),
                     ([-2,-1,.1,2,-1,.1,0,2,.1],"-"), ([1,2,3,4,2,1,2,4,3],"-"),
                     ([1e-30,0,0,0,1e-30,0,0,0,1e-30],"-"),
                     ([1,0,0,0,1,0,1,1,0],"InvalidInput:p0"), ([0]*9,"InvalidInput:p0"),
                     ([1,0,0,1,0,0,0,1,0],"InvalidInput:p0")]}
    names = {"rectangle":"parallel_rectangle_offset", "annulus":"coaxial_annulus",
             "triangle":"triangle"}
    for dtype,suffix in ((np.float64,""), (np.float32,"_f32")):
        rows = []
        for kind,grid in grids.items():
            for raw,error in grid:
                a = list(map(dtype,raw))
                values = ["-"]*5
                if error == "-":
                    with mp.workdps(50):
                        o,scale = evaluate(kind,[mp.mpf(float(v)) for v in a],mp)
                        y,_ = evaluate(kind,a,np)
                        eps = mp.mpf(float(np.finfo(dtype).eps))
                        worst = float(abs(mp.mpf(float(y))-o)/(eps*scale))
                        k = 2**math.ceil(math.log2(max(16.,4*worst)))
                        x = integral(kind,a) if dtype == np.float64 else None
                        if x is not None:
                            assert abs(x-float(o)) <= 1e-6*float(scale), (kind,a,x,o)
                        values = [repr(float(o)),mp.nstr(o,30),repr(float(scale)),
                                  str(k),repr(x) if x is not None else "-"]
                fields = [f"sphere_to_{names[kind]}",*[repr(float(v)) for v in a]]
                rows.append("\t".join([*fields,*["-"]*(9-len(a)),error,*values]))
        header = (f"# generator: tools/oracle/gen_sphere_offset.py 1.0; date {date}; "
                  f"Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; O: 50 digits; "
                  "f32 inputs rounded before O; o nearest f64; o_dec 30 digits; "
                  "errors in argument order; "
                  "|y-o| <= k*eps*scale; eps=2^-52 or 2^-23; "
                  "scale=sum(abs(corner terms)) or abs(O); "
                  "k=power of two >= max(16,4*mirror error/(eps*scale)) per row; "
                  "X: scipy dblquad all value rows f64; |y-x| <= k*eps*scale+|x-o|; '-' absent\n")
        columns = ("function\t"+"\t".join(f"a{i}" for i in range(1,10))
                   +"\terror\to\to_dec\tscale\tk\tx\n")
        path = pathlib.Path(__file__).resolve().parents[2]/"tests"/"data"
        path /= f"sphere_offset{suffix}.tsv"
        path.write_text(header+columns+"\n".join(rows)+"\n",encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date",required=True)
    generate(parser.parse_args().date)
