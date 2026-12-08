# Copyright (c) 2026 Kevin J. Rice
"""Shared fixtures for the pyo3 checks: one import of the compiled module per test module."""

import importlib
import os
from types import ModuleType

import pyrmathviewfactor as vf
import pytest


@pytest.fixture(scope="module")
def native() -> ModuleType:
    """Import the pyo3 module from the directory that the gate names (a development install)."""
    where = os.environ.get("RICEMATH_VIEWFACTOR_PYO3")
    if not where:
        pytest.skip("RICEMATH_VIEWFACTOR_PYO3 is not set (the pyo3 step of the gate sets it)")
    if where not in vf.__path__:
        vf.__path__.append(where)
    return importlib.import_module("pyrmathviewfactor._native_pyo3")
