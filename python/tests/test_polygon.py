# Copyright (c) 2026 Kevin J. Rice
"""Replay tests/fixtures/polygon.tsv (read in place) through the Python package."""

from pathlib import Path

import pyrmathviewfactor as vf
import pytest

FIXTURE = Path(__file__).resolve().parents[2] / "tests/fixtures/polygon.tsv"


def points(text: str) -> list[list[float]]:
    """Split a row field of 3n numbers into n points."""
    v = [float(t) for t in text.split(" ")]
    return [v[i : i + 3] for i in range(0, len(v), 3)]


def rows() -> list[tuple[str, float, list, list, float]]:
    """Return the 22 reference rows: case, tolerance, polygon a, polygon b, F_ab."""
    lines = [s for s in FIXTURE.read_text().splitlines() if not s.startswith("#")][1:]
    out = []
    for line in lines:
        f = line.split("\t")
        out.append((f[1], float(f[2]), points(f[3]), points(f[4]), float(f[5])))
    return out


def test_fixture_rows() -> None:
    """Given the reference rows, when called in f64, then F_ab is within the row tolerance."""
    data = rows()
    assert len(data) == 22
    for case, tol, a, b, want in data:
        f_ab, f_ba, area_a, area_b, err = vf.polygon_view_factor(a, b)
        assert abs(f_ab - want) <= tol, case
        assert abs(f_ba * area_b - f_ab * area_a) <= 1e-12
        assert 0 <= err < 1e-8


def test_f32_squares() -> None:
    """Given two unit squares, when called in f32, then F_ab is near 0.19982."""
    case = rows()[0]
    assert abs(vf.polygon_view_factor_f32(case[2], case[3])[0] - case[4]) <= 2e-4


def test_invalid_input() -> None:
    """Given a polygon of two points, when called, then InvalidInputError is raised."""
    case = rows()[0]
    for name in ("polygon_view_factor", "polygon_view_factor_f32"):
        with pytest.raises(vf.InvalidInputError):
            getattr(vf, name)([[0, 0, 0], [1, 0, 0]], case[3])
        with pytest.raises(vf.InvalidInputError):
            getattr(vf, name)(case[2], case[3], flat_tol=0.0)
