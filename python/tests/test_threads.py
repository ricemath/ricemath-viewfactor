# Copyright (c) 2026 Kevin J. Rice
"""Calls from eight threads give the same bits as the serial run."""

from concurrent.futures import ThreadPoolExecutor

import pyrmathviewfactor as vf
from test_replay import NAMES, arguments, bits, decode, read_table, results_path

WORKERS = 8
REPEATS = 4

# The C library has no state, and each call makes its own detail struct, so calls cannot
# disturb each other. ctypes releases the interpreter lock during a foreign call, so the
# threads really run at the same time.


def call(parts: list[str]) -> tuple:
    """Run one `R` line and return a comparable outcome: bits, or the error class and fields."""
    _, kind, number, _, inputs, _, _, _ = parts
    name = NAMES[int(number)]
    function = getattr(vf, name + ("_f32" if kind == "f32" else ""))
    args = arguments(name, decode(inputs))
    try:
        result = function(*args)
    except vf.ViewfactorError as error:
        return ("error", type(error).__name__, error.status, error.name)
    # Enclosure solver: the result is in the output buffer, the call returns None.
    return ("value", tuple(bits(args[-1] if result is None else [result])))


def test_threads_equal_serial() -> None:
    """Given 8 threads running every line 4 times, then each outcome equals the serial one."""
    table, _ = read_table(results_path())
    # Cone and frustum numbers belong to the C and wasm bindings, not this package.
    rows = [parts for parts in table if int(parts[2]) < len(NAMES)]
    assert rows
    serial = [call(parts) for parts in rows]
    jobs = [parts for _ in range(REPEATS) for parts in rows]
    with ThreadPoolExecutor(max_workers=WORKERS) as pool:
        parallel = list(pool.map(call, jobs))
    assert parallel == serial * REPEATS
