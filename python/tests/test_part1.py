#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the ctypes API against native Rust results from the fixture runner."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
import unittest
from pathlib import Path

import pytest
import ricemath_viewfactor as vf
from ricemath_viewfactor import _functions, _native

CHECK = unittest.TestCase()

ROOT = Path(__file__).resolve().parents[2]


def test_public_api() -> None:
    """Given exports, when inspecting the stub, then names and parameters agree."""
    stub = ast.parse((ROOT / "python/ricemath_viewfactor/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in stub.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    for name in vf.__all__:
        if not (
            name
            in declarations
            | {
                alias.asname: alias
                for node in stub.body
                if isinstance(node, ast.ImportFrom)
                for alias in node.names
            }
        ):
            pytest.fail("ctypes contract mismatch")
        if inspect.isfunction(value := getattr(vf, name)):
            if not (
                list(inspect.signature(value).parameters)
                == [arg.arg for arg in declarations[name].args.args]
            ):
                pytest.fail("ctypes contract mismatch")
    if not (f'version = "{vf.__version__}"' in (ROOT / "Cargo.toml").read_text()):
        pytest.fail("ctypes contract mismatch")


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then both locations are named."""
    missing = tmp_path / "missing-library"
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_viewfactor"],
        env={**os.environ, "RICEMATH_VIEWFACTOR_LIB": str(missing)},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    if not (result.returncode != 0):
        pytest.fail("ctypes contract mismatch")
    if not ("LibraryNotFoundError" in result.stderr):
        pytest.fail("ctypes contract mismatch")
    if not (str(missing) in result.stderr):
        pytest.fail("ctypes contract mismatch")
    if not ("target/release" in result.stderr):
        pytest.fail("ctypes contract mismatch")


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", _functions.FUNCTIONS)
def test_rust_bits(name: str, *, single: bool) -> None:
    """Given Rust fixture results, when calling ctypes, then bits and errors agree."""
    number = {
        "parallel_rectangles": 1,
        "perpendicular_rectangles": 2,
        "coaxial_disks": 3,
        "disk_to_coaxial_annulus": 4,
        "cylinder_end_to_end": 5,
        "cylinder_end_to_side": 6,
        "cylinder_side_to_end": 7,
        "cylinder_side_to_self": 8,
        "element_to_parallel_rectangle": 20,
        "element_to_perpendicular_rectangle": 21,
        "element_to_coaxial_disk": 22,
        "element_to_sphere": 23,
        "parallel_rectangles_offset": 24,
        "coaxial_cylinders_outer_to_inner": 26,
        "coaxial_cylinders_inner_to_outer": 27,
        "coaxial_cylinders_outer_to_self": 28,
        "coaxial_cylinders_outer_to_end": 29,
        "annulus_to_coaxial_disk": 30,
        "annulus_to_coaxial_annulus": 31,
        "element_to_parallel_rectangle_offset": 32,
        "element_to_perpendicular_rectangle_offset": 33,
        "element_to_parallel_disk_offset": 34,
        "element_to_parallel_annulus_offset": 35,
        "perpendicular_rectangles_offset": 36,
    }[name]
    matched = successes = errors = 0
    for line in Path(os.environ["RICEMATH_VIEWFACTOR_RESULTS"]).read_text().splitlines():
        parts = line.split("\t")
        if parts[:3] != ["R", "f32" if single else "f64", str(number)]:
            continue
        _, _, _, _, arguments, results, status, field = parts
        args = [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in arguments.split(",")]
        if "rectangles_offset" in name:
            args = [vf.Rect(*args[:4]), vf.Rect(*args[4:8]), *args[8:]]
        function = getattr(vf, name + ("_f32" if single else ""))
        if int(status):
            # Rust wasm flattening omits rectangle positions; C preserves them.
            if "rectangles_offset" in name and field in ("r1", "r2", "z"):
                status = str((int(status) & 255) + 256 * ({"r1": 0, "r2": 1, "z": 2}[field] + 1))
            with pytest.raises(vf.ViewfactorError) as caught:
                function(*args)
            error = caught.value
            if not (
                (error.status, error.name, error.position)
                == (
                    int(status),
                    "" if field == "-" else field,
                    (int(status) >> 8) - 1 if int(status) >> 8 else None,
                )
            ):
                pytest.fail("ctypes contract mismatch")
            if not (isinstance(error, ValueError if error.kind == 1 else ArithmeticError)):
                pytest.fail("ctypes contract mismatch")
            if not (error.reason):
                pytest.fail("ctypes contract mismatch")
            errors += 1
        else:
            # Hex is from one Rust core run; f32 values are widened to f64 there.
            expected = struct.unpack("<d", bytes.fromhex(results)[::-1])[0]
            fmt = "<f" if single else "<d"
            if not (struct.pack(fmt, function(*args)) == struct.pack(fmt, expected)):
                pytest.fail("ctypes contract mismatch")
            successes += 1
        matched += 1
    if not (matched):
        pytest.fail("ctypes contract mismatch")
    if not (successes > 1):
        pytest.fail("ctypes contract mismatch")
    if not (errors):
        pytest.fail("ctypes contract mismatch")


def test_error_detail() -> None:
    """Given a bad radius, when calling, then the exception preserves C detail."""
    detail, out = _native.Detail(), ct.c_double()
    code = _native.LIB.rm_viewfactor_coaxial_disks(-1, 1, 1, ct.byref(out), ct.byref(detail))
    with pytest.raises(vf.InvalidInputError) as caught:
        vf.coaxial_disks(-1, 1, 1)
    if not ((caught.value.status, caught.value.reason) == (code, detail.reason.decode())):
        pytest.fail("ctypes contract mismatch")
