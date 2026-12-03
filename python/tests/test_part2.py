# Copyright (c) 2026 Kevin J. Rice
"""Replay Rust core results through the remaining Python bindings."""

import os
import struct
from pathlib import Path
from unittest.mock import patch

import pytest
import ricemath_viewfactor as vf
from ricemath_viewfactor import _errors, _functions

NAMES = [
    "reciprocity",
    "parallel_rectangles",
    "perpendicular_rectangles",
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
    "summation_remainder",
    "two_surface_exchange",
    "reradiating_exchange",
    "shielded_plates_exchange",
    "gray_enclosure_heat_flows",
    "sphere_to_parallel_rectangle_offset",
    "sphere_to_coaxial_annulus",
    "sphere_to_triangle",
    "parallel_cylinders_unequal",
]
NUMBERS = (*range(3), *range(9, 20), 25, *range(37, 45))


def decode(text: str) -> list[float]:
    """Decode Rust hexadecimal f64 bit patterns, including widened f32 values."""
    return [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in text.split(",") if v != "-"]


def arguments(name: str, values: list[float]) -> list:
    """Restore slice and point arguments from the flat Rust replay format."""
    if name == "summation_remainder":
        return [values]
    if name == "sphere_to_triangle":
        return [values[i : i + 3] for i in (0, 3, 6)]
    if name == "shielded_plates_exchange":
        return [*values[:3], int(values[3])]
    if name == "gray_enclosure_heat_flows":
        n = int(values[0])
        end = 1 + n * n
        return [
            n,
            values[1:end],
            *[values[end + i * n : end + (i + 1) * n] for i in range(3)],
            [0.0] * (n * (n + 1)),
            [0.0] * n,
        ]
    return values


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(("name", "number"), zip(NAMES, NUMBERS, strict=True))
def test_rust_bits(name: str, number: int, *, single: bool) -> None:
    """Given Rust hex results, when calling Python, then bits and C errors agree."""
    successes = errors = 0
    for line in Path(os.environ["RICEMATH_VIEWFACTOR_RESULTS"]).read_text().splitlines():
        parts = line.split("\t")
        if parts[:3] != ["R", "f32" if single else "f64", str(number)]:
            continue
        _, _, _, _, inputs, results, status, field = parts
        args = arguments(name, decode(inputs))
        function = getattr(vf, name + ("_f32" if single else ""))
        if int(status):
            with (
                patch.object(_functions, "check", wraps=_errors.check) as checked,
                pytest.raises(vf.ViewfactorError) as caught,
            ):
                function(*args)
            code, detail = checked.call_args.args
            error = caught.value
            assert error.name == ("" if field == "-" else field)
            assert type(error) is _errors.ERRORS[code & 255]
            assert vars(error) == vars(vf.ViewfactorError(code, detail))
            assert error.status == code
            assert error.position == ((code >> 8) - 1 if code >> 8 else None)
            errors += 1
        else:
            result = function(*args)
            actual = args[-1] if name == "gray_enclosure_heat_flows" else [result]
            # Hex is from one Rust core run; f32 results are widened there to f64.
            fmt = "<f" if single else "<d"
            assert [struct.pack(fmt, v) for v in actual] == [
                struct.pack(fmt, v) for v in decode(results)
            ]
            successes += 1
    assert successes >= 2
    assert errors >= 1


@pytest.mark.parametrize("single", [False, True])
def test_buffer_and_count_edges(*, single: bool) -> None:
    """Given malformed buffers or counts, when called, then reject before unsafe access."""
    suffix = "_f32" if single else ""
    shield = getattr(vf, "shielded_plates_exchange" + suffix)
    for count in (-1, 2**32):
        with pytest.raises(OverflowError):
            shield(1, 1, 1, count)
    with pytest.raises(ValueError, match="three coordinates"):
        getattr(vf, "sphere_to_triangle" + suffix)([], [0, 0, 1], [1, 0, 1])
    for work, q, field, position in [([], [0], "work", 9), ([0, 0], [], "q", 11)]:
        with pytest.raises(vf.InvalidInputError) as caught:
            getattr(vf, "gray_enclosure_heat_flows" + suffix)(1, [1], [1], [1], [10], work, q)
        assert (caught.value.name, caught.value.position) == (field, position)
