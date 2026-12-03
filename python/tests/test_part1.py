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


def require(condition: object) -> None:
    """Fail a contract check without relying on optimized-away assertions."""
    if not condition:
        pytest.fail("ctypes contract mismatch")


def test_public_api() -> None:
    """Given exports, when inspecting the stub, then names and parameters agree."""
    stub = ast.parse((ROOT / "python/ricemath_viewfactor/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in stub.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
    }
    for name in vf.__all__:
        require(
            name
            in declarations
            | {
                alias.asname: alias
                for node in stub.body
                if isinstance(node, ast.ImportFrom)
                for alias in node.names
            },
        )
        if inspect.isfunction(value := getattr(vf, name)):
            require(
                list(inspect.signature(value).parameters)
                == [arg.arg for arg in declarations[name].args.args],
            )
    require(f'version = "{vf.__version__}"' in (ROOT / "Cargo.toml").read_text())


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
    require(result.returncode != 0)
    require("LibraryNotFoundError" in result.stderr)
    require(str(missing) in result.stderr)
    require("target/release" in result.stderr)


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", _functions.FUNCTIONS)
def test_rust_bits(name: str, *, single: bool) -> None:
    """Given Rust fixture results, when calling ctypes, then bits and errors agree."""
    numbers = dict(
        zip(_functions.FUNCTIONS, (*range(3, 9), *range(20, 25), *range(26, 37)), strict=True),
    )
    number = numbers[name]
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
            require(
                (error.status, error.name, error.position)
                == (
                    int(status),
                    "" if field == "-" else field,
                    (int(status) >> 8) - 1 if int(status) >> 8 else None,
                ),
            )
            require(isinstance(error, ValueError if error.kind == 1 else ArithmeticError))
            require(error.reason)
            errors += 1
        else:
            # Hex is from one Rust core run; f32 values are widened to f64 there.
            expected = struct.unpack("<d", bytes.fromhex(results)[::-1])[0]
            fmt = "<f" if single else "<d"
            require(struct.pack(fmt, function(*args)) == struct.pack(fmt, expected))
            successes += 1
        matched += 1
    require(matched)
    require(successes > 1)
    require(errors)


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    ("name", "args"),
    [
        ("coaxial_disks", (-1, 1, 1)),
        ("cylinder_end_to_end", (-1, 1)),
        ("element_to_sphere", (-1, 1)),
        ("parallel_rectangles_offset", (vf.Rect(1, 0, 0, 1), vf.Rect(0, 1, 0, 1), 1)),
    ],
)
def test_error_detail(name: str, args: tuple, *, single: bool) -> None:
    """Given a bad radius, when calling, then the exception preserves C detail."""
    typ = ct.c_float if single else ct.c_double
    detail, out = _native.Detail(), typ()
    native_args = [
        ct.byref(_native.RECTS[typ](v.x0, v.x1, v.y0, v.y1)) if isinstance(v, vf.Rect) else v
        for v in args
    ]
    suffix = "_f32" if single else ""
    code = getattr(_native.LIB, "rm_viewfactor_" + name + suffix)(
        *native_args,
        ct.byref(out),
        ct.byref(detail),
    )
    with pytest.raises(vf.InvalidInputError) as caught:
        getattr(vf, name + suffix)(*args)
    error = caught.value
    require(
        (error.status, error.name, error.reason, error.position)
        == (code, detail.field.decode(), detail.reason.decode(), (code >> 8) - 1),
    )
