# Copyright (c) 2026 Kevin J. Rice
"""The import of the package does not turn the interpreter lock on or off."""

import os
import subprocess
import sys
import sysconfig
from pathlib import Path

import pyrmathviewfactor
from gil_probe import compare

PROBE = Path(__file__).with_name("gil_probe.py")
SOURCE = str(Path(pyrmathviewfactor.__file__).resolve().parent.parent)


def test_import_keeps_the_lock_state() -> None:
    """A fresh process gives the same pair, and a free-threaded Python gives False and False."""
    env = os.environ | {"PYTHONPATH": SOURCE} | {"PYTHONDONTWRITEBYTECODE": "1"}
    done = subprocess.run(
        [sys.executable, "-m", "gil_probe"],
        cwd=PROBE.parent,
        env=env,
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    assert done.returncode == 0, done.stderr
    before, after = (word == "True" for word in done.stdout.split())
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    assert compare(before=before, after=after, free_threaded=free), done.stdout
    if free:
        assert not before
        assert not after


def test_compare_rejects_a_wrong_pair() -> None:
    """The compare function fails a changed lock and a free-threaded build with a lock."""
    assert not compare(before=False, after=True, free_threaded=False)
    assert not compare(before=True, after=False, free_threaded=False)
    assert not compare(before=False, after=True, free_threaded=True)
    assert not compare(before=True, after=True, free_threaded=True)
    assert compare(before=True, after=True, free_threaded=False)
    assert compare(before=False, after=False, free_threaded=True)
