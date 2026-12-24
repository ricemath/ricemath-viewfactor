# Copyright (c) 2026 Kevin J. Rice
"""Check the import switch: the pyo3 module when present, else the ctypes layer, same names."""

import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest
from pyrmathviewfactor import _common

ROOT = Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python/pyrmathviewfactor"
ERRORS = ["ViewfactorError", "InvalidInputError", "NoValueError", "NullPointerError"]
ERRORS += ["PanicError", "UnknownError"]
EXPECTED = {*ERRORS, "ErrorKind", "NearLimitWarning", "Rect", "LibraryNotFoundError"}
EXPECTED |= {n + s for n in _common.FUNCTIONS for s in ("", "_f32")}
# Run in a fresh interpreter: report the layer in use, the public names, signatures and classes.
PROBE = """
import inspect, json, os, sys
FUNCTIONS = json.loads(os.environ["PROBE_FUNCTIONS"])
import pyrmathviewfactor as m
def params(f):
    return [[p.name, repr(p.default)] for p in inspect.signature(f).parameters.values()]
classes = {n: [c.__name__ for c in getattr(m, n).__mro__] for n in m.__all__ if n.endswith("Error")}
print(json.dumps({
    "backend": m.BACKEND,
    "module": m.reciprocity.__module__,
    "pyo3_loaded": "pyrmathviewfactor._native_pyo3" in sys.modules,
    "names": m.__all__,
    "signatures": {n: params(getattr(m, n)) for n in m.__all__ if n in FUNCTIONS},
    "classes": classes,
}))
"""


def probe(where: Path) -> dict:
    """Import a copy of the package from `where` in a new interpreter and return its report."""
    names = sorted(n for n in EXPECTED if n.removesuffix("_f32") in _common.FUNCTIONS)
    env = {k: v for k, v in os.environ.items() if k != "RICEMATH_VIEWFACTOR_PYO3"}
    env.update(PYTHONPATH=str(where), PYTHONDONTWRITEBYTECODE="1", PROBE_CODE=PROBE)
    env.update(PROBE_FUNCTIONS=json.dumps(names))
    result = subprocess.run(
        [sys.executable, "-c", "import os; exec(os.environ['PROBE_CODE'])"],
        env=env,
        capture_output=True,
        text=True,
        timeout=50,
        check=False,
    )
    assert result.returncode == 0, result.stderr
    return json.loads(result.stdout)


def copy_package(target: Path, module: Path | None) -> Path:
    """Copy the package sources (without compiled modules) and optionally one pyo3 module."""
    shutil.copytree(
        PACKAGE, target / "pyrmathviewfactor", ignore=shutil.ignore_patterns("*.so", "*.pyd")
    )
    if module is not None:
        shutil.copy2(module, target / "pyrmathviewfactor" / module.name)
    return target


def pyo3_module() -> Path:
    """Return the compiled module from the directory that the gate names, or skip."""
    where = os.environ.get("RICEMATH_VIEWFACTOR_PYO3")
    if not where:
        pytest.skip("RICEMATH_VIEWFACTOR_PYO3 is not set (the pyo3 step of the gate sets it)")
    found = sorted(Path(where).glob("_native_pyo3*"))
    assert found, f"no _native_pyo3 module in {where}"
    return found[0]


def test_ctypes_without_pyo3(tmp_path: Path) -> None:
    """Given no pyo3 module, when imported, then the ctypes layer is in use with all names."""
    report = probe(copy_package(tmp_path, None))
    assert report["backend"] == "ctypes"
    assert report["module"] == "pyrmathviewfactor._functions"
    assert not report["pyo3_loaded"]
    assert set(report["names"]) == EXPECTED


def test_pyo3_when_present(tmp_path: Path) -> None:
    """Given the pyo3 module in the package, when imported, then it is the module in use."""
    report = probe(copy_package(tmp_path, pyo3_module()))
    assert report["backend"] == "pyo3"
    assert report["module"] == "pyrmathviewfactor._native_pyo3"
    assert report["pyo3_loaded"]
    assert set(report["names"]) == EXPECTED


def test_same_names_signatures_and_error_classes(tmp_path: Path) -> None:
    """Given both layers, when compared, then names, signatures and error classes are equal."""
    module = pyo3_module()
    pyo3 = probe(copy_package(tmp_path / "pyo3", module))
    ctypes = probe(copy_package(tmp_path / "ctypes", None))
    assert pyo3["names"] == ctypes["names"]
    assert pyo3["signatures"] == ctypes["signatures"]
    assert pyo3["classes"] == ctypes["classes"]
    assert set(pyo3["classes"]) == {*ERRORS, "LibraryNotFoundError"}
