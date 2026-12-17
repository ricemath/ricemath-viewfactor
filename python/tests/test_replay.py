# Copyright (c) 2026 Kevin J. Rice
"""Replay every native fixture result line through the Python package with equal bits."""

import os
import struct
from pathlib import Path

import pyrmathviewfactor as vf
import pytest

VARIABLE = "RICEMATH_VIEWFACTOR_RESULTS"
MAX_REPORTED = 10
FIELDS = 8

# Function numbers of the result file, in order.
NAMES = [
    "reciprocity",
    "parallel_rectangles",
    "perpendicular_rectangles",
    "coaxial_disks",
    "disk_to_coaxial_annulus",
    "cylinder_end_to_end",
    "cylinder_end_to_side",
    "cylinder_side_to_end",
    "cylinder_side_to_self",
    "sphere_to_coaxial_disk",
    "sphere_to_rectangle_corner",
    "concentric_spheres",
    "crossed_strings",
    "parallel_strips",
    "strips_common_edge",
    "parallel_strips_offset",
    "parallel_cylinders",
    "concentric_cylinders",
    "plane_to_tube_row",
    "strip_to_cylinder",
    "element_to_parallel_rectangle",
    "element_to_perpendicular_rectangle",
    "element_to_coaxial_disk",
    "element_to_sphere",
    "parallel_rectangles_offset",
    "summation_remainder",
    "coaxial_cylinders_outer_to_inner",
    "coaxial_cylinders_inner_to_outer",
    "coaxial_cylinders_outer_to_self",
    "coaxial_cylinders_outer_to_end",
    "annulus_to_coaxial_disk",
    "annulus_to_coaxial_annulus",
    "element_to_parallel_rectangle_offset",
    "element_to_perpendicular_rectangle_offset",
    "element_to_parallel_disk_offset",
    "element_to_parallel_annulus_offset",
    "perpendicular_rectangles_offset",
    "two_surface_exchange",
    "reradiating_exchange",
    "shielded_plates_exchange",
    "gray_enclosure_heat_flows",
    "sphere_to_parallel_rectangle_offset",
    "sphere_to_coaxial_annulus",
    "sphere_to_triangle",
    "parallel_cylinders_unequal",
]

# One entry per function: how the flat float list maps to the package arguments.
# Layout "flat": all floats; "int3": float list with an integer at position 3;
# "list": one list; "points": three points; "rects": two rectangles (then optional float);
# "gray": count, matrix, three lists, then the package's own work and result buffers.
TABLE = dict.fromkeys(NAMES, "flat")
TABLE.update(
    shielded_plates_exchange="int3",
    summation_remainder="list",
    sphere_to_triangle="points",
    parallel_rectangles_offset="rects",
    perpendicular_rectangles_offset="rects",
    gray_enclosure_heat_flows="gray",
)


def results_path() -> Path:
    """Path of the native result file; fail, never skip, when the variable is unset."""
    value = os.environ.get(VARIABLE)
    if not value:
        pytest.fail(f"{VARIABLE} is not set: it names the native result file")
    return Path(value)


def read_table(path: Path) -> tuple[list[list[str]], int | None]:
    """Split the file into the `R` lines (as fields) and the count of the `END` line."""
    rows: list[list[str]] = []
    end = None
    # Split on the newline only: `splitlines` also splits on other control characters that a
    # detail field may hold, which made a good line look bad.
    for line in path.read_bytes().decode("latin-1").split("\n"):
        parts = line.split("\t")
        if line.startswith("END "):
            end = int(line[4:])
        elif parts[0] == "R" and len(parts) == FIELDS:
            rows.append(parts)
        elif line:
            pytest.fail(f"bad line in {path}: {line[:80]}")
    return rows, end


def decode(text: str) -> list[float]:
    """Decode a comma list of 16-digit hex bit patterns (`-` is empty)."""
    if text == "-":
        return []
    return [struct.unpack(">d", bytes.fromhex(v))[0] for v in text.split(",")]


def bits(values: list[float]) -> list[str]:
    """Bit patterns of floats, so a NaN compares by its bits."""
    return [struct.pack(">d", v).hex() for v in values]


def arguments(name: str, values: list[float]) -> list:
    """Package arguments from the flat argument list of a result line."""
    layout = TABLE[name]
    if layout == "int3":
        return [*values[:3], int(values[3])]
    if layout == "list":
        return [values]
    if layout == "points":
        return [values[i : i + 3] for i in (0, 3, 6)]
    if layout == "rects":
        rects = [vf.Rect(*values[i : i + 4]) for i in (0, 4)]
        return [*rects, *values[8:]]
    if layout == "gray":
        n = int(values[0])
        end = 1 + n * n
        lists = [values[end + i * n : end + (i + 1) * n] for i in range(3)]
        return [n, values[1:end], *lists, [0.0] * (n * (n + 1)), [0.0] * n]
    return values


def replay(parts: list[str]) -> tuple[int, list[float], str]:
    """Call the package for one `R` line: status, result floats, detail field (`-` if none)."""
    _, kind, number, _, inputs, _, _, _ = parts
    name = NAMES[int(number)]
    function = getattr(vf, name + ("_f32" if kind == "f32" else ""))
    args = arguments(name, decode(inputs))
    try:
        result = function(*args)
    except vf.ViewfactorError as error:
        return error.status & 255, [], error.name or "-"
    return 0, (args[-1] if TABLE[name] == "gray" else [result]), "-"


def difference(parts: list[str]) -> str | None:
    """Text of the first difference between a native line and the package, or None."""
    # Cone and frustum numbers belong to the C and wasm bindings, not this package.
    if int(parts[2]) >= len(NAMES):
        return None
    status, values, field = replay(parts)
    # The argument position in the bits above the kind byte depends on the argument order of
    # the caller (the native module and the C library list some arguments differently), so
    # both sides compare the kind byte and the field name.
    want_status, want_bits, want_field = int(parts[6]) & 255, parts[5], parts[7]
    want = [] if want_bits == "-" else want_bits.split(",")
    got = (status, bits(values), field)
    if got == (want_status, want, want_field):
        return None
    return (
        f"{parts[3]} {parts[1]} f{parts[2]}: native {want_status} {want_field} {want}, python {got}"
    )


def test_fixture_rows_replay() -> None:
    """Given the native result file, when replayed, then status, bits and detail field agree."""
    rows, _ = read_table(results_path())
    found = [d for parts in rows if (d := difference(parts)) is not None]
    assert not found, f"{len(found)} differences, first {MAX_REPORTED}:\n" + "\n".join(
        found[:MAX_REPORTED]
    )


def test_every_function_covered() -> None:
    """Given the file, then every function has a table entry and the R count equals END."""
    rows, end = read_table(results_path())
    assert end == len(rows), f"END says {end}, {len(rows)} R lines read"
    assert set(TABLE) == set(NAMES)
    assert all(hasattr(vf, name) and hasattr(vf, name + "_f32") for name in TABLE)
    seen = {int(parts[2]) for parts in rows}
    missing = [name for number, name in enumerate(NAMES) if number not in seen]
    assert not missing, f"no R line for {missing}"


def test_layer_in_use() -> None:
    """Given RICEMATH_VIEWFACTOR_BACKEND (the wheel step sets pyo3), then that layer replays."""
    want = os.environ.get("RICEMATH_VIEWFACTOR_BACKEND")
    if want is None:
        pytest.skip("RICEMATH_VIEWFACTOR_BACKEND is not set: any layer may replay")
    assert want == vf.BACKEND
    if want == "pyo3":
        assert vf.reciprocity.__module__ == "pyrmathviewfactor._native_pyo3"
        assert vf.reciprocity_f32.__module__ == "pyrmathviewfactor._native_pyo3"
