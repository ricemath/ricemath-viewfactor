"""Check the ctypes API against native Rust results from the fixture runner."""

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


def test_public_api() -> None:
    """Given exports, when inspecting the stub, then names and parameters agree."""
    stub = ast.parse((ROOT / "python/ricemath_viewfactor/__init__.pyi").read_text())
    declarations = {node.name: node for node in stub.body if hasattr(node, "name")}
    for name in vf.__all__:
        assert name in declarations
        if inspect.isfunction(value := getattr(vf, name)):
            assert list(inspect.signature(value).parameters) == [
                arg.arg for arg in declarations[name].args.args
            ]
    assert f'version = "{vf.__version__}"' in (ROOT / "Cargo.toml").read_text()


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
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert str(missing) in result.stderr
    assert "target/release" in result.stderr


@pytest.mark.parametrize("single", [False, True])
@pytest.mark.parametrize("name", _functions.FUNCTIONS)
def test_rust_bits(name: str, *, single: bool) -> None:
    """Given Rust fixture results, when calling ctypes, then bits and errors agree."""
    number = _functions.NUMBERS[name]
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
            with pytest.raises(vf.ViewfactorError) as caught:
                function(*args)
            error = caught.value
            assert (error.status, error.name, error.position) == (
                int(status), "" if field == "-" else field,
                (int(status) >> 8) - 1 if int(status) >= 256 else None,
            )
            assert isinstance(error, ValueError if error.kind == 1 else ArithmeticError)
            assert error.reason
            errors += 1
        else:
            # Hex is from one Rust core run; f32 values are widened to f64 there.
            expected = struct.unpack("<d", bytes.fromhex(results)[::-1])[0]
            fmt = "<f" if single else "<d"
            assert struct.pack(fmt, function(*args)) == struct.pack(fmt, expected)
            successes += 1
        matched += 1
    assert matched and successes >= 2 and errors


def test_error_detail() -> None:
    """Given a bad radius, when calling, then the exception preserves C detail."""
    detail, out = _native.Detail(), ct.c_double()
    code = _native.LIB.rm_viewfactor_coaxial_disks(-1, 1, 1, ct.byref(out), ct.byref(detail))
    with pytest.raises(vf.InvalidInputError) as caught:
        vf.coaxial_disks(-1, 1, 1)
    assert (caught.value.status, caught.value.reason) == (code, detail.reason.decode())
