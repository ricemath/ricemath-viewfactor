# Copyright (c) 2026 Kevin J. Rice
"""The PyPI readme: its example runs, its links are absolute and it has no repository work text."""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

PACKAGE = Path(__file__).resolve().parents[1]
README = (PACKAGE / "README.md").read_text(encoding="utf-8")


def test_example_prints_the_output_block() -> None:
    """Given the first python block, then it prints the text block that follows it."""
    code, after = README.split("```python\n", 1)[1].split("```\n", 1)
    expected = after.split("```text\n", 1)[1].split("```", 1)[0]
    run = subprocess.run(  # noqa: S603 -- the code is the example of the readme in this tree
        [sys.executable, "-c", code], check=True, capture_output=True, text=True, timeout=30
    )
    assert expected.strip()
    assert run.stdout == expected


def test_pyproject_uses_the_readme_file() -> None:
    """Given pyproject.toml, then the readme is the file and the project links are present."""
    text = (PACKAGE / "pyproject.toml").read_text(encoding="utf-8")
    assert '\nreadme = "README.md"\n' in text
    project = tomllib.loads(text)["project"]
    assert {"Homepage", "Documentation", "Repository", "Issues"} <= set(project["urls"])
    assert len(project["description"]) <= 120


def test_every_link_is_absolute() -> None:
    """Given the readme, then each link target starts with https://."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, flags=re.MULTILINE)
    links += re.findall(r"(?:href|src)=\"([^\"]*)\"", README)
    links += re.findall(r"\bhttp://\S+", README)
    assert links
    assert not [link for link in links if not link.startswith("https://")]


def test_no_repository_work_text() -> None:
    """Given the readme, then it has no text about the work on the repository.

    The match keeps the case: the class name `UnknownError` holds the letters of one word.
    """
    found = [word for word in ("factory-progress", "dev-0", "owner", "path/to/") if word in README or word.capitalize() in README]
    assert not found, found


def test_sections_are_in_order() -> None:
    """Given the readme, then the title and the sections are in the stated order."""
    assert README.startswith("# pyrmathviewfactor\n")
    assert re.findall(r"^## (.+)$", README, flags=re.MULTILINE) == [
        "Install",
        "Example",
        "What you can calculate",
        "Errors and number types",
        "Accuracy",
        "Rust core",
        "Licence",
    ]
    assert "pip install pyrmathviewfactor" in README
