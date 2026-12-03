#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Check the Python API against C details and Rust core bit patterns."""

import ast
import inspect
import os
import struct
import subprocess
import sys
from pathlib import Path
from unittest import TestCase
from unittest.mock import patch

import pytest
import ricemath_viewfactor as vf
from ricemath_viewfactor import _errors, _functions

ROOT = Path(__file__).resolve().parents[2]
require = TestCase().assertTrue


def test_public_api() -> None:
    """Given public exports, when inspecting stubs, then names and signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_viewfactor/__init__.pyi").read_text())
    names = {n.name for n in ast.walk(tree) if isinstance(n, (ast.FunctionDef, ast.alias))}
    require(set(vars(vf)["__all__"]) <= names)
    for node in (n for n in tree.body if isinstance(n, ast.FunctionDef)):
        actual = list(inspect.signature(getattr(vf, node.name)).parameters)
        require(actual == [arg.arg for arg in node.args.args])
    require(f'version = "{vf.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given a missing override, when importing, then both lookup locations appear."""
    missing = str(tmp_path / "missing-library")
    env = os.environ | {"RICEMATH_VIEWFACTOR_LIB": missing}
    opts = {"env": env, "capture_output": True, "text": True, "timeout": 10}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_viewfactor"],
        check=False,
        **opts,
    )
    require(
        result.returncode
        and all(s in result.stderr for s in ("LibraryNotFoundError", missing, "target/release")),
    )


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", ['coaxial_disks', 'disk_to_coaxial_annulus', 'cylinder_end_to_end', 'cylinder_end_to_side', 'cylinder_side_to_end', 'cylinder_side_to_self', 'element_to_parallel_rectangle', 'element_to_perpendicular_rectangle', 'element_to_coaxial_disk', 'element_to_sphere', 'parallel_rectangles_offset', 'coaxial_cylinders_outer_to_inner', 'coaxial_cylinders_inner_to_outer', 'coaxial_cylinders_outer_to_self', 'coaxial_cylinders_outer_to_end', 'annulus_to_coaxial_disk', 'annulus_to_coaxial_annulus', 'element_to_parallel_rectangle_offset', 'element_to_perpendicular_rectangle_offset', 'element_to_parallel_disk_offset', 'element_to_parallel_annulus_offset', 'perpendicular_rectangles_offset'])
def test_rust_bits(name: str, *, single: bool) -> None:
    """Given Rust results, when calling each precision, then bits and errors agree."""
    number = (*range(3, 9), *range(20, 25), *range(26, 37))[['coaxial_disks', 'disk_to_coaxial_annulus', 'cylinder_end_to_end', 'cylinder_end_to_side', 'cylinder_side_to_end', 'cylinder_side_to_self', 'element_to_parallel_rectangle', 'element_to_perpendicular_rectangle', 'element_to_coaxial_disk', 'element_to_sphere', 'parallel_rectangles_offset', 'coaxial_cylinders_outer_to_inner', 'coaxial_cylinders_inner_to_outer', 'coaxial_cylinders_outer_to_self', 'coaxial_cylinders_outer_to_end', 'annulus_to_coaxial_disk', 'annulus_to_coaxial_annulus', 'element_to_parallel_rectangle_offset', 'element_to_perpendicular_rectangle_offset', 'element_to_parallel_disk_offset', 'element_to_parallel_annulus_offset', 'perpendicular_rectangles_offset'].index(name)]
    successes = errors = 0
    for line in Path(os.environ["RICEMATH_VIEWFACTOR_RESULTS"]).read_text().splitlines():
        parts = line.split("\t")
        if parts[:3] != ["R", "f32" if single else "f64", str(number)]:
            continue
        _, _, _, _, arguments, results, status, field = parts
        scalars = [struct.unpack("<d", bytes.fromhex(v)[::-1])[0] for v in arguments.split(",")]
        args: list[float | vf.Rect] = [*scalars]
        if "rectangles_offset" in name:
            args = [vf.Rect(*scalars[:4]), vf.Rect(*scalars[4:8]), *scalars[8:]]
        function = getattr(vf, name + ("_f32" if single else ""))
        if int(status):
            checker = patch.object(_functions, "check", wraps=_errors.check)
            with checker as checked, pytest.raises(vf.ViewfactorError) as caught:
                function(*args)
            error = caught.value
            require(error.name == ("" if field == "-" else field))
            require(isinstance(error, ValueError if error.kind == 1 else ArithmeticError))
            code, detail = checked.call_args.args
            require(error.status == code and error.kind == (int(status) & 255))
            require(error.position == ((code >> 8) - 1 if code >> 8 else None))
            require(vars(error) == vars(vf.ViewfactorError(code, detail)))
            errors += 1
        else:
            # Hex comes from one Rust core run; f32 results there are widened to f64.
            expected = struct.unpack("<d", bytes.fromhex(results)[::-1])[0]
            fmt = "<f" if single else "<d"
            require(struct.pack(fmt, function(*args)) == struct.pack(fmt, expected))
            successes += 1
    require(successes > 1 and errors)
