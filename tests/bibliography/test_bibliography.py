"""Test tools/bibliography.py on a small sample repository.

Run: python3 -I tests/bibliography/test_bibliography.py (standard library only).
Each test builds a sample in a temporary folder, breaks one rule and expects the failure.
"""

import contextlib
import importlib.util
import io
import sys
import tempfile
from pathlib import Path

_SPEC = importlib.util.spec_from_file_location(
    "bibliography_tool", Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
)
assert _SPEC is not None
assert _SPEC.loader is not None
bib = importlib.util.module_from_spec(_SPEC)
sys.modules["bibliography_tool"] = bib
_SPEC.loader.exec_module(bib)

WORKS = '[a1990]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 1990\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [{ work = "a1990", locator = "p. 3", read = "direct", role = "formula" }]\n'
    '["beta"]\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n'
)
UNREAD = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
FILES = {
    "src/m.rs": "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n",
    "docs/bibliography/works.toml": WORKS,
    "docs/bibliography/functions.toml": FUNCS,
    "docs/bibliography/modules.txt": "m\n",
    "docs/bibliography/first-gaps.txt": "",
    "docs/missing-citations.txt": "",
    "docs/methods/m.md": "## alpha\n\ntext\n\n## beta\n\ntext\n",
}
FUNCS_FILE = "docs/bibliography/functions.toml"


def sample(tmp: str, changes: dict[str, str]) -> Path:
    """Write the sample repository with some files changed and return its root."""
    root = Path(tmp)
    for rel, text in (FILES | changes).items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


def problems(changes: dict[str, str]) -> str:
    """Return the problems of the changed sample as one text."""
    with tempfile.TemporaryDirectory() as tmp:
        return "\n".join(bib.structure_problems(sample(tmp, changes)))


def test_good_sample_has_no_problem() -> None:
    """Given a complete sample, when the check runs, then it finds no problem."""
    assert problems({}) == ""


def test_new_public_function_without_entry() -> None:
    """Given a new public function with no entry, then the check names it."""
    assert "gamma: no entry" in problems({"src/m.rs": FILES["src/m.rs"] + "pub fn gamma() {}\n"})


def test_type_method_without_entry() -> None:
    """Given a public method with no entry, then the check names Type::method."""
    src = FILES["src/m.rs"] + "pub struct S;\nimpl S {\n    pub fn go(&self) {}\n}\n"
    assert "S::go: no entry" in problems({"src/m.rs": src})


def test_incomplete_function_must_be_in_gap_list() -> None:
    """Given a function whose only ref has read none, then it must be in the gap list."""
    assert "alpha: is not complete" in problems({FUNCS_FILE: UNREAD})


def test_gap_name_not_in_first_gaps() -> None:
    """Given a gap name that is not in first-gaps.txt, then the check fails; with it, it passes."""
    gap = {FUNCS_FILE: UNREAD, "docs/missing-citations.txt": "alpha\tno source\n"}
    msg = "alpha: gap name is not in docs/bibliography/first-gaps.txt"
    assert msg in problems(gap)
    first = {"docs/bibliography/first-gaps.txt": "alpha\tno source\n"}
    assert problems(gap | first) == ""


def test_complete_function_in_gap_list() -> None:
    """Given a complete function in the gap list, then the check fails."""
    changes = {
        "docs/missing-citations.txt": "beta\treason\n",
        "docs/bibliography/first-gaps.txt": "beta\n",
    }
    assert "beta: is complete; remove it" in problems(changes)


def test_name_not_in_src() -> None:
    """Given an entry for a name that is not in src/, then the check fails."""
    changes = {FUNCS_FILE: FUNCS + '["ghost"]\nkind = "definition"\n'}
    assert "ghost: no such public function" in problems(changes)


def test_ref_names_no_work() -> None:
    """Given a ref that names no work, then the check fails."""
    assert "names no work 'zzz'" in problems({FUNCS_FILE: FUNCS.replace('"a1990"', '"zzz"')})


def test_via_key_missing() -> None:
    """Given read = via with no via key, then the check fails."""
    assert "read = via needs via" in problems({FUNCS_FILE: FUNCS.replace('"direct"', '"via"')})


def test_heading_missing() -> None:
    """Given a method heading that does not exist, then the check fails."""
    text = problems({"docs/methods/m.md": "## beta\n\ntext\n"})
    assert "alpha: method = docs/methods/<module>.md#<heading>" in text


def test_read_ref_without_locator() -> None:
    """Given a direct ref with the locator missing, then the check fails."""
    changes = {FUNCS_FILE: FUNCS.replace('"p. 3"', '"missing"')}
    assert "is read but has no locator" in problems(changes)


def test_spec_read_says_more_than_register() -> None:
    """Given a spec citation that says read direct for a work nobody read, then it fails."""
    spec = '  - source: "x"\n    work: a1990\n    read: direct\n'
    text = problems({FUNCS_FILE: UNREAD, "spec/s.yaml": spec})
    assert "says more than the register" in text


def test_written_file_differs() -> None:
    """Given a written file that was edited by hand, then --check fails."""
    with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
        root = sample(tmp, {})
        assert bib.main(["--root", tmp, "--write"]) == 0
        assert "# References" in (root / "src/m.rs").read_text(encoding="utf-8")
        assert bib.main(["--root", tmp, "--check"]) == 0
        (root / "src/m.rs").write_text("changed\n", encoding="utf-8")
        assert bib.main(["--root", tmp, "--check"]) == 1


def test_made_files_are_written_not_compared() -> None:
    """Given works.bib edited by hand, then --check writes it again and passes."""
    with tempfile.TemporaryDirectory() as tmp, contextlib.redirect_stdout(io.StringIO()):
        root = sample(tmp, {})
        assert bib.main(["--root", tmp, "--write"]) == 0
        made = root / "docs/bibliography/works.bib"
        good = made.read_text(encoding="utf-8")
        made.write_text("changed\n", encoding="utf-8")
        assert bib.main(["--root", tmp, "--check"]) == 0
        assert made.read_text(encoding="utf-8") == good


def main() -> int:
    """Run each test function and print one line."""
    names = sorted(n for n in globals() if n.startswith("test_"))
    for name in names:
        globals()[name]()
    print(f"bibliography tests: {len(names)} passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
