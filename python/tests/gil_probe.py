# Copyright (c) 2026 Kevin J. Rice
"""Print the state of the interpreter lock before and after the import of the package.

Run in a fresh process: `python gil_probe.py`. It prints two words, `before` and `after`,
each `True` or `False`. When the compiled module is on the path (the variable
RICEMATH_VIEWFACTOR_PYO3 names its folder), the probe imports that module too.
"""

import importlib
import os
import sys


def lock_enabled() -> bool:
    """Return True when the interpreter lock is on; an interpreter with no switch has it on."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def probe() -> tuple[bool, bool]:
    """Return the state of the lock before and after the import."""
    before = lock_enabled()
    package = importlib.import_module("pyrmathviewfactor")
    where = os.environ.get("RICEMATH_VIEWFACTOR_PYO3")
    if where:
        if where not in package.__path__:
            package.__path__.append(where)
        importlib.import_module("pyrmathviewfactor._native_pyo3")
    return before, lock_enabled()


def compare(*, before: bool, after: bool, free_threaded: bool) -> bool:
    """Return True when the import did not turn the lock on, and a free-threaded build has none."""
    if free_threaded:
        return before is False and after is False
    return before == after


if __name__ == "__main__":
    print(*probe())
