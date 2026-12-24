# Copyright (c) 2026 Kevin J. Rice
"""Numbers with an uncertainty in the Python functions (features python_*.feature)."""

# pyright: reportArgumentType=false, reportCallIssue=false
# The tests pass wrong or test-class types on purpose.
import math
import os
import struct
import subprocess
import sys
import warnings
from pathlib import Path

import pyrmathviewfactor as vf
import pytest

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "tests/data/uncertain_reference.tsv"


class Lin:
    """Test class: first-order form with the attributes nominal and std_dev and the operators."""

    def __init__(self, nominal: float, coef: dict | None = None) -> None:
        """Keep the value and the coefficient of each independent source."""
        self.nominal, self.coef = nominal, coef or {}

    @classmethod
    def source(cls, nominal: float, std_dev: float) -> "Lin":
        """One independent measured number."""
        return cls(nominal, {object(): std_dev})

    @property
    def std_dev(self) -> float:
        """Standard deviation from the independent sources."""
        return math.sqrt(sum(c * c for c in self.coef.values()))

    def _lin(self, other: "Lin | float", sign: float) -> "Lin":
        coef = dict(self.coef)
        if isinstance(other, Lin):
            for key, c in other.coef.items():
                coef[key] = coef.get(key, 0.0) + sign * c
            return Lin(self.nominal + sign * other.nominal, coef)
        return Lin(self.nominal + sign * other, coef)

    def __add__(self, other: "Lin | float") -> "Lin":
        """Sum."""
        return self._lin(other, 1.0)

    __radd__ = __add__

    def __sub__(self, other: "Lin | float") -> "Lin":
        """Difference."""
        return self._lin(other, -1.0)

    def __mul__(self, k: float) -> "Lin":
        """Scale by a plain number."""
        return Lin(self.nominal * k, {key: c * k for key, c in self.coef.items()})

    __rmul__ = __mul__


class Bad(Lin):
    """A measured number whose std_dev is not valid."""

    def __init__(self, std_dev: float) -> None:
        """Keep the bad std_dev."""
        super().__init__(1.0)
        self.bad = std_dev

    @property
    def std_dev(self) -> float:  # type: ignore[override]
        """The bad value."""
        return self.bad


def rows() -> list[tuple[str, list[float], list[float], float]]:
    """Read the reference rows: name, inputs, std_devs, std_dev."""
    out = []
    for line in REFERENCE.read_text().splitlines()[1:]:
        name, xs, us, _grad, sd = line.split("\t")
        out.append(
            (
                name,
                [float(v) for v in xs.split(",")],
                [float(v) for v in us.split(",")],
                float(sd),
            )
        )
    return out


def plain_args(name: str, xs: list[float]) -> list:
    """Arguments of the plain call; rectangles are built from nine numbers."""
    if name == "parallel_rectangles_offset":
        return [vf.Rect(*xs[:4]), vf.Rect(*xs[4:8]), xs[8]]
    return [*xs, 2] if name == "shielded_plates_exchange" else xs


def uncertain_args(name: str, xs: list[float], us: list[float]) -> list:
    """The same call with each input as a measured number."""
    m = [Lin.source(x, u) for x, u in zip(xs, us, strict=True)]
    if name == "parallel_rectangles_offset":
        return [vf.Rect(*m[:4]), vf.Rect(*m[4:8]), m[8]]
    return [*m, 2] if name == "shielded_plates_exchange" else m


@pytest.mark.parametrize("row", rows(), ids=lambda r: r[0])
def test_reference_rows(row: tuple) -> None:
    """Given measured inputs, when run, then value bits equal the plain call and std_dev the row."""
    name, xs, us, sd = row
    if not hasattr(vf, name):
        pytest.skip("not in the Python package")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", vf.NearLimitWarning)
        result = getattr(vf, name)(*uncertain_args(name, xs, us))
    plain = getattr(vf, name)(*plain_args(name, xs))
    assert struct.pack("<d", result.nominal) == struct.pack("<d", plain)
    assert math.isclose(result.std_dev, sd, rel_tol=1e-9)


def test_correlation_kept() -> None:
    """Given one input used in two calls, when subtracted, then the combined derivative results."""
    x = Lin.source(1.0, 0.05)
    a, b = vf.cylinder_end_to_end(x, 2.5), vf.cylinder_end_to_end(x, 3.0)
    independent = math.hypot(a.std_dev, b.std_dev)
    assert not math.isclose((a - b).std_dev, independent, rel_tol=1e-6)
    assert (a - a).std_dev == 0.0


def test_near_limit_warning() -> None:
    """Given an input near its limit, when run, then NearLimitWarning names it."""
    with pytest.warns(vf.NearLimitWarning, match="r1"):
        result = vf.coaxial_disks(Lin.source(0.02, 0.015), 1.0, 1.0)
    assert result.std_dev > 0
    with pytest.raises(vf.InvalidInputError):
        vf.coaxial_disks(Lin.source(-0.2, 0.01), 1.0, 1.0)


def test_bad_std_dev_and_arrays() -> None:
    """Given a bad std_dev or an uncertain array, when run, then std_dev error or TypeError."""
    for bad in (-0.1, math.inf, math.nan):
        with pytest.raises(vf.InvalidInputError, match="std_dev"):
            vf.cylinder_end_to_end(Bad(bad), 2.5)
    with pytest.raises(TypeError):
        vf.summation_remainder([Lin.source(0.1, 0.01), 0.2])
    with pytest.raises(TypeError):
        vf.sphere_to_triangle(
            [Lin.source(0.0, 0.0), 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]
        )


def test_stub_overloads() -> None:
    """Given the stub, when read, then the plain signature is first and an overload follows."""
    text = (ROOT / "python/pyrmathviewfactor/__init__.pyi").read_text()
    plain = "@overload\ndef cylinder_end_to_end(r: f, h: f) -> f: ...\n@overload\n"
    assert plain + "def cylinder_end_to_end(r: f | _U, h: f | _U) -> _U: ..." in text


def test_plain_unchanged() -> None:
    """Given plain numbers, then no uncertainty library is loaded and the type error stays."""
    code = "import sys, pyrmathviewfactor as v; v.cylinder_end_to_end(1.0, 2.0); print('pyrmathuncertain' in sys.modules)"
    env = {**os.environ, "PYTHONPATH": str(Path(vf.__file__).parents[1])}
    out = subprocess.run(
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=True,
        env=env,
    )
    assert out.stdout.strip() == "False"
    with pytest.raises(Exception, match="argument") as info:
        vf.cylinder_end_to_end("x", 2.0)
    assert not isinstance(info.value, vf.ViewfactorError)
