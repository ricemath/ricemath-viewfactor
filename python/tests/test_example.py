# Copyright (c) 2026 Kevin J. Rice
"""The Python example prints the block of docs/python.md, which equals the C example block."""

import subprocess
import sys
from pathlib import Path

import ricemath_viewfactor as vf

ROOT = Path(__file__).resolve().parents[2]
PYTHON_MARK = "<!-- expected output of python/examples/example.py -->"
C_MARK = "<!-- expected output of capi/examples/example.c -->"


def block(path: Path, mark: str) -> str:
    """Text of the `text` block after a marker line."""
    after = path.read_text().split(mark + "\n```text\n", 1)[1]
    return after.split("```", 1)[0]


def test_example_output_matches_documents() -> None:
    """Given the example, then its output equals the Python block and the C block."""
    opts = {"capture_output": True, "text": True, "timeout": 60}
    run = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        check=True,
        cwd=ROOT,
        **opts,
    )
    expected = block(ROOT / "docs/python.md", PYTHON_MARK)
    assert expected.strip()
    assert run.stdout == expected
    assert expected == block(ROOT / "docs/c-api.md", C_MARK)


def test_api_table_names_every_export() -> None:
    """Given the API table, then it names every name of `__all__`."""
    text = (ROOT / "docs/python.md").read_text()
    missing = [name for name in vf.__all__ if f"`{name}`" not in text]
    assert not missing, missing
