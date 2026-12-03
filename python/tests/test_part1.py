#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the Python API against C details and Rust core bit patterns."""

import ast
import ctypes as ct
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_viewfactor as vf
from ricemath_viewfactor import _functions, _native

ROOT = Path(__file__).resolve().parents[2]


def require(condition: object) -> None:
    """Check a contract even when Python runs with optimization enabled."""
    if not condition:
        pytest.fail("ctypes contract mismatch")


def test_public_api() -> None:
    """Given public exports, when inspecting stubs, then names and signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_viewfactor/__init__.pyi").read_text())
    declarations = {
        n.name: n for n in ast.walk(tree) if isinstance(n, (ast.FunctionDef, ast.alias))
    }
    for name in vf.__all__:
        require(name in declarations)
        if inspect.isfunction(value := getattr(vf, name)):
            require(
                list(inspect.signature(value).parameters)
                == [arg.arg for arg in declarations[name].args.args],
            )
    require(f'version = "{vf.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then both lookup locations appear."""
    missing = str(tmp_path / "missing-library")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_viewfactor"],
        env={**os.environ, "RICEMATH_VIEWFACTOR_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
        timeout=10,
    )
    require(
        result.returncode
        and all(s in result.stderr for s in ("LibraryNotFoundError", missing, "target/release")),
    )


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", _functions.FUNCTIONS)
def test_rust_bits(name: str, *, single: bool) -> None:
    """Given Rust results, when calling each precision, then bits and errors agree."""
    ids = (*range(3, 9), *range(20, 25), *range(26, 37))
    number = ids[list(_functions.FUNCTIONS).index(name)]
    successes = errors = 0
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
            with pytest.raises(vf.ViewfactorError) as caught:
                function(*args)
            error = caught.value
            require((error.kind, error.name) == (int(status) & 255, "" if field == "-" else field))
            require(isinstance(error, ValueError if error.kind == 1 else ArithmeticError))
            require(error.reason)
            errors += 1
        else:
            # Hex comes from one Rust core run; f32 results there are widened to f64.
            expected = struct.unpack("<d", bytes.fromhex(results)[::-1])[0]
            fmt = "<f" if single else "<d"
            require(struct.pack(fmt, function(*args)) == struct.pack(fmt, expected))
            successes += 1
    require(successes > 1 and errors)


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize(
    "name",
    ["coaxial_disks", "cylinder_end_to_end", "element_to_sphere", "parallel_rectangles_offset"],
)
def test_error_detail(name: str, *, single: bool) -> None:
    """Given invalid geometry, when called, then each module preserves C detail."""
    typ = ct.c_float if single else ct.c_double
    detail, out = _native.Detail(), typ()
    args = [-1] + [1] * (len(_functions.FUNCTIONS[name].split()) - 1)
    if "rectangles_offset" in name:
        args = [vf.Rect(1, 0, 0, 1), vf.Rect(0, 1, 0, 1), 1]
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
    e = caught.value
    require(
        (e.status, e.name, e.reason, e.position)
        == (code, detail.field.decode(), detail.reason.decode(), (code >> 8) - 1),
    )
