#!/usr/bin/env python3
"""Check the user pages of the repository (standard library only). Use --self-test to test it."""
import glob, os, re, sys, tempfile

B = "https://github.com/ricemath/ricemath-viewfactor/blob/main/"
U = "docs/pages/under-construction.md#"
LANGS = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
         ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
         ("R (under construction)", U + "r"), ("Perl", "docs/perl.md"),
         ("Java (under construction)", U + "java"), ("Ada (under construction)", U + "ada"),
         ("Kotlin (under construction)", U + "kotlin"), ("Fortran (under construction)", U + "fortran"),
         ("MATLAB and Octave", "docs/matlab.md"), ("C# and .NET (under construction)", U + "csharp"),
         ("Excel", "docs/excel.md"), ("PHP (under construction)", U + "php"),
         ("Swift (under construction)", U + "swift"), ("Visual Basic (under construction)", U + "vb")]
LANGUAGES = "**Languages:** " + " | ".join("[%s](%s%s)" % (n, B, p) for n, p in LANGS)
MARK = "<!-- user-page -->"
FOOTER = ("---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
          "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
          "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n" + MARK + "\n")
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
LABEL = "**In plain words:**"
NOTE = "## Technical notes"
FUNCS = "docs/pages/functions.md"


def norm(s):
    return s.lower().replace("_", "")


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8") as f:
        return f.read()


def crate_functions(root):
    """Lower-case names in the pub use blocks of src/lib.rs (types start with a capital)."""
    names = set()
    for block in re.findall(r"^pub use [^;]*;", read(root, "src/lib.rs"), re.M):
        names |= set(re.findall(r"\b([a-z][a-z0-9_]*)\b", block.split("::", 1)[-1]))
    return sorted(names - {"pub", "use", "crate", "self"})


def paragraphs(text):
    """Map the name of each ### header to its In plain words paragraph (or None)."""
    out = {}
    for m in re.finditer(r"^### +`?([A-Za-z0-9_]+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)", text, re.M | re.S):
        p = re.search(re.escape(LABEL) + r"[ \t]*(.+?)(?:\n\s*\n|\Z)", m.group(2), re.S)
        out[m.group(1)] = " ".join(p.group(1).split()) if p and p.group(1).strip() else None
    return out


def documented(text, name):
    for h in re.findall(r"^#+ .*$", text, re.M):
        for tok in re.findall(r"[A-Za-z0-9_]+", h):
            t = norm(tok)
            if t == norm(name) or (t.startswith("new") and t[3:] == norm(name)):
                return True
    return False


def check_functions(root):
    try:
        paras = paragraphs(read(root, FUNCS))
    except OSError:
        return [FUNCS + ": missing"]
    errs = []
    for n in crate_functions(root):
        if n not in paras:
            errs.append("%s: no ### header for function %s" % (FUNCS, n))
        elif not paras[n]:
            errs.append("%s: no In plain words paragraph for function %s" % (FUNCS, n))
    return errs


def check_page(root, rel, funcs, paras):
    text = read(root, rel)
    if MARK not in text:
        return []
    errs = []
    body = text.split("\n" + NOTE, 1)[0]
    flat = " ".join(text.split())
    if LANGUAGES not in text:
        errs.append("%s: Languages line missing or changed" % rel)
    if FOOTER not in text:
        errs.append("%s: footer text missing or changed" % rel)
    special = os.path.basename(rel) in ("functions.md", "under-construction.md")
    if not special and "## Release notes" not in text:
        errs.append("%s: ## Release notes missing" % rel)
    for b in BANNED:
        if b in body:
            errs.append("%s: banned text '%s' outside %s" % (rel, b, NOTE))
    if special:
        return errs
    absent = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.M):
        absent |= {norm(t) for t in re.findall(r"[A-Za-z0-9_]+", m.group(1))}
    for n in funcs:
        if documented(text, n):
            if paras.get(n) and paras[n] not in flat:
                errs.append("%s: In plain words paragraph of %s differs from functions.md" % (rel, n))
        elif norm(n) not in absent and "new" + norm(n) not in absent:
            errs.append("%s: function %s is neither documented nor in a 'Not in this language' line" % (rel, n))
    return errs


def run(root):
    errs = check_functions(root)
    try:
        paras = paragraphs(read(root, FUNCS))
    except OSError:
        paras = {}
    funcs = crate_functions(root)
    for f in sorted({f for p in PAGES for f in glob.glob(os.path.join(root, p))}):
        errs += check_page(root, os.path.relpath(f, root), funcs, paras)
    return errs


def self_test():
    para = LABEL + " Tells you the rafter length.\n\n"
    good_fn = "# T\n\n" + LANGUAGES + "\n\n## G\n\n### rafter_length\n\n" + para + "**Inputs:** x\n\n" + FOOTER
    page = "# P\n\n" + LANGUAGES + "\n\n### RafterLength\n\n" + para + "## Release notes\n\nNone.\n\n" + FOOTER

    def build(fn, pg):
        d = tempfile.mkdtemp()
        for rel, s in (("src/lib.rs", "pub use a::{rafter_length, Rect};\n"), (FUNCS, fn), ("README.md", pg)):
            os.makedirs(os.path.dirname(os.path.join(d, rel)), exist_ok=True)
            with open(os.path.join(d, rel), "w", encoding="utf-8") as f:
                f.write(s)
        return d

    assert run(build(good_fn, page)) == [], run(build(good_fn, page))
    cases = {
        "no header": (good_fn.replace("### rafter_length", "### other"), page, "no ### header"),
        "no paragraph": (good_fn.replace(LABEL, "**Other:**"), page, "no In plain words"),
        "changed words": (good_fn, page.replace("Tells you", "Gives you"), "differs from functions.md"),
        "missing function": (good_fn, page.replace("### RafterLength", "### Other"), "neither documented"),
        "missing footer": (good_fn, page.replace(FOOTER, MARK + "\n"), "footer"),
        "missing languages": (good_fn, page.replace(LANGUAGES, ""), "Languages line"),
        "missing release notes": (good_fn, page.replace("## Release notes", "## Other"), "Release notes"),
        "banned text": (good_fn, page.replace("None.", "See PLAN.md."), "banned text 'PLAN.md'"),
    }
    for name, (fn, pg, want) in cases.items():
        errs = run(build(fn, pg))
        assert any(want in e for e in errs), (name, errs)
    skip = page.replace("### RafterLength", "### Other") + "\nNot in this language: rafterLength\n"
    assert run(build(good_fn, skip)) == []
    tech = page.replace(FOOTER, FOOTER + "\n## Technical notes\n\nSee PLAN.md.\n")
    assert run(build(good_fn, tech)) == []
    print("check_pages self-test: ok")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        self_test()
        sys.exit(0)
    here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    problems = run(here)
    for p in problems:
        print("check_pages:", p)
    print("check_pages:", "FAILED" if problems else "ok")
    sys.exit(1 if problems else 0)
