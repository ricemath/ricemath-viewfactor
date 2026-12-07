"""Write tests/sverif/generated/fresh_points.tsv: oracle values at inputs not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]
The oracle is tools/oracle/formulas.py (route O, mpmath at 70 digits). The inputs are chosen
here (inputs are not reference values); every value comes from the oracle. A point is dropped
when its inputs, rounded to f64 or to f32, equal an input row of a fixture file.
X uses existing scipy quadrature and numpy solve routes; no upstream source is read.
--upstream-src is rejected explicitly rather than silently ignoring its argument.
Requires mpmath and scipy, like the imported oracle module; installs nothing.
"""

from __future__ import annotations

import argparse
import importlib
import math
import struct
import sys
from datetime import UTC, datetime
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
mp = importlib.import_module("mpmath")
fm = importlib.import_module("formulas")


def f32(x: float) -> float:
    """Round an input to binary32."""
    return struct.unpack("f", struct.pack("f", x))[0]


# function -> list of input tuples: inside the range, near each end, each side of a regime change.
POINTS: dict[str, list[tuple[float, ...]]] = {
    "reciprocity": [
        (0.3, 2.5, 4.0),
        (0.999, 1.0, 1.0001),
        (0.5, 3.0, 1.5001),
        (1e-9, 7.0, 0.5),
    ],
    "summation_remainder": [
        (0.1, 0.2, 0.3),
        (0.25, 0.25, 0.25, 0.25),
        (0.9999, 1e-5),
        (0.4,),
    ],
    "parallel_rectangles": [
        (1.3, 0.7, 1.1),
        (1e-3, 1e-3, 1.0),
        (50.0, 40.0, 0.5),
        (2.0, 2.0, 2.0),
    ],
    "perpendicular_rectangles": [
        (1.3, 0.7, 1.1),
        (1e-3, 2.0, 1.0),
        (40.0, 30.0, 0.5),
        (2.0, 2.0, 2.0),
    ],
    "coaxial_disks": [
        (1.3, 0.7, 1.1),
        (1.0, 1.0, 1e-3),
        (1e-3, 1.0, 1.0),
        (1.0, 2.0, 1e3),
    ],
    "disk_to_coaxial_annulus": [
        (1.3, 0.4, 0.9, 1.1),
        (1.0, 0.0001, 2.0, 0.5),
        (1.0, 0.5, 0.5000001, 2.0),
    ],
    "cylinder_end_to_end": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (0.5, 2.0)],
    "cylinder_end_to_side": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (0.5, 2.0)],
    "cylinder_side_to_end": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (0.5, 2.0)],
    "cylinder_side_to_self": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (0.5, 2.0)],
    "sphere_to_coaxial_disk": [(1.3, 1.1), (1e-3, 1.0), (1e3, 1.0), (1.0, 1.0)],
    "sphere_to_rectangle_corner": [(1.3, 0.7, 1.1), (1e-3, 1e-3, 1.0), (1e3, 1e3, 1.0)],
    "concentric_spheres": [(0.3, 1.7), (1.0, 1.0000001), (1e-3, 1.0)],
    "crossed_strings": [
        (3.0, 1.0, 1.7),
        (2.0, 1.0, 100.0),
        (1.0, 1.0, 1.0),
        (2.0, 1.0, 0.5000001),
    ],
    "parallel_strips": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (2.0, 0.5)],
    "strips_common_edge": [
        (1.3, 0.7, 1.1),
        (1.0, 1.0, 0.001),
        (1.0, 2.0, 3.1),
        (1.0, 1.0, 1.57),
    ],
    "parallel_strips_offset": [
        (1.3, 0.7, 0.9, 1.1),
        (1.0, 1.0, 1e-3, 1e-3),
        (1.0, 1.0, 50.0, 1.0),
    ],
    "parallel_cylinders": [(1.3, 3.1), (1.0, 2.0000001), (1.0, 1e3)],
    "concentric_cylinders": [(0.3, 1.7), (1.0, 1.0000001), (1e-3, 1.0)],
    "plane_to_tube_row": [(1.3, 3.1), (1.0, 1.0000001), (1e-3, 1.0)],
    "strip_to_cylinder": [
        (0.5, 0.3, 1.7, 2.1),
        (0.5, -1.0, 1.0, 1.2),
        (1.0, 1e-3, 1e3, 3.0),
    ],
    "element_to_parallel_rectangle": [
        (1.3, 0.7, 1.1),
        (1e-3, 1e-3, 1.0),
        (1e3, 1e3, 1.0),
    ],
    "element_to_perpendicular_rectangle": [
        (1.3, 0.7, 1.1),
        (1e-3, 1.0, 1.0),
        (1e3, 1e3, 1.0),
    ],
    "element_to_coaxial_disk": [(1.3, 1.1), (1e-3, 1.0), (1e3, 1.0)],
    "element_to_sphere": [(0.3, 1.7), (1.0, 1.0000001), (1e-3, 1.0)],
    "parallel_rectangles_offset": [
        (0, 1.3, 0, 0.7, 0.4, 1.9, 0.2, 1.2, 1.1),
        (0, 1, 0, 1, 1, 2, 0, 1, 1e-3),
        (0, 1, 0, 1, 30, 31, 30, 31, 1.0),
    ],
}
# Each added geometry has three different shapes, independently rounded in each type.
for j in range(3):
    t = 0.13 + 0.07 * j
    additions = {
        "annulus_to_coaxial_disk": (t, 1.37, 0.83 + j * 0.11, 1.19),
        "annulus_to_coaxial_annulus": (t, 1.37, 0.21, 0.83 + j * 0.11, 1.19),
        "element_to_parallel_rectangle_offset": (-0.73, 1.21, -0.19, 0.91 + t, 1.17),
        "element_to_perpendicular_rectangle_offset": (
            1.17,
            -0.73,
            1.21,
            0.19,
            0.91 + t,
        ),
        "element_to_parallel_disk_offset": (1.21 + t, 1.17, 0.73),
        "element_to_parallel_annulus_offset": (0.21, 1.21 + t, 1.17, 0.73),
        "sphere_to_parallel_rectangle_offset": (-0.73, 1.21, -0.19, 0.91 + t, 1.17),
        "sphere_to_coaxial_annulus": (0.21, 1.21 + t, 1.17),
        "sphere_to_triangle": (
            0.13,
            0.21,
            1.17,
            1.21,
            0.19,
            1.17,
            0.27,
            1.31 + t,
            1.17,
        ),
        "perpendicular_rectangles_offset": (
            0.13,
            1.21,
            -0.19,
            0.91 + t,
            0.21,
            1.37,
            -0.31,
            1.19,
        ),
        "parallel_cylinders_unequal": (0.73, 1.21 + t, 3.19),
        "two_surface_exchange": (0.73, 0.61, 1.21, 2.37, 0.41 + t),
        "reradiating_exchange": (0.73, 0.61, 1.21, 2.37, 0.41 + t),
        "shielded_plates_exchange": (0.73, 0.61, 0.41 + t, float(j + 1), 0.0),
        # n=2, flattened f, areas, emissivities, blackbody powers.
        "gray_enclosure_heat_flows": (
            0.5,
            0.5,
            0.25,
            0.75,
            1.21,
            2.42,
            0.73,
            0.61,
            713.0 + j * 31,
            219.0,
        ),
    }
    for name in ("outer_to_inner", "inner_to_outer", "outer_to_self", "outer_to_end"):
        additions["coaxial_cylinders_" + name] = (0.73, 1.21 + t, 1.37)
    for name, point in additions.items():
        POINTS.setdefault(name, []).append(point)
# Supplement existing points that may collide with fixture grids, preserving geometry.
for name, candidates in list(POINTS.items()):
    if name not in fm.O_TABLE:
        continue
    base = candidates[0]
    for factor in (1.03125, 1.09375, 1.15625):
        if name == "reciprocity":
            point = (base[0], base[1] * factor, base[2] * factor)
        elif name == "summation_remainder":
            point = tuple(v / factor for v in base)
        else:
            point = tuple(
                v if name == "strips_common_edge" and i == 2 else v * factor
                for i, v in enumerate(base)
            )
        candidates.append(point)

np = importlib.import_module("numpy")
scipy = importlib.import_module("scipy")
mirror = importlib.import_module("mirror")
modules = {
    name: importlib.import_module("gen_" + name)
    for name in (
        "annulus_pairs",
        "element_offset",
        "element_disk_offset",
        "sphere_offset",
        "perp_offset",
        "coaxial_cylinders",
        "unequal_tubes",
        "gray_exchange",
        "gray_network",
    )
}
gf = importlib.import_module("gen_fixtures")


def evaluate(name: str, a: list, dtype: type | None) -> tuple[list, object]:
    """O and component scales from the existing oracle; mirrors never call the crate."""
    m = mp if dtype is None else np
    if name in fm.O_TABLE:
        return original_values(name, a, dtype)
    if name.startswith("annulus_to_"):
        args = a if name.endswith("annulus") else [a[0], a[1], 0 * a[0], a[2], a[3]]
        disk = (
            fm.o_coaxial_disks
            if dtype is None
            else lambda *v: mirror.coaxial_disks(dtype, *v)
        )
        o, scale = modules["annulus_pairs"].terms(args, disk)
    elif name.startswith("coaxial_cylinders_"):
        index = modules["coaxial_cylinders"].NAMES.index(name)
        r, length = a[1] / a[0], a[2] / a[0]
        o = modules["coaxial_cylinders"].forms(r, length, m)[index]
        scale = max(abs(o), 1, length / r, r / length) * (r if index == 1 else 1)
    else:
        return extended_values(name, a, dtype)
    return [o], scale


def extended_values(name: str, a: list, dtype: type | None) -> tuple[list, object]:
    """Evaluate offset surfaces, tubes and exchange using the existing oracle modules."""
    m = mp if dtype is None else np
    if name.endswith("rectangle_offset") and name.startswith("element_"):
        o, scale = modules["element_offset"].corners(
            a, dtype, perpendicular="perpendicular" in name
        )
    elif name.startswith("element_to_parallel_"):
        return disk_values(name, a, dtype)
    elif name.startswith("sphere_to_"):
        kind = (
            "rectangle"
            if "rectangle" in name
            else ("triangle" if "triangle" in name else "annulus")
        )
        o, scale = modules["sphere_offset"].evaluate(kind, a, m)
    elif name == "perpendicular_rectangles_offset":
        ops = (
            (mp.hypot, mp.log, mp.atan)
            if dtype is None
            else (np.hypot, np.log, np.arctan)
        )
        o, scale = modules["perp_offset"].corner_sum(a, ops, m.pi)
    elif name == "parallel_cylinders_unequal":
        o, scale = modules["unequal_tubes"].closed_mp(*a) if dtype is None else (0, 0)
        if dtype is not None:
            o = modules["unequal_tubes"].mirror(*a)
    elif name in modules["gray_exchange"].NAMES:
        o, scale = modules["gray_exchange"].closed(
            modules["gray_exchange"].NAMES.index(name),
            a,
            mp.mpf if dtype is None else dtype,
        )
    else:
        return network_values(a, dtype)
    return [o], scale


def original_values(name: str, a: list, dtype: type | None) -> tuple[list, object]:
    """Evaluate the original formula/mirror and its prescribed cancellation scale."""
    o = fm.O_TABLE[name](*a) if dtype is None else getattr(mirror, name)(dtype, *a)
    scale = gf.scale_of(name, [mp.mpf(float(v)) for v in a], mp.mpf(float(o)))
    return [o], scale


def disk_values(name: str, a: list, dtype: type | None) -> tuple[list, object]:
    """Independent off-axis disk difference and its operation-order mirror."""
    annulus = "annulus" in name
    ri, ro, h, e = a if annulus else (0, *a)
    q = h * h + e * e
    disks = [
        (1 - (q - r * r) / mp.sqrt((h * h + (r - e) ** 2) * (h * h + (r + e) ** 2))) / 2
        for r in (ro, ri)
    ]
    o = (
        disks[0] - disks[1]
        if dtype is None
        else modules["element_disk_offset"].mirror(a, dtype, annulus=annulus)
    )
    scale = abs(o)
    return [o], scale


def network_values(a: list, dtype: type | None) -> tuple[list, object]:
    """Solve a two-surface network independently and keep component scale."""
    f, area, e, b = a[:4], a[4:6], a[6:8], a[8:10]
    if dtype is None:
        matrix = mp.matrix(
            [
                [int(i == j) - (1 - e[i]) * f[i * 2 + j] for j in range(2)]
                for i in range(2)
            ]
        )
        radiosity = mp.lu_solve(matrix, [e[i] * b[i] for i in range(2)])
        o = [
            area[i]
            * (radiosity[i] - sum(f[i * 2 + j] * radiosity[j] for j in range(2)))
            for i in range(2)
        ]
    else:
        o = modules["gray_network"].mirror(
            np.array(f).reshape(2, 2), np.array(area), np.array(e), np.array(b)
        )
    return list(o), max(1, *map(abs, o), *(v * w for v, w in zip(area, b, strict=True)))


def crosscheck(name: str, a: tuple[float, ...]) -> list[float] | None:
    """Independent X where existing scipy/numpy integral or solve routes are available."""
    if name in fm.X_TABLE:
        return [fm.X_TABLE[name](*a)]
    if name.startswith("annulus_to_"):
        args = a if name.endswith("annulus") else (a[0], a[1], 0, a[2], a[3])
        return [modules["annulus_pairs"].integral(args)]
    if name.startswith("sphere_to_") and name not in fm.O_TABLE:
        kind = (
            "rectangle"
            if "rectangle" in name
            else ("triangle" if "triangle" in name else "annulus")
        )
        return [modules["sphere_offset"].integral(kind, list(a))]
    return extended_crosscheck(name, a)


def extended_crosscheck(name: str, a: tuple[float, ...]) -> list[float] | None:
    """Remaining independent quadratures and network linear solves."""
    if name.startswith("element_to_") and name not in fm.O_TABLE:
        return [element_integral(name, a)]
    if name == "perpendicular_rectangles_offset":
        quad = importlib.import_module("scipy.integrate").quad

        def integrate(f: Callable[[float], float], lo: float, hi: float) -> float:
            """Integrate the visibility kernel in binary64."""
            return quad(f, float(lo), float(hi), epsabs=1e-12)[0]

        return [modules["perp_offset"].integral(list(a), integrate, math.log, math.pi)]
    if name.startswith("coaxial_cylinders_"):
        return [cylinder_integrals(a)[modules["coaxial_cylinders"].NAMES.index(name)]]
    if name == "parallel_cylinders_unequal":
        return [modules["unequal_tubes"].route_x(*a)]
    if name in modules["gray_exchange"].NAMES:
        kind = modules["gray_exchange"].NAMES.index(name)
        return [modules["gray_exchange"].radiosity(kind, list(a), high=False)]
    return network_crosscheck(name, a)


def network_crosscheck(name: str, a: tuple[float, ...]) -> list[float] | None:
    """Independent binary64 network solve, or an explicit unavailable result."""
    if name == "gray_enclosure_heat_flows":
        f = np.array(a[:4]).reshape(2, 2)
        area, e, b = (np.array(a[i : i + 2]) for i in (4, 6, 8))
        j = np.linalg.solve(np.eye(2) - (1 - e)[:, None] * f, e * b)
        return list(area * (j - f @ j))
    return None


def element_integral(name: str, a: tuple[float, ...]) -> float:
    """Independent scipy surface integral; no closed form or Rust call."""
    dblquad = importlib.import_module("scipy.integrate").dblquad
    if "rectangle" in name:
        perp = "perpendicular" in name
        x0, x1, y0, y1, c = (*a[1:], a[0]) if perp else a
        return dblquad(
            lambda y, x: (
                c * (y if perp else c) / (math.pi * (x * x + y * y + c * c) ** 2)
            ),
            x0,
            x1,
            y0,
            y1,
            epsabs=1e-12,
            epsrel=1e-12,
        )[0]
    ri, ro, h, e = a if "annulus" in name else (0, *a)
    return dblquad(
        lambda rho, phi: (
            h
            * h
            * rho
            / (math.pi * (h * h + e * e + rho * rho - 2 * e * rho * math.cos(phi)) ** 2)
        ),
        0,
        2 * math.pi,
        ri,
        ro,
        epsabs=1e-12,
        epsrel=1e-12,
    )[0]


def cylinder_integrals(a: tuple[float, ...]) -> list[float]:
    """Visible end-overlap integration, independent of lateral closed forms."""
    quad = importlib.import_module("scipy.integrate").quad
    r, h = a[1] / a[0], a[2] / a[0]
    f1e = (
        quad(
            lambda u: math.atan((math.sqrt(r * r - u * u) - math.sqrt(1 - u * u)) / h),
            0,
            1,
            epsabs=2e-12,
        )[0]
        / math.pi
    )
    ee = (
        2
        / (math.pi * (r * r - 1))
        * (
            2
            * quad(
                lambda y: (
                    (d := math.sqrt(r * r - y * y) - math.sqrt(1 - y * y))
                    - h * math.atan(d / h)
                ),
                0,
                1,
                epsabs=2e-12,
            )[0]
            + quad(
                lambda y: (d := 2 * math.sqrt(r * r - y * y)) - h * math.atan(d / h),
                1,
                r,
                epsabs=2e-12,
            )[0]
        )
    )
    f21 = (1 - 2 * f1e) / r
    # End area / outer lateral area, followed by enclosure closure.
    f2e = (1 - ee - f1e * 2 * h / (r * r - 1)) * (r * r - 1) / (2 * r * h)
    f22 = 1 - f21 - 2 * f2e
    return [f21, r * f21, f22, f2e]


def fixture_inputs(*, f32_file: bool) -> set[tuple[str, tuple[float, ...]]]:
    """Read every applicable reference table, including the nineteen added functions."""
    suffix = "_f32" if f32_file else ""
    paths = [ROOT / "tests" / "fixtures" / ("values" + suffix + ".tsv")]
    paths += sorted((ROOT / "tests" / "data").glob("*" + suffix + ".tsv"))
    out = set()
    convert = f32 if f32_file else float
    for path in paths:
        if not f32_file and path.stem.endswith("_f32"):
            continue
        lines = [
            line.split("\t")
            for line in path.read_text().splitlines()
            if line and not line.startswith("#")
        ]
        header = lines[0]
        for row in lines[1:]:
            record = dict(zip(header, row, strict=True))
            name = record["function"]
            if name == "gray_enclosure_heat_flows":
                args = [
                    v
                    for key in ("f", "area", "emissivity", "eb")
                    for v in record.get(key, "").split(",")
                    if v
                ]
            elif "r_inner" in record:
                args = [record[key] for key in ("r_inner", "r_outer", "l")]
            else:
                args = [
                    record[key]
                    for key in header
                    if key.startswith("a") and key[1:].isdigit() and record[key] != "-"
                ]
                # Older annulus-disk rows carry an unused fifth argument.
                if name == "annulus_to_coaxial_disk":
                    args = args[:4]
            try:
                out.add((name, tuple(convert(float(v)) for v in args)))
            except (ValueError, OverflowError):
                continue
    return out


def main() -> None:
    """Generate rounded-input references at 70 decimal digits with independent bounds."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    if args.upstream_src is not None:
        ap.error(
            "upstream source validation unavailable: PROVENANCE permits documentation only"
        )
    out = [
        (
            f"# generator: tools/sverif/fresh_points.py v2 {datetime.now(UTC).date()} "
            f"Python {sys.version.split()[0]} mpmath {mp.__version__} "
            f"numpy {np.__version__} scipy {scipy.__version__} dps=70"
        ),
        (
            "# Exact type-rounded inputs; O and scales from repository oracles; "
            "k from numpy mirror, never Rust."
        ),
        (
            "# Bound: k*eps*scale; k=power of two >= max(16,4*mirror error/(eps*scale)); "
            "coaxial minimum 32; unequal tubes minimum 64."
        ),
        (
            "# X: scipy integrals/numpy radiosity where available, retained only within "
            "1e-6*scale; '-' unavailable or dropped. X bound adds abs(X-O)."
        ),
        "function\ttype\targs\to\tscale\tk\tx",
    ]
    with mp.workdps(70), np.errstate(all="ignore"):
        for dtype, tag in ((np.float64, "f64"), (np.float32, "f32")):
            fixtures = fixture_inputs(f32_file=tag == "f32")
            for name, candidates in POINTS.items():
                seen = set()
                count = 0
                for raw in candidates:
                    a = tuple(float(dtype(v)) for v in raw)
                    if (name, a) in fixtures or a in seen:
                        continue
                    seen.add(a)
                    o, scale = evaluate(name, list(map(mp.mpf, a)), None)
                    if any(v is None for v in o):
                        continue
                    y, _ = evaluate(name, list(map(dtype, a)), dtype)
                    assert all(np.isfinite(v) for v in y), (name, tag, a, y)
                    eps = mp.mpf(float(np.finfo(dtype).eps))
                    worst = max(
                        abs(mp.mpf(float(v)) - w) / (eps * scale)
                        for v, w in zip(y, o, strict=True)
                    )
                    minimum = (
                        64
                        if name == "parallel_cylinders_unequal"
                        else (32 if name.startswith("coaxial_cylinders_") else 16)
                    )
                    k = 2 ** math.ceil(math.log2(max(minimum, 4 * float(worst))))
                    # Limit quadrature to moderate points; extreme routes can be ill-conditioned.
                    x = (
                        crosscheck(name, a)
                        if count < 3
                        and (
                            max(map(abs, a)) < 20 or name == "gray_enclosure_heat_flows"
                        )
                        else None
                    )
                    if x is not None and any(
                        abs(mp.mpf(float(v)) - w) > mp.mpf("1e-6") * scale
                        for v, w in zip(x, o, strict=True)
                    ):
                        x = None

                    def encode(values: list) -> str:
                        """Serialize generated numeric values."""
                        return ",".join(repr(float(v)) for v in values)

                    out.append(
                        "\t".join(
                            (
                                name,
                                tag,
                                encode(a),
                                encode(o),
                                repr(float(scale)),
                                str(k),
                                "-" if x is None else encode(x),
                            )
                        )
                    )
                    count += 1
                assert count >= 3, (name, tag, count)
    dest = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    dest.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
