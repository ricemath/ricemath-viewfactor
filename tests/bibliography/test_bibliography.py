"""Tests of tools/bibliography.py on a small sample repository.

Run: python3 -I tests/bibliography/test_bibliography.py (standard library only).
Each test builds a sample in a temporary folder, breaks one rule and expects the failure.
"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "tools"))
import bibliography as bib

WORKS = '[a1990]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 1990\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "published"\nmethod = "docs/methods/m.md#alpha"\n'
    'refs = [{ work = "a1990", locator = "p. 3", read = "direct", role = "formula" }]\n'
    '["beta"]\nkind = "definition"\nmethod = "docs/methods/m.md#beta"\n'
)
FILES = {
    "src/m.rs": "/// Alpha.\npub fn alpha() {}\n\n/// Beta.\npub fn beta() {}\n",
    "docs/bibliography/works.toml": WORKS,
    "docs/bibliography/functions.toml": FUNCS,
    "docs/bibliography/modules.txt": "m\n",
    "docs/bibliography/first-gaps.txt": "",
    "docs/missing-citations.txt": "",
    "docs/methods/m.md": "## alpha\n\ntext\n\n## beta\n\ntext\n",
}


def sample(tmp: str, **changes: str) -> Path:
    """Write the sample repository with some files changed; return its root."""
    root = Path(tmp)
    for rel, text in {**FILES, **changes}.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return root


class Check(unittest.TestCase):
    """One test for each failure of --check."""

    def problems(self, **changes: str) -> str:
        """The problems of the changed sample, as one text."""
        with tempfile.TemporaryDirectory() as tmp:
            return "\n".join(bib.structure_problems(sample(tmp, **changes)))

    def test_good_sample_has_no_problem(self) -> None:
        self.assertEqual(self.problems(), "")

    def test_new_public_function_without_entry(self) -> None:
        text = self.problems(**{"src/m.rs": FILES["src/m.rs"] + "pub fn gamma() {}\n"})
        self.assertIn("gamma: no entry", text)

    def test_type_method_without_entry(self) -> None:
        src = FILES["src/m.rs"] + "pub struct S;\nimpl S {\n    pub fn go(&self) {}\n}\n"
        self.assertIn("S::go: no entry", self.problems(**{"src/m.rs": src}))

    def test_incomplete_function_must_be_in_gap_list(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        self.assertIn(
            "alpha: is not complete", self.problems(**{"docs/bibliography/functions.toml": funcs})
        )

    def test_gap_name_not_in_first_gaps(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        text = self.problems(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "alpha\tno source\n",
            }
        )
        self.assertIn("alpha: gap name is not in docs/bibliography/first-gaps.txt", text)
        ok = self.problems(
            **{
                "docs/bibliography/functions.toml": funcs,
                "docs/missing-citations.txt": "alpha\tno source\n",
                "docs/bibliography/first-gaps.txt": "alpha\tno source\n",
            }
        )
        self.assertEqual(ok, "")

    def test_complete_function_in_gap_list(self) -> None:
        text = self.problems(
            **{
                "docs/missing-citations.txt": "beta\treason\n",
                "docs/bibliography/first-gaps.txt": "beta\n",
            }
        )
        self.assertIn("beta: is complete; remove it", text)

    def test_name_not_in_src(self) -> None:
        text = self.problems(
            **{"docs/bibliography/functions.toml": FUNCS + '["ghost"]\nkind = "definition"\n'}
        )
        self.assertIn("ghost: no such public function", text)

    def test_ref_names_no_work(self) -> None:
        text = self.problems(
            **{"docs/bibliography/functions.toml": FUNCS.replace('"a1990"', '"zzz"')}
        )
        self.assertIn("names no work 'zzz'", text)

    def test_via_key_missing(self) -> None:
        text = self.problems(
            **{"docs/bibliography/functions.toml": FUNCS.replace('"direct"', '"via"')}
        )
        self.assertIn("read = via needs via", text)

    def test_heading_missing(self) -> None:
        text = self.problems(**{"docs/methods/m.md": "## beta\n\ntext\n"})
        self.assertIn(
            "alpha: method = docs/methods/m.md#<heading>",
            text.replace("<module>", "m").replace("#<heading>", "#<heading>"),
        )

    def test_read_ref_without_locator(self) -> None:
        text = self.problems(
            **{"docs/bibliography/functions.toml": FUNCS.replace('"p. 3"', '"missing"')}
        )
        self.assertIn("is read but has no locator", text)

    def test_spec_read_says_more_than_register(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace('"p. 3"', '"missing"')
        spec = '  - source: "x"\n    work: a1990\n    read: direct\n'
        text = self.problems(**{"docs/bibliography/functions.toml": funcs, "spec/s.yaml": spec})
        self.assertIn("says more than the register", text)

    def test_written_file_differs(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = sample(tmp)
            self.assertEqual(bib.main(["--root", tmp, "--write"]), 0)
            self.assertIn("# References", (root / "src/m.rs").read_text(encoding="utf-8"))
            self.assertEqual(bib.main(["--root", tmp, "--check"]), 0)
            (root / "docs/bibliography/works.bib").write_text("changed\n", encoding="utf-8")
            self.assertEqual(bib.main(["--root", tmp, "--check"]), 1)


if __name__ == "__main__":
    unittest.main()
