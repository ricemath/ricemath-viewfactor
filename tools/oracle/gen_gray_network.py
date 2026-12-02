"""Generate gray network references and mirror-calibrated bounds; --date YYYY-MM-DD."""
import argparse
import math
import pathlib
import platform
from importlib import import_module
from collections.abc import Iterable

import numpy as np

mp = import_module("mpmath")
scipy = import_module("scipy")


def encode(values: Iterable) -> str:
    """Serialize a vector without rounding its binary input values."""
    return ",".join(repr(float(v)) for v in values)


def mirror(f: np.ndarray, a: np.ndarray, e: np.ndarray, b: np.ndarray) -> np.ndarray:
    """Mirror ascending partial-pivot elimination and back substitution in the input type."""
    n, one = len(a), f.dtype.type(1)
    w = np.zeros((n, n + 1), dtype=f.dtype)
    for i in range(n):
        for j in range(n):
            w[i, j] = (one if i == j else one * 0) - (one - e[i]) * f[i, j]
        w[i, n] = e[i] * b[i]
    for k in range(n):
        pivot = k + int(np.argmax(abs(w[k:, k])))
        w[[k, pivot]] = w[[pivot, k]]
        for i in range(k + 1, n):
            factor, w[i, k] = w[i, k] / w[k, k], 0
            for j in range(k + 1, n + 1):
                w[i, j] = w[i, j] - factor * w[k, j]
    for i in reversed(range(n)):
        rhs = w[i, n]
        for j in range(i + 1, n):
            rhs = rhs - w[i, j] * w[j, n]
        w[i, n] = rhs / w[i, i]
    return np.array([a[i] * (w[i, n] - sum((f[i, j] * w[j, n]
                     for j in range(n)), f.dtype.type(0))) for i in range(n)])


def generate(date: str, dtype: type[np.float32] | type[np.float64]) -> None:
    """Write 16 physical cases and named error cases using exact float inputs."""
    p = float(2 / mp.pi * (mp.log(mp.mpf(4) / 3) / 2
              + 2 * mp.sqrt(2) * mp.atan(1 / mp.sqrt(2)) - mp.pi / 2))
    t = (1 - p) / 4
    geometries = [([1, 1], [[0, 1], [1, 0]]),
                  ([3, 4, 5], [[0, 1/3, 2/3], [1/4, 0, 3/4], [2/5, 3/5, 0]]),
                  ([1, 1, 2, 2], [[0, p, 2*t, 2*t], [p, 0, 2*t, 2*t],
                                 [t, t, t, p+t], [t, t, p+t, t]]), ([1], [[1]])]
    rows = []
    for areas, factors in geometries:
        a, f = np.array(areas, dtype=dtype), np.array(factors, dtype=dtype)
        n = len(a)
        for mode in range(4):
            e = np.array([1 if mode == 0 else (1e-6 if mode == 3 else 0.2 + 0.15*i)
                          for i in range(n)], dtype=dtype)
            b = np.array([100 if mode == 2 else 1000 / (i+1) for i in range(n)], dtype=dtype)
            fm, am, em, bm = [[mp.mpf(float(v)) for v in v.flat] for v in (f, a, e, b)]
            matrix = mp.matrix([[int(i == j) - (1-em[i])*fm[i*n+j]
                                for j in range(n)] for i in range(n)])
            rhs = [em[i]*bm[i] for i in range(n)]
            radiosity = mp.lu_solve(matrix, rhs)
            o = [am[i]*(radiosity[i]-sum(fm[i*n+j]*radiosity[j] for j in range(n)))
                 for i in range(n)]
            xj = np.linalg.solve(np.eye(n)-(1-e.astype(float))[:, None]*f, e.astype(float)*b)
            x = a * (xj - f @ xj)
            scale = max(1.0, *(abs(float(v)) for v in o), *(float(v) for v in a*b))
            eps = float(np.finfo(dtype).eps)
            worst = max(abs(float(y)-float(z))/(eps*scale) 
                        for y, z in zip(mirror(f,a,e,b), o, strict=True))
            k = 2 ** math.ceil(math.log2(max(16, 4*worst)))
            assert max(abs(float(y)-float(z)) for y, z in zip(x, o, strict=True)) <= 1e-6*scale
            rows.append(["gray_enclosure_heat_flows", str(n), encode(f.flat), encode(a), encode(e),
                         encode(b), str(n*(n+1)), str(n), "-", encode(o), str(scale), 
                         str(k), encode(x)])
    for n, f, a, e, b, w, q, error in [
        (0,"","","","",0,0,"n"), (2,"0,1","1,1","1,1","1,0",6,2,"f"),
        (1,"nan","1","1","0",2,1,"f"), (1,"0.5","1","1","0",2,1,"f"),
        (1,"1","0","1","0",2,1,"area"), (1,"1","1","0","0",2,1,"emissivity"),
        (1,"1","1","1","-1",2,1,"eb"), (1,"1","1","1","0",1,1,"work"),
        (1,"1","1","1","0",2,0,"q"),
        (1,"1","1","1e-30","0",2,1,"NoValue"),
        (2,"0,1,1,0","1e30,1e30","1,1","1e30,0",6,2,"overflow")]:
        tag = "NoValue" if error in {"NoValue", "overflow"} else (
            "InvalidInput:"+error)
        if error == "overflow" and dtype != np.float32:
            continue
        rows.append(["gray_enclosure_heat_flows",str(n),f,a,e,b,str(w),str(q),tag,"-","-","-","-"])
    header = (f"# gen_gray_network.py 1.0; python {platform.python_version()}; date {date}; "
              f"dps 50; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}\n"
              "# O: mpmath lu_solve on float inputs; X: numpy.linalg.solve within 1e-6*scale.\n"
              "# Bound k*eps*scale per component; scale=max(1,max abs(O),max A*eb).\n"
              "# k=power of two >= max(16,4*mirror error/(eps*scale)); X bound adds abs(X-O).\n")
    path = pathlib.Path(__file__).resolve().parents[2] / "tests/data"
    name = "gray_network_f32.tsv" if dtype == np.float32 else "gray_network.tsv"
    (path / name).write_text(header + "function\tn\tf\tarea\temissivity\teb"
                             "\twork\tq\terror\to\tscale\tk\tx\n"
                             + "\n".join("\t".join(row) for row in rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 50
    for precision in (np.float64, np.float32):
        generate(parser.parse_args().date, precision)
