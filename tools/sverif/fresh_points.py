"""Write tests/sverif/generated/fresh_points.tsv: oracle values at inputs not in tests/fixtures/.

Usage: python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The oracle is tools/oracle/formulas.py (route O, mpmath at 50 digits). The inputs are chosen
here (inputs are not reference values); every value comes from the oracle. A point is dropped
when its inputs, rounded to f64 or to f32, equal an input row of a fixture file.
The X column stays `-`: no authorized upstream implementation is present.
--upstream-src is rejected explicitly rather than silently ignoring its argument.
Requires mpmath and scipy, like the imported oracle module; installs nothing.
"""

from __future__ import annotations

import argparse
import importlib
import struct
import sys
from datetime import UTC, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))

mp = importlib.import_module("mpmath")
fm = importlib.import_module("formulas")


def f32(x: float) -> float:
    """Round an input to binary32."""
    return struct.unpack("f", struct.pack("f", x))[0]


# function -> list of input tuples: inside the range, near each end, each side of a regime change.
POINTS: dict[str, list[tuple[float, ...]]] = {
    "reciprocity": [(0.3, 2.5, 4.0), (0.999, 1.0, 1.0001), (0.5, 3.0, 1.5001), (1e-9, 7.0, 0.5)],
    "summation_remainder": [(0.1, 0.2, 0.3), (0.25, 0.25, 0.25, 0.25), (0.9999, 1e-5), (0.4,)],
    "parallel_rectangles": [(1.3, 0.7, 1.1), (1e-3, 1e-3, 1.0), (50.0, 40.0, 0.5), (2.0, 2.0, 2.0)],
    "perpendicular_rectangles": [
        (1.3, 0.7, 1.1),
        (1e-3, 2.0, 1.0),
        (40.0, 30.0, 0.5),
        (2.0, 2.0, 2.0),
    ],
    "coaxial_disks": [(1.3, 0.7, 1.1), (1.0, 1.0, 1e-3), (1e-3, 1.0, 1.0), (1.0, 2.0, 1e3)],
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
    "crossed_strings": [(3.0, 1.0, 1.7), (2.0, 1.0, 100.0), (1.0, 1.0, 1.0), (2.0, 1.0, 0.5000001)],
    "parallel_strips": [(1.3, 1.1), (1.0, 1e-3), (1.0, 1e3), (2.0, 0.5)],
    "strips_common_edge": [(1.3, 0.7, 1.1), (1.0, 1.0, 0.001), (1.0, 2.0, 3.1), (1.0, 1.0, 1.57)],
    "parallel_strips_offset": [(1.3, 0.7, 0.9, 1.1), (1.0, 1.0, 1e-3, 1e-3), (1.0, 1.0, 50.0, 1.0)],
    "parallel_cylinders": [(1.3, 3.1), (1.0, 2.0000001), (1.0, 1e3)],
    "concentric_cylinders": [(0.3, 1.7), (1.0, 1.0000001), (1e-3, 1.0)],
    "plane_to_tube_row": [(1.3, 3.1), (1.0, 1.0000001), (1e-3, 1.0)],
    "strip_to_cylinder": [(0.5, 0.3, 1.7, 2.1), (0.5, -1.0, 1.0, 1.2), (1.0, 1e-3, 1e3, 3.0)],
    "element_to_parallel_rectangle": [(1.3, 0.7, 1.1), (1e-3, 1e-3, 1.0), (1e3, 1e3, 1.0)],
    "element_to_perpendicular_rectangle": [(1.3, 0.7, 1.1), (1e-3, 1.0, 1.0), (1e3, 1e3, 1.0)],
    "element_to_coaxial_disk": [(1.3, 1.1), (1e-3, 1.0), (1e3, 1.0)],
    "element_to_sphere": [(0.3, 1.7), (1.0, 1.0000001), (1e-3, 1.0)],
    "parallel_rectangles_offset": [
        (0, 1.3, 0, 0.7, 0.4, 1.9, 0.2, 1.2, 1.1),
        (0, 1, 0, 1, 1, 2, 0, 1, 1e-3),
        (0, 1, 0, 1, 30, 31, 30, 31, 1.0),
    ],
}


def oracle(name: str, a: tuple[float, ...]) -> mp.mpf | None:
    """Evaluate the independent closed form, without calling Rust."""
    v = [mp.mpf(x) for x in a]
    if name == "summation_remainder":
        return fm.o_summation_remainder(*v)
    return getattr(fm, "o_" + name)(*v)


def fixture_inputs(*, f32_file: bool) -> set[tuple[str, tuple[float, ...]]]:
    """Read the exact inputs of the selected fixture type."""
    path = ROOT / "tests" / "fixtures" / ("values_f32.tsv" if f32_file else "values.tsv")
    rows = [
        ln.rstrip("\n").split("\t")
        for ln in path.read_text().splitlines()
        if not ln.startswith("#")
    ]
    out = set()
    out.update((r[0], tuple(float(x) for x in r[1:10] if x != "-")) for r in rows[1:])
    return out


def main() -> None:
    """Generate reference values at 50 decimal digits."""
    with mp.workdps(50):
        run()


def run() -> None:
    """Write fresh oracle points and report unavailable upstream validation."""
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream-src", default=None)
    args = ap.parse_args()
    upstream = "none"
    if args.upstream_src is not None:
        ap.error("upstream source validation unavailable: PROVENANCE permits documentation only")
    fx64, fx32 = fixture_inputs(f32_file=False), fixture_inputs(f32_file=True)
    out = [
        (
            f"# generator: tools/sverif/fresh_points.py {datetime.now(UTC).date()} "
            f"mpmath {mp.__version__} upstream {upstream}"
        ),
        "# fresh inputs checked in both types; o: 17 significant digits; x: upstream or -",
        "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\ta8\ta9\to\tx",
    ]
    for name, pts in POINTS.items():
        for a in pts:
            if (name, a) in fx64 or (name, tuple(f32(x) for x in a)) in fx32:
                continue
            o = oracle(name, a)
            if o is None:
                continue
            cols = [repr(x) for x in a] + ["-"] * (9 - len(a))
            out.append("\t".join([name, *cols, mp.nstr(o, 17, min_fixed=-30, max_fixed=30), "-"]))
    dest = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text("\n".join(out) + "\n")


if __name__ == "__main__":
    main()
