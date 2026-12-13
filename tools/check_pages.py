"""Check the user pages of the repository (standard library only).

Usage:
  python3 -I tools/check_pages.py              check the pages of this repository
  python3 -I tools/check_pages.py --self-test  run the self-test
"""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-viewfactor/blob/main/"
U = "docs/pages/under-construction.md#"
LANGS = [
    ("Rust", "README.md"),
    ("Go", "go/README.md"),
    ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"),
    ("C", "docs/c-api.md"),
    ("R (under construction)", U + "r"),
    ("Perl", "docs/perl.md"),
    ("Java (under construction)", U + "java"),
    ("Ada (under construction)", U + "ada"),
    ("Kotlin (under construction)", U + "kotlin"),
    ("Fortran (under construction)", U + "fortran"),
    ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET (under construction)", U + "csharp"),
    ("Excel", "docs/excel.md"),
    ("PHP (under construction)", U + "php"),
    ("Swift (under construction)", U + "swift"),
    ("Visual Basic (under construction)", U + "vb"),
]
LANGUAGES = "**Languages:** " + " | ".join(f"[{n}]({B}{p})" for n, p in LANGS)
MARK = "<!-- user-page -->"
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice,"
    " who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the"
    f" [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n{MARK}\n"
)
BANNED = [
    "factory-progress",
    "dev-0",
    "PLAN.md",
    "mutants",
    "lint standard",
    "fixture",
    "route O",
    "route X",
    "not yet published",
    "names no overlap",
]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGE_GLOBS = ["docs/*.md", "docs/pages/*.md"]
LABEL = "**In plain words:**"
NOTE = "## Technical notes"
FUNCS = "docs/pages/functions.md"
SPECIAL = ("functions.md", "under-construction.md")


def norm(s: str) -> str:
    """Compare names without case and without underscores."""
    return s.lower().replace("_", "")


def crate_functions(root: Path) -> list[str]:
    """Return the lower-case names in the `pub use` blocks of src/lib.rs."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    names: set[str] = set()
    for block in re.findall(r"^pub use [^;]*;", text, re.MULTILINE):
        names |= set(re.findall(r"\b([a-z][a-z0-9_]*)\b", block.split("::", 1)[-1]))
    return sorted(names - {"pub", "use", "crate", "self"})


def paragraphs(text: str) -> dict[str, str | None]:
    """Map the name of each ### header to its In plain words paragraph (or None)."""
    out: dict[str, str | None] = {}
    head = r"^### +`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(head, text, re.MULTILINE | re.DOTALL):
        p = re.search(re.escape(LABEL) + r"[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.DOTALL)
        out[m.group(1)] = " ".join(p.group(1).split()) if p and p.group(1).strip() else None
    return out


def documented(text: str, name: str) -> bool:
    """Tell if a header of the page names the function (a Go `New` prefix is allowed)."""
    want = norm(name)
    for header in re.findall(r"^#+ .*$", text, re.MULTILINE):
        for token in re.findall(r"[A-Za-z0-9_]+", header):
            t = norm(token)
            if want in (t, t.removeprefix("new")):
                return True
    return False


def check_functions(root: Path) -> list[str]:
    """Check that each crate function has a header and a paragraph in functions.md."""
    path = root / FUNCS
    if not path.is_file():
        return [f"{FUNCS}: missing"]
    paras = paragraphs(path.read_text(encoding="utf-8"))
    errs = []
    for n in crate_functions(root):
        if n not in paras:
            errs.append(f"{FUNCS}: no ### header for function {n}")
        elif not paras[n]:
            errs.append(f"{FUNCS}: no In plain words paragraph for function {n}")
    return errs


def check_frame(rel: str, text: str) -> list[str]:
    """Check the Languages line, the footer, the release notes and the banned text."""
    errs = []
    if LANGUAGES not in text:
        errs.append(f"{rel}: Languages line missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: footer text missing or changed")
    if Path(rel).name not in SPECIAL and "## Release notes" not in text:
        errs.append(f"{rel}: ## Release notes missing")
    body = text.split("\n" + NOTE, 1)[0]
    errs.extend(f"{rel}: banned text '{b}' outside {NOTE}" for b in BANNED if b in body)
    return errs


def check_page(rel: str, text: str, funcs: list[str], paras: dict[str, str | None]) -> list[str]:
    """Check one page that has the user-page line."""
    if MARK not in text:
        return []
    errs = check_frame(rel, text)
    if Path(rel).name in SPECIAL:
        return errs
    absent: set[str] = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        absent |= {norm(t).removeprefix("new") for t in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    flat = " ".join(text.split())
    for n in funcs:
        if not documented(text, n):
            if norm(n) not in absent:
                errs.append(
                    f"{rel}: function {n} is not documented and not in a 'Not in this language' line"
                )
        elif paras.get(n) and paras[n] not in flat:
            errs.append(f"{rel}: In plain words paragraph of {n} differs from functions.md")
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every page that has the user-page line."""
    errs = check_functions(root)
    path = root / FUNCS
    paras = paragraphs(path.read_text(encoding="utf-8")) if path.is_file() else {}
    funcs = crate_functions(root)
    files = {root / p for p in PAGES if (root / p).is_file()}
    for pattern in PAGE_GLOBS:
        files |= set(root.glob(pattern))
    for f in sorted(files):
        text = f.read_text(encoding="utf-8")
        errs += check_page(str(f.relative_to(root)), text, funcs, paras)
    return errs


def build(fn: str, page: str) -> tempfile.TemporaryDirectory[str]:
    """Make a small repository in a temporary folder for the self-test."""
    tmp = tempfile.TemporaryDirectory()
    files = {
        "src/lib.rs": "pub use a::{rafter_length, Rect};\n",
        FUNCS: fn,
        "README.md": page,
    }
    for rel, s in files.items():
        target = Path(tmp.name) / rel
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(s, encoding="utf-8")
    return tmp


def errors_for(fn: str, page: str) -> list[str]:
    """Run the check on a small repository."""
    with build(fn, page) as name:
        return run(Path(name))


def self_test() -> None:
    """Check that the check passes on good pages and fails on each fault."""
    para = LABEL + " Tells you the rafter length.\n\n"
    fn = f"# T\n\n{LANGUAGES}\n\n## G\n\n### rafter_length\n\n{para}**Inputs:** x\n\n{FOOTER}"
    page = f"# P\n\n{LANGUAGES}\n\n### RafterLength\n\n{para}## Release notes\n\nNone.\n\n{FOOTER}"
    assert errors_for(fn, page) == []
    cases = {
        "no header": (fn.replace("### rafter_length", "### other"), page, "no ### header"),
        "no paragraph": (fn.replace(LABEL, "**Other:**"), page, "no In plain words"),
        "changed words": (fn, page.replace("Tells you", "Gives you"), "differs from"),
        "missing function": (fn, page.replace("### RafterLength", "### Other"), "not documented"),
        "missing footer": (fn, page.replace(FOOTER, MARK + "\n"), "footer"),
        "missing languages": (fn, page.replace(LANGUAGES, ""), "Languages line"),
        "missing release notes": (
            fn,
            page.replace("## Release notes", "## Other"),
            "Release notes",
        ),
        "banned text": (fn, page.replace("None.", "See PLAN.md."), "banned text 'PLAN.md'"),
    }
    for name, (f, p, want) in cases.items():
        errs = errors_for(f, p)
        assert any(want in e for e in errs), (name, errs)
    skip = page.replace("### RafterLength", "### Other") + "\nNot in this language: rafterLength\n"
    assert errors_for(fn, skip) == []
    tech = page.replace(FOOTER, FOOTER + "\n## Technical notes\n\nSee PLAN.md.\n")
    assert errors_for(fn, tech) == []
    print("check_pages self-test: ok")


def main() -> int:
    """Run the self-test or the check of this repository."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    problems = run(Path(__file__).resolve().parent.parent)
    for p in problems:
        print("check_pages:", p)
    print("check_pages:", "FAILED" if problems else "ok")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
