# Copyright (c) 2026 Kevin J. Rice
"""Check type dispatch and table coverage for Python number forms."""

# The index examples are inputs, not reference values; the backend supplies the comparison.
import csv
import ctypes as ct
import inspect
import re
import struct
import subprocess
import sys
from collections.abc import Callable
from fractions import Fraction
from pathlib import Path

import pyrmathviewfactor as vf
import pytest
from pyrmathviewfactor import _common, _native, _number_forms

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as stream:
    ROWS = {row["function"]: row for row in csv.DictReader(stream, delimiter="\t")}


def test_large_integer_is_rejected() -> None:
    """Given an inexact integer, when a rounded form receives it, then it raises."""
    with pytest.raises((ValueError, OverflowError)):
        vf.concentric_spheres(2**53 + 1, 2**54)


def test_ratio_inputs() -> None:
    """Given exact inputs, when dispatched, then the rounded result matches plain floats."""
    assert vf.concentric_spheres(Fraction(1, 2), 1) == vf.concentric_spheres(0.5, 1.0)


def _arguments(name: str) -> tuple:
    """Translate each indexed example to the shapes of the existing Python binding."""
    text = ROWS[name]["example"].replace("_f64", "")
    numbers = [float(v) for v in re.findall(r"(?<![\w.])-?\d+(?:\.\d*)?(?:e[+-]?\d+)?", text)]
    if "rectangles_offset" in name:
        # Field names contain digits, so only parse the values after colons.
        coords = [float(v) for v in re.findall(r":\s*(-?\d+(?:\.\d*)?)", text)]
        return (vf.Rect(*coords[:4]), vf.Rect(*coords[4:8]), *numbers[len(coords) :])
    if name == "summation_remainder":
        return (numbers,)
    if name == "sphere_to_triangle":
        return ([1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0])
    if name == "polygon_view_factor":
        return (
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]],
        )
    if name == "gray_enclosure_heat_flows":
        return (1, [1.0], [1.0], [1.0], [10.0], [0.0, 0.0], [0.0])
    if name == "shielded_plates_exchange":
        numbers[-1] = int(numbers[-1])
    return tuple(numbers)


def _convert(value: object, convert: Callable) -> object:
    """Convert supported example shapes without changing integer counts."""
    if isinstance(value, vf.Rect):
        return vf.Rect(*[convert(v) for v in (value.x0, value.x1, value.y0, value.y1)])
    if isinstance(value, list):
        return [_convert(v, convert) for v in value]
    return convert(value) if isinstance(value, float) else value


def _outcome(function: Callable, args: tuple) -> tuple:
    """Compare result bits and error kinds, including examples invalid after truncation."""
    try:
        result = function(*args)
    except (ValueError, ArithmeticError) as error:
        return ("error", type(error).__name__)
    if isinstance(result, tuple):
        return tuple(struct.pack("d", v) for v in result)
    return (result,) if result is None else (struct.pack("d", result),)


def test_table_coverage() -> None:
    """Given the index, when coverage runs, then every Python form exists or has a reason."""
    page = (ROOT / "python/README.md").read_text(encoding="utf-8")
    exceptions = {}
    for line in page.splitlines():
        cells = line.strip("| ").split("|")
        if len(cells) == 3 and cells[2].strip():
            for function in re.findall(r"`(\w+)`", cells[0]):
                exceptions[function] = cells[1]
    assert set(_number_forms.FORMS) == set(_common.FUNCTIONS)
    for name, row in ROWS.items():
        if row["f64"] == "-":
            continue
        if name not in _number_forms.FORMS:
            assert "all" in exceptions.get(name, ""), name
            continue
        _, single, ratio = _number_forms.FORMS[name]
        for column, supported in (("f32", single), ("ratio", ratio), ("integer", ratio)):
            if row[column] != "-" and not supported:
                assert column in exceptions.get(name, ""), (name, column)
        assert row["f32"] != "-" or not single
        assert row["ratio"] != "-" or not ratio
        assert callable(getattr(vf, name))


@pytest.mark.parametrize("name", _number_forms.FORMS)
def test_plain_example(name: str) -> None:
    """Given the indexed example, when passed as floats, then backend bits do not change."""
    function = getattr(vf, name)
    assert _outcome(function, _arguments(name)) == _outcome(function.__wrapped__, _arguments(name))


@pytest.mark.parametrize("name", [n for n, (_, _, r) in _number_forms.FORMS.items() if r])
@pytest.mark.parametrize("kind", [Fraction, int])
def test_exact_input_example(name: str, kind: type) -> None:
    """Given an indexed scalar form, when exact inputs are used, then rounded results agree."""
    args = tuple(_convert(v, kind) for v in _arguments(name))
    plain = tuple(_convert(v, lambda x: float(kind(x))) for v in _arguments(name))
    assert _outcome(getattr(vf, name), args) == _outcome(getattr(vf, name).__wrapped__, plain)


@pytest.mark.parametrize("name", [n for n, (_, s, _) in _number_forms.FORMS.items() if s])
def test_float32_example(name: str) -> None:
    """Given an indexed f32 form, when all real inputs are float32, then narrow bits agree."""
    numpy = pytest.importorskip("numpy")
    args = tuple(_convert(v, numpy.float32) for v in _arguments(name))
    plain = tuple(_convert(v, lambda x: float(numpy.float32(x))) for v in _arguments(name))
    narrow = getattr(vf, name + "_f32").__wrapped__
    assert _outcome(getattr(vf, name), args) == _outcome(narrow, plain)


@pytest.mark.parametrize("name", [n for n, (_, _, r) in _number_forms.FORMS.items() if r])
def test_large_integer_each_form(name: str) -> None:
    """Given 2^53+1, when any rounded ratio form receives it, then it is rejected."""
    args = list(_arguments(name))
    args[0] = 2**53 + 1
    with pytest.raises((ValueError, OverflowError)):
        getattr(vf, name)(*args)


def test_mixed_inputs_and_keywords() -> None:
    """Given mixed types and keywords, when dispatched, then exact integers are checked."""
    assert vf.concentric_spheres(r_inner=Fraction(1, 2), r_outer=1.0) == 0.25
    assert vf.concentric_spheres(1, 2.0) == 0.25
    with pytest.raises(ValueError, match="exactly representable"):
        vf.concentric_spheres(2**53 + 1, float(2**54))


def test_bool_and_zero_denominator() -> None:
    """Given bool or a zero denominator, when called, then neither becomes a real input."""
    with pytest.raises(TypeError, match="bool"):
        vf.concentric_spheres(r_inner=True, r_outer=2.0)
    with pytest.raises(TypeError, match="bool"):
        vf.summation_remainder([True])
    with pytest.raises(ZeroDivisionError):
        vf.concentric_spheres(Fraction(1, 0), 2)


def test_float32_range() -> None:
    """Given a number above f32 range, when the narrow form receives it, then it raises."""
    with pytest.raises(OverflowError, match="range of f32"):
        vf.concentric_spheres_f32(1.0, 1e40)


def test_numpy_is_optional() -> None:
    """Given a fresh interpreter, when a plain function runs, then numpy stays unloaded."""
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import sys, pyrmathviewfactor as v; "
                "v.concentric_spheres(1.0, 2.0); assert 'numpy' not in sys.modules"
            ),
        ],
        check=False,
        capture_output=True,
        text=True,
        timeout=5,
    )
    assert result.returncode == 0, result.stderr


def test_dispatch_keeps_signature() -> None:
    """Given dispatch wrappers, when inspected, then existing parameter names are kept."""
    for name in _number_forms.FORMS:
        function = getattr(vf, name)
        assert inspect.signature(function) == inspect.signature(function.__wrapped__)


@pytest.mark.parametrize("name", [n for n, (_, _, r) in _number_forms.FORMS.items() if r])
def test_ratio_matches_c(name: str) -> None:
    """Given exact inputs, when Python and C ratio forms run, then result bits agree."""

    class Ratio(ct.Structure):
        """The two signed integer fields of the public C ratio ABI."""

        _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]

    args = _arguments(name)
    real_names = _number_forms.FORMS[name][0]
    parameters = inspect.signature(getattr(vf, name)).parameters
    types = [Ratio if p in real_names else ct.c_uint32 for p in parameters]
    native = ct.CFUNCTYPE(ct.c_int32, *types, ct.POINTER(ct.c_double), ct.POINTER(_native.Detail))(
        ("rm_viewfactor_" + name + "_ratio", _native.LIB)
    )
    values = [Fraction(v) if p in real_names else v for p, v in zip(parameters, args, strict=True)]
    converted = [
        Ratio(v.numerator, v.denominator) if isinstance(v, Fraction) else v for v in values
    ]
    result, detail = ct.c_double(), _native.Detail()
    assert native(*converted, ct.byref(result), ct.byref(detail)) == 0
    assert struct.pack("d", getattr(vf, name)(*values)) == struct.pack("d", result.value)


def test_mixed_float32_uses_plain() -> None:
    """Given mixed precisions, when dispatched, then the float64 backend supplies the bits."""
    numpy = pytest.importorskip("numpy")
    function = vf.parallel_rectangles
    args = (numpy.float32(0.3), 0.7, 1.0)
    assert function(*args).hex() == inspect.unwrap(function)(float(args[0]), 0.7, 1.0).hex()


def test_integer_buffers_keep_outputs() -> None:
    """Given integer input arrays, when solving, then the original output buffers are filled."""
    work, q = [0.0, 0.0], [0.0]
    vf.gray_enclosure_heat_flows(1, [1], [1], [1], [10], work, q)
    assert q == [0.0]
    assert work != [0.0, 0.0]


def test_float32_array() -> None:
    """Given a float32 array, when passed as a list input, then the f32 backend runs."""
    numpy = pytest.importorskip("numpy")
    values = numpy.array([0.1, 0.2], dtype=numpy.float32)
    actual = vf.summation_remainder(values)
    expected = vf.summation_remainder_f32([float(v) for v in values])
    assert actual.hex() == expected.hex()
