"""Check the user pages of the repository (standard library only; --self-test runs the test)."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-viewfactor/blob/main/"
LANGS = [
    ("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
    ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
    ("R", "r/README.md"), ("Perl", "docs/perl.md"), ("Java", "java/README.md"),
    ("Ada", "docs/ada.md"), ("Kotlin", "kotlin/README.md"), ("Fortran", "fortran/README.md"),
    ("COBOL", "cobol/README.md"), ("MATLAB and Octave", "docs/matlab.md"),
    ("C# and .NET", "csharp/README.md"), ("Excel", "docs/excel.md"), ("PHP", "php/README.md"),
    ("Swift", "swift/README.md"), ("Visual Basic", "vb/README.md"),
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
    *("factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"),
    *("route O", "route X", "not yet published", "names no overlap"),
]
PAGES = ["README.md", "*/README.md", "wasm/js/README.md", "docs/*.md", "docs/pages/*.md",
         "docs/guide/numbers-with-an-uncertainty.md"]
PREP = "<!-- package: in preparation -->"
LABEL = "**In plain words:**"
NOTE = "## Technical notes"
FUNCS = "docs/pages/functions.md"
SPECIAL = ("functions.md", "under-construction.md")
NO_FUNCTIONS = (*SPECIAL, "numbers-with-an-uncertainty.md")
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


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
    if REGISTRY_ABSENCE.search(text):
        errs.append(f"{rel}: registry absence wording is not allowed")
    if Path(rel).name in NO_FUNCTIONS or PREP in text:
        return errs
    absent: set[str] = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        absent |= {norm(t).removeprefix("new") for t in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    flat = " ".join(text.split())
    for n in funcs:
        if not documented(text, n):
            if norm(n) not in absent:
                errs.append(
                    f"{rel}: function {n} is not documented, and not in a Not-in-this-language line"
                )
        elif (want := paras.get(n)) and want not in flat:
            errs.append(f"{rel}: In plain words paragraph of {n} differs from functions.md")
    return errs


def run(root: Path) -> list[str]:
    """Check functions.md and every page that has the user-page line."""
    errs = check_functions(root)
    path = root / FUNCS
    paras = paragraphs(path.read_text(encoding="utf-8")) if path.is_file() else {}
    funcs = crate_functions(root)
    files = {f for pattern in PAGES for f in root.glob(pattern)}
    for f in sorted(files):
        text = f.read_text(encoding="utf-8")
        errs += check_page(str(f.relative_to(root)), text, funcs, paras)
    return errs


def errors_for(fn: str, page: str) -> list[str]:
    """Run the check on a small repository in a temporary folder."""
    with tempfile.TemporaryDirectory() as name:
        for rel, text in {
            "src/lib.rs": "pub use a::{rafter_length, Rect};",
            FUNCS: fn,
            "README.md": page,
        }.items():
            target = Path(name) / rel
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_text(text, encoding="utf-8")
        return run(Path(name))


def self_test() -> None:
    """Check that the check passes on good pages and fails on each fault."""
    para = LABEL + " Tells you the rafter length.\n\n"
    fn = f"# T\n\n{LANGUAGES}\n\n## G\n\n### rafter_length\n\n{para}**Inputs:** x\n\n{FOOTER}"
    page = f"# P\n\n{LANGUAGES}\n\n### RafterLength\n\n{para}## Release notes\n\nNone.\n\n{FOOTER}"
    assert not errors_for(fn, page)
    cases = {
        "no header": (fn.replace("### rafter_l", "### o"), page, "no ### header"),
        "no paragraph": (fn.replace(LABEL, "**Other:**"), page, "no In plain words"),
        "changed words": (fn, page.replace("Tells you", "Gives you"), "differs from"),
        "missing function": (fn, page.replace("### R", "### O"), "not documented"),
        "missing footer": (fn, page.replace(FOOTER, MARK + "\n"), "footer"),
        "missing languages": (fn, page.replace(LANGUAGES, ""), "Languages line"),
        "missing notes": (fn, page.replace("## Release", "## Other"), "Release notes"),
        "banned text": (fn, page.replace("None.", "See PLAN.md."), "banned text 'PLAN.md'"),
        "registry absence": (
            fn,
            page.replace("None.", "The package is not on NuGet yet."),
            "README.md: registry absence wording",
        ),
    }
    for name, (f, p, want) in cases.items():
        errs = errors_for(f, p)
        assert any(want in e for e in errs), (name, errs)
    prep = page.replace("### RafterLength\n\n", "").replace(para, "")
    assert any("not documented" in e for e in errors_for(fn, prep)), "page without marker"
    assert not errors_for(fn, prep.replace("# P\n", f"# P\n\n{PREP}\n", 1))
    skip = page.replace("### RafterLength", "### Other") + "\nNot in this language: rafterLength\n"
    assert not errors_for(fn, skip)
    tech = page.replace(FOOTER, FOOTER + "\n## Technical notes\n\nSee PLAN.md.\n")
    assert not errors_for(fn, tech)
    print("check_pages self-test: ok")


def main() -> int:
    """Run the self-test or the check of this repository."""
    if "--self-test" in sys.argv:
        self_test()
        return 0
    problems = run(Path(__file__).resolve().parent.parent)
    print("\n".join(f"check_pages: {p}" for p in (*problems, "FAILED" if problems else "ok")))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
