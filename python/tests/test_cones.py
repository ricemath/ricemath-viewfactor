# Copyright (c) 2026 Kevin J. Rice
"""Replay the cone and frustum rows of the Rust results through the Python package."""

import math
import os
import struct
from pathlib import Path

import pyrmathviewfactor as vf
import pytest

CONES = {
    45: "cone_lateral_to_base",
    46: "cone_lateral_to_lateral",
    47: "frustum_end_to_lateral",
    48: "frustum_lateral_to_end",
    49: "frustum_lateral_to_lateral",
}
F32_TOLERANCE = 1e-5


def decode(text: str) -> list[float]:
    """Decode Rust hexadecimal f64 bit patterns."""
    return [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in text.split(",") if v != "-"]


def rows(number: int) -> list[tuple[list[float], float]]:
    """Return the f64 value rows of one function from the Rust result file."""
    found = []
    for line in Path(os.environ["RICEMATH_VIEWFACTOR_RESULTS"]).read_text().splitlines():
        parts = line.split("\t")
        if parts[:3] == ["R", "f64", str(number)] and int(parts[6]) == 0:
            found.append((decode(parts[4]), decode(parts[5])[0]))
    return found


@pytest.mark.parametrize(("number", "name"), CONES.items())
def test_cone_bits(number: int, name: str) -> None:
    """Given Rust cone rows, when called in f64, then the bits agree; f32 stays close."""
    data = rows(number)
    assert len(data) >= 2
    for args, expected in data:
        assert struct.pack("<d", getattr(vf, name)(*args)) == struct.pack("<d", expected)
        single = getattr(vf, name + "_f32")(*args)
        assert math.isclose(single, expected, abs_tol=F32_TOLERANCE)


@pytest.mark.parametrize("name", CONES.values())
def test_cone_invalid_input(name: str) -> None:
    """Given a negative or NaN argument, when called, then an invalid-input error is raised."""
    count = 1 if name.startswith("cone_") else 3
    for suffix in ("", "_f32"):
        for bad in (-1.0, math.nan):
            with pytest.raises(vf.InvalidInputError):
                getattr(vf, name + suffix)(*[bad] * count)
