# Copyright (c) 2026 Kevin J. Rice
"""Check that the pyo3 module has each public function of the ctypes layer, with equal results."""

import ast
import inspect
import math
import re
import struct
from array import array, typecodes
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

import pyrmathviewfactor as vf
import pytest
from pyrmathviewfactor import _functions

ROOT = Path(__file__).resolve().parents[2]
CRATE = ROOT / "python/pyo3"
STUB = ROOT / "python/pyrmathviewfactor/_native_pyo3.pyi"
FIELDS = ["status", "kind", "kind_name", "name", "reason", "position"]
FIELDS += ["expected", "found", "index", "expected_value", "found_value"]
NAMES = sorted(n for n in vf.__all__ if n.removesuffix("_f32") in _functions.FUNCTIONS)
SPECIAL = {
    "parallel_rectangles_offset",
    "perpendicular_rectangles_offset",
    "summation_remainder",
    "shielded_plates_exchange",
    "sphere_to_triangle",
    "gray_enclosure_heat_flows",
    "polygon_view_factor",
}
SCALARS = [n for n in NAMES if n.removesuffix("_f32") not in SPECIAL]
# Small fixed inputs: each scalar function gets every tuple of its arity (some fail on purpose).
CANDIDATES = [
    (0.25, 1.0, 2.0, 3.0, 4.0),
    (1.0, 2.0, 3.0, 4.0, 5.0),
    (0.5, 0.5, 0.5, 0.5, 0.5),
    (1.0, 0.5, 0.25, 2.0, 1.5),
    (0.0, 1.0, 0.0, 1.0, 1.0),
    (math.nan, 1.0, 2.0, 3.0, 4.0),
    (-1.0, 1.0, 2.0, 3.0, 4.0),
]


def outcome(function: Callable, *args: object) -> tuple:
    """Return the result bits, or the error class name, text and fields."""
    try:
        value = function(*args)
    except (ValueError, ArithmeticError, TypeError, OverflowError) as error:
        fields = tuple(getattr(error, f, None) for f in FIELDS)
        return ("error", type(error).__name__, str(error), fields)
    if value is None:
        return ("none",)
    numbers = value if isinstance(value, tuple) else (value,)
    return ("value", b"".join(struct.pack("<d", v) for v in numbers))


def same(native: ModuleType, name: str, *args: object) -> bool:
    """Assert equal outcomes of the two layers; return True for a value."""
    ours, theirs = outcome(getattr(native, name), *args), outcome(getattr(vf, name), *args)
    assert ours == theirs, (name, args)
    return ours[0] == "value"


def parameters(function: Callable) -> list[tuple[str, object]]:
    """Return the parameter names and defaults in order."""
    return [(p.name, p.default) for p in inspect.signature(function).parameters.values()]


def test_each_public_name_exists(native: ModuleType) -> None:
    """Given both layers, when the public names are compared, then each ctypes name is in pyo3."""
    assert len(NAMES) == 2 * len(_functions.FUNCTIONS)
    assert [n for n in NAMES if not callable(getattr(native, n, None))] == []


def test_signatures_are_equal(native: ModuleType) -> None:
    """Given each function, when signatures are compared, then names, order, defaults agree."""
    for name in NAMES:
        assert parameters(getattr(native, name)) == parameters(getattr(vf, name)), name


def test_scalar_outputs_are_bit_equal(native: ModuleType) -> None:
    """Given f64 and f32 forms, when called with small inputs, then values and errors agree."""
    for name in SCALARS:
        arity = len(inspect.signature(getattr(vf, name)).parameters)
        results = [same(native, name, *c[:arity]) for c in CANDIDATES]
        assert any(results), f"{name}: no candidate gives a value"
        assert not all(results), f"{name}: no candidate gives an error"


def test_special_outputs_and_errors(native: ModuleType) -> None:
    """Given the rectangle, slice, point and count forms, when called, then both layers agree."""
    unit, far = vf.Rect(0.0, 1.0, 0.0, 1.0), vf.Rect(0.5, 2.0, 0.25, 1.5)
    for suffix in ("", "_f32"):
        assert same(native, "parallel_rectangles_offset" + suffix, unit, far, 1.0)
        same(native, "parallel_rectangles_offset" + suffix, unit, far, -1.0)
        assert same(native, "perpendicular_rectangles_offset" + suffix, unit, far)
        assert same(native, "summation_remainder" + suffix, [0.2, 0.3])
        same(native, "summation_remainder" + suffix, [0.7, 0.6])
        assert same(native, "shielded_plates_exchange" + suffix, 0.5, 0.6, 0.1, 2)
        same(native, "shielded_plates_exchange" + suffix, 0.5, 0.6, 0.1, -1)
        same(native, "shielded_plates_exchange" + suffix, 0.5, 0.6, 0.1, 1 << 32)
        same(native, "shielded_plates_exchange" + suffix, 2.0, 0.6, 0.1, 1)
        points = ([1.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0])
        assert same(native, "sphere_to_triangle" + suffix, *points)
        same(native, "sphere_to_triangle" + suffix, [1.0, 0.0], *points[1:])


def test_polygon_outputs_and_errors(native: ModuleType) -> None:
    """Given two parallel unit squares, when called, then both layers agree, errors too."""
    square = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]
    above = [[x, y, 1.0] for x, y, _ in square]
    for suffix in ("", "_f32"):
        assert same(native, "polygon_view_factor" + suffix, square, above)
        same(native, "polygon_view_factor" + suffix, square, [[0.0, 0.0]])
        same(native, "polygon_view_factor" + suffix, square, above, -1.0)
        same(native, "polygon_view_factor" + suffix, square, above, None, None, 1 << 32)


def enclosure_case(native: ModuleType, name: str, work_len: int) -> tuple:
    """Run both layers on a two-surface enclosure and return the copied heat flows."""
    flows = []
    for module in (native, vf):
        work, q = [0.0] * work_len, [0.0, 0.0]
        result = outcome(
            getattr(module, name),
            2,
            [0.0, 1.0, 0.5, 0.5],
            [1.0, 2.0],
            [0.5, 0.8],
            [100.0, 10.0],
            work,
            q,
        )
        flows.append((result, [struct.pack("<d", v) for v in work + q]))
    assert flows[0] == flows[1], (name, work_len)
    return flows[0]


def test_gray_enclosure(native: ModuleType) -> None:
    """Given an enclosure, when both layers solve it, then the flows and errors are equal."""
    for name in ("gray_enclosure_heat_flows", "gray_enclosure_heat_flows_f32"):
        results = [enclosure_case(native, name, k)[0][0] for k in range(10)]
        assert "none" in results
        assert "error" in results


def test_buffer_protocol_inputs(native: ModuleType) -> None:
    """Given bytes, array.array and memoryview, when passed as slices, then each is accepted."""
    values = [0.2, 0.3, 0.125]
    for suffix, code in (("", "d"), ("_f32", "f")):
        name = "summation_remainder" + suffix
        expected = getattr(vf, name)(values)
        packed = array(code, values)
        for given in (packed.tobytes(), packed, memoryview(packed), array("d", values)):
            assert struct.pack("<d", getattr(native, name)(given)) == struct.pack("<d", expected)
        wrong = array("w" if "w" in typecodes else "u", "abc")
        with pytest.raises(TypeError):
            getattr(vf, name)(wrong)
        with pytest.raises(TypeError):
            getattr(native, name)(wrong)


def test_stubs_match_module(native: ModuleType) -> None:
    """Given the .pyi stubs, when compared with the module, then each function has its stub."""
    stubs = {
        node.name: [a.arg for a in node.args.args]
        for node in ast.parse(STUB.read_text()).body
        if isinstance(node, ast.FunctionDef)
    }
    for name in NAMES:
        assert stubs[name] == [p for p, _ in parameters(getattr(native, name))], name


def test_crate_source_rules() -> None:
    """Given the crate, when searched, then no unsafe, no numpy, and the math runs detached."""
    sources = {p: p.read_text() for p in (CRATE / "src").glob("*.rs")}
    assert not any(re.search(r"\bunsafe\b", text) for text in sources.values())
    assert "numpy" not in (CRATE / "Cargo.toml").read_text()
    assert "numpy" not in (CRATE / "Cargo.lock").read_text()
    lines = (CRATE / "src/api.rs").read_text().splitlines()
    for k, line in enumerate(lines):
        call = re.search(r"(ricemath_viewfactor::[\w:]+|\$core)\(", line)
        if call:
            assert "allow_threads" in "".join(lines[max(0, k - 2) : k + 1]), line
