# Copyright (c) 2026 Kevin J. Rice
"""Check the pyo3 module: package layout, exception classes and the error map."""

import importlib
import json
import math
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from types import ModuleType

import pyrmathviewfactor as vf
import pytest
from pyrmathviewfactor import _errors, _native

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python/pyo3"
FIELDS = ["expected", "found", "index", "expected_value", "found_value"]
# Inputs that fail in the core: each gives a different C status or position.
FAILING = [
    (math.nan, 1.0, 2.0),
    (1.5, 1.0, 2.0),
    (0.25, -1.0, 2.0),
    (0.25, 1.0, math.inf),
    (0.1, 1_000_000.0, 1.0),
]


def native() -> ModuleType:
    """Import the pyo3 module from the directory that the gate names (a development install)."""
    where = os.environ.get("RICEMATH_VIEWFACTOR_PYO3")
    if not where:
        pytest.skip("RICEMATH_VIEWFACTOR_PYO3 is not set (the pyo3 step of the gate sets it)")
    if where not in vf.__path__:
        vf.__path__.append(where)
    return importlib.import_module("pyrmathviewfactor._native_pyo3")


def caught(function: object, *args: float) -> Exception:
    """Return the exception that a call raises."""
    try:
        function(*args)
    except (ValueError, ArithmeticError) as error:
        return error
    pytest.fail(f"no exception for {args}")


def test_root_workspace_excludes_pyo3() -> None:
    """Given the root Cargo.toml, when cargo metadata runs, then python/pyo3 is no member."""
    assert shutil.which("cargo")
    opts = {"cwd": ROOT, "capture_output": True, "text": True, "timeout": 50}
    out = subprocess.run(
        [
            sys.executable,
            "-I",
            "-c",
            (
                "import shutil, subprocess; "
                "subprocess.run([shutil.which('cargo'), 'metadata', '--offline', '--no-deps', "
                "'--format-version', '1'], check=True)"
            ),
        ],
        check=True,
        **opts,
    ).stdout
    members = {Path(p["manifest_path"]).parent for p in json.loads(out)["packages"]}
    assert members == {ROOT, ROOT / "capi", ROOT / "wasm"}
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
    assert root["members"] == ["capi", "wasm"]
    assert root["exclude"] == ["python/pyo3"]


def test_pyo3_manifest() -> None:
    """Given python/pyo3/Cargo.toml, when read, then cdylib, one pinned pyo3, equal lints."""
    manifest = tomllib.loads((PACKAGE / "Cargo.toml").read_text())
    root = tomllib.loads((ROOT / "Cargo.toml").read_text())
    assert manifest["lib"]["crate-type"] == ["cdylib"]
    assert manifest["lib"]["name"] == "_native_pyo3"
    pyo3 = manifest["dependencies"]["pyo3"]
    assert re.fullmatch(r"=\d+\.\d+\.\d+", pyo3["version"])
    assert set(pyo3["features"]) == {"abi3-py311", "extension-module"}
    assert manifest["workspace"]["lints"] == root["workspace"]["lints"]
    assert manifest["lints"] == {"workspace": True}
    lock = (PACKAGE / "Cargo.lock").read_text()
    assert f'name = "pyo3"\nversion = "{pyo3["version"][1:]}"' in lock


def test_no_unsafe_and_no_numpy() -> None:
    """Given the crate source, when searched, then no unsafe block and no numpy dependency."""
    for path in sorted((PACKAGE / "src").rglob("*.rs")):
        assert not re.search(r"\bunsafe\b", path.read_text()), path
    for name in ("Cargo.toml", "Cargo.lock"):
        assert "numpy" not in (PACKAGE / name).read_text()


def test_import() -> None:
    """Given the module in a development install, when imported, then the import succeeds."""
    module = native()
    assert module.__name__ == "pyrmathviewfactor._native_pyo3"


def test_classes_equal() -> None:
    """Given _errors.py, when each class is compared, then names, bases and statuses are equal."""
    module = native()
    assert module.KINDS == _errors.KINDS
    assert [b.__name__ for b in module.ViewfactorError.__bases__] == ["Exception"]
    assert _errors.ViewfactorError.__bases__ == module.ViewfactorError.__bases__
    assert sorted(module.ERRORS) == sorted(_errors.ERRORS)
    for status, ours in module.ERRORS.items():
        theirs = _errors.ERRORS[status]
        assert ours.__name__ == theirs.__name__
        assert getattr(module, ours.__name__) is ours
        assert ours.__bases__[0] is module.ViewfactorError
        assert ours.__bases__[1:] == theirs.__bases__[1:]
        assert [b.__name__ for b in ours.__mro__] == [b.__name__ for b in theirs.__mro__]


def test_fields_equal() -> None:
    """Given an exception of each layer, when the fields are listed, then they are equal."""
    module = native()
    theirs = _errors.ERRORS[1](1, _native.Detail())
    ours = caught(vars(module)["_reciprocity"], *FAILING[0])
    assert sorted(vars(ours)) == sorted(vars(theirs))
    assert set(FIELDS) <= set(vars(ours))


@pytest.mark.parametrize("args", FAILING)
def test_error_map(args: tuple[float, float, float]) -> None:
    """Given a C status, when the Rust error is raised, then class, message and fields agree."""
    module = native()
    theirs = caught(vf.reciprocity, *args)
    ours = caught(vars(module)["_reciprocity"], *args)
    assert isinstance(theirs, _errors.ViewfactorError)
    assert isinstance(ours, module.ViewfactorError)
    assert module.ERRORS[ours.kind].__name__ == type(theirs).__name__
    assert _errors.ERRORS[ours.kind] is type(theirs)
    assert type(ours).__name__ == type(theirs).__name__
    assert str(ours) == str(theirs)
    assert vars(ours) == vars(theirs)


def test_success_value() -> None:
    """Given valid inputs, when called through both layers, then the values are equal."""
    module = native()
    assert vars(module)["_reciprocity"](0.25, 1.0, 2.0) == vf.reciprocity(0.25, 1.0, 2.0)
