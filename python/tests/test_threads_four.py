# Copyright (c) 2026 Kevin J. Rice
"""Four threads give the serial bits; the import keeps a disabled interpreter lock disabled."""

import importlib
import multiprocessing
import sys
from concurrent.futures import ThreadPoolExecutor

import pytest
from test_replay import NAMES, read_table, results_path
from test_threads import call

WORKERS = 4
SKIPPED = 3


def test_four_threads_equal_serial() -> None:
    """Given 4 threads running every replay row, then each outcome equals the serial one."""
    table, _ = read_table(results_path())
    rows = [parts for parts in table if int(parts[2]) < len(NAMES)]
    assert rows
    serial = [call(parts) for parts in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        parallel = list(pool.map(call, rows))
    assert parallel == serial


def probe() -> None:
    """Run in a fresh interpreter: exit 3 when the lock is on, 1 when the import turns it on."""
    check = getattr(sys, "_is_gil_enabled", None)
    if check is None or check():
        sys.exit(SKIPPED)
    importlib.import_module("pyrmathviewfactor")
    sys.exit(1 if sys._is_gil_enabled() else 0)


def test_import_keeps_gil_disabled() -> None:
    """Given the lock is off before the import, then it is still off after it."""
    child = multiprocessing.get_context("spawn").Process(target=probe)
    child.start()
    child.join()
    if child.exitcode == SKIPPED:
        pytest.skip("this interpreter has the interpreter lock on, or no sys._is_gil_enabled")
    assert child.exitcode == 0
