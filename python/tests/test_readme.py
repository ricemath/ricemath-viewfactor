# Copyright (c) 2026 Kevin J. Rice
"""Check the PyPI page structure, API coverage, metadata and executable examples."""

import ast
import json
import re
import runpy
import subprocess
import sys
import tomllib
from pathlib import Path

import pytest

PACKAGE = Path(__file__).resolve().parents[1]
ROOT = PACKAGE.parent
README = (PACKAGE / "README.md").read_text(encoding="utf-8")
STUB = ast.parse((PACKAGE / "pyrmathviewfactor/__init__.pyi").read_text(encoding="utf-8"))
FUNCTIONS = [
    node for node in STUB.body if isinstance(node, ast.FunctionDef) and not node.decorator_list
]
SECTIONS = dict(re.findall(r"^### (\w+)\n(.*?)(?=^#{1,3} |\Z)", README, re.MULTILINE | re.DOTALL))
BLOCKS = re.findall(
    r"^```python\n(.*?)^```\n(.*?)(?=^```python|\Z)", README, re.MULTILINE | re.DOTALL
)


@pytest.mark.parametrize(
    ("code", "after"), BLOCKS, ids=[f"example-{i}" for i in range(len(BLOCKS))]
)
def test_example_prints_the_output_block(code: str, after: str) -> None:
    """Given each Python example, when run alone, then it prints the next output block."""
    expected = re.match(r"\s*Output:\s*```text\n(.*?)^```", after, re.MULTILINE | re.DOTALL)
    assert expected is not None, "Every Python example needs an output block."
    run = subprocess.run(
        [sys.executable, "-"], input=code, check=True, capture_output=True, text=True, timeout=5
    )
    assert run.stdout == expected[1]
    assert not run.stderr


@pytest.mark.parametrize("node", FUNCTIONS, ids=[node.name for node in FUNCTIONS])
def test_every_function_has_a_complete_section(node: ast.FunctionDef) -> None:
    """Given each public function, when its section is read, then its API is complete."""
    name = node.name.removesuffix("_f32")
    assert name in SECTIONS
    section = SECTIONS[name]
    parameters = []
    for arg in node.args.args:
        annotation = ast.unparse(arg.annotation).replace("f", "float")
        parameters.append(f"{arg.arg}: {annotation}")
    result = ast.unparse(node.returns).replace("f", "float")
    signature = f"{node.name}({', '.join(parameters)}) -> {result}"
    assert f"`{signature}`" in section
    for label in ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"):
        assert f"**{label}:**" in section, (name, label)
    for arg in node.args.args:
        assert f"| `{arg.arg}` |" in section, (name, arg.arg)
    assert "| Name | Type | Unit | Meaning | Limits |" in section
    assert "InvalidInputError" in section
    assert "ValueError" in section
    assert "NoValueError" in section
    assert "ArithmeticError" in section
    assert f"[`{name}`](#{name})" in README
    assert "```python\n" in section
    assert "```text\n" in section


def test_shared_plain_words_and_page_frame() -> None:
    """Given the shared page rules, when checked, then wording and page framing match."""
    checker = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    shared = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    paragraphs = checker["paragraphs"]
    actual = paragraphs(README)
    for name, words in paragraphs(shared).items():
        assert actual[name] == words
    assert checker["LANGUAGES"] == README.splitlines()[2]
    assert README.endswith(checker["FOOTER"])
    assert not checker["check_page"](
        "python/README.md",
        README,
        [n.name for n in FUNCTIONS if not n.name.endswith("_f32")],
        paragraphs(shared),
    )


def test_pyproject_uses_the_readme_file() -> None:
    """Given package metadata, when read, then the page, URLs and search terms are correct."""
    project = tomllib.loads((PACKAGE / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    base = "https://github.com/ricemath/ricemath-viewfactor"
    assert project["readme"] == "README.md"
    assert 0 < len(project["description"]) <= 120
    assert project["keywords"]
    for key, suffix in {
        "Homepage": "",
        "Documentation": "/blob/main/python/README.md",
        "Repository": "",
        "Issues": "/issues",
        "Changelog": "/blob/main/CHANGELOG.md",
    }.items():
        assert project["urls"][key] == base + suffix
    classifiers = project["classifiers"]
    assert "Intended Audience :: Science/Research" in classifiers
    assert "Topic :: Scientific/Engineering :: Physics" in classifiers
    assert "Programming Language :: Python :: 3.11" in classifiers
    assert not any(c.startswith("License ::") for c in classifiers)


def test_every_link_is_absolute() -> None:
    """Given the page links, when read, then external links are HTTPS and anchors exist."""
    links = re.findall(r"\]\(([^)]*)\)", README)
    links += re.findall(r"^\[[^\]]+\]:\s*(\S+)", README, flags=re.MULTILINE)
    links += re.findall(r'(?:href|src)="([^"]*)"', README)
    assert links
    assert not [link for link in links if not link.startswith(("https://", "#"))]
    headers = re.findall(r"^#+ (.+)$", README, flags=re.MULTILINE)
    anchors = {re.sub(r"[^\w -]", "", header.lower()).replace(" ", "-") for header in headers}
    assert all(link[1:] in anchors for link in links if link.startswith("#"))
    assert "http://" not in README


def test_no_repository_work_text() -> None:
    """Given the readme, when read, then it contains no repository work text."""
    words = ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3", "library search")
    assert not [word for word in words if word in README or word.capitalize() in README]


def test_sections_are_in_order() -> None:
    """Given the page, when read in order, then it guides installation through help."""
    assert README.startswith("# pyrmathviewfactor\n")
    assert re.findall(r"^## (.+)$", README, flags=re.MULTILINE) == [
        "Install",
        "Quick start",
        "Functions",
        "Numbers with an uncertainty",
        "Errors",
        "Number types",
        "Accuracy",
        "Release notes",
        "Help",
    ]
    assert "pip install pyrmathviewfactor" in README
    assert len(BLOCKS) >= len(SECTIONS) + 3
    assert "0.1.2 (2026-12-14)" in README
    assert "0.1.1 (2026-12-11)" in README


WIDE_BOUND = ("polygon_view_factor", "perpendicular_rectangles_offset")


def test_accuracy_numbers_match_the_report() -> None:
    """Given the validation report, when read, then the page states its scope and largest errors."""
    report = json.loads((ROOT / "docs/validation-report.json").read_text(encoding="utf-8"))
    for kind in ("f64", "f32"):
        rows = [row for row in report["functions"] if row["type"] == kind]
        assert f"{len(rows)} functions" in README
        tight = [row for row in rows if row["function"] not in WIDE_BOUND]
        assert f"{max(row['worst'] for row in tight):.3f} times `eps * scale`" in README
        errors = sum(row["error_rows"] for row in rows)
        values = sum(row["rows"] for row in rows) - errors
        assert f"{values} calculated values and {errors} error cases" in README
