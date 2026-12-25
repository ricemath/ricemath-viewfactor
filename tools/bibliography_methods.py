"""Write docs/methods/<module>.md from the doc comments of the public functions.

Each section holds the signature, then the doc comment of the function (what it calculates, the
equation, the steps, the valid range and the errors) without its code examples. A section is
written for each entry of docs/bibliography/functions.toml that is not same-as. The source of a
section is the entry itself: the page shows its kind and its refs.

Usage: python3 -I tools/bibliography_methods.py --write | --check
"""

import sys
from operator import itemgetter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bibliography as bib

DROP = {"examples", "see also", "usage", "references"}


def doc_of(lines: list[str], i: int) -> list[str]:
    """Return the doc comment text above line i, without code fences and dropped sections."""
    j = i - 1
    while j >= 0 and lines[j].lstrip().startswith("#["):
        j -= 1
    k = j
    while k >= 0 and lines[k].lstrip().startswith("///"):
        k -= 1
    out, skip, fence = [], False, False
    for raw in lines[k + 1 : j + 1]:
        text = raw.lstrip()[3:]
        text = text.removeprefix(" ")
        if text.startswith("```"):
            fence = not fence
            continue
        if fence:
            continue
        if text.startswith("# "):
            skip = text[2:].strip().lower() in DROP
            if not skip:
                text = "### " + text[2:]
        if not skip:
            out.append(text)
    return out


def signature(lines: list[str], i: int) -> str:
    """Return the declaration from line i to the line that holds the opening brace."""
    parts = []
    while i < len(lines):
        parts.append(lines[i].strip())
        if lines[i].rstrip().endswith(("{", ";")):
            break
        i += 1
    return " ".join(parts).rstrip("{ ").strip()


def source_line(entry: dict, works: dict) -> str:
    """Return the Source paragraph of a section."""
    refs = "; ".join(
        f"{works[r['work']].get('title', r['work'])} ({r['role']},"
        f" locator {r.get('locator', 'missing')}, {bib.PLAIN[r['read']]})"
        for r in entry.get("refs", [])
    )
    text = f"Kind: {entry['kind']}. " + (
        f"Sources: {refs}."
        if refs
        else "No outside source: a definition or a derivation in this section."
    )
    return text + (f" Note: {entry['note']}" if entry.get("note") else "")


def section(name: str, entry: dict, works: dict, lines: list[str], i: int) -> str:
    """Return one section."""
    body = "\n".join(doc_of(lines, i)).strip()
    return f"## {name}\n\n`{signature(lines, i)}`\n\n{body}\n\n{source_line(entry, works)}\n"


def accessors(typ: str, entry: dict, works: dict, lines: list[str], members: list) -> str:
    """Return the section of the plain accessors of a type."""
    parts = [f"## {typ} accessors\n"]
    parts.extend(
        f"`{signature(lines, i)}`\n\n" + "\n".join(doc_of(lines, i)).strip() + "\n"
        for _, i in members
    )
    return "\n".join(parts) + f"\n{source_line(entry, works)}\n"


def module_sections(mod: str, ctx: tuple, lines: list[str]) -> list[str]:
    """Return the sections of one module, in source order."""
    functions, works, pubs = ctx
    sections = []
    for name, (m, i) in sorted(pubs.items(), key=lambda kv: kv[1][1]):
        entry = functions.get(name)
        if m == mod and entry and entry["kind"] != "same-as":
            sections.append(section(name, entry, works, lines, i))
    for name, entry in functions.items():
        if not name.endswith("::*") or entry["kind"] == "same-as":
            continue
        typ = name[:-3]
        members = [
            (n, p[1])
            for n, p in pubs.items()
            if p[0] == mod and n.startswith(typ + "::") and n not in functions
        ]
        if members:
            members.sort(key=itemgetter(1))
            sections.append(accessors(typ, entry, works, lines, members))
    return sections


def render(root: Path) -> dict[Path, str]:
    """Return the text of each methods page."""
    base = root / "docs/bibliography"
    functions = bib.load_toml(base / "functions.toml")
    works = bib.load_toml(base / "works.toml")
    modules = bib.read_lines(base / "modules.txt")
    pubs = bib.public_functions(root, modules)
    pages = {}
    for mod in modules:
        lines = (root / "src" / f"{mod}.rs").read_text(encoding="utf-8").splitlines()
        sections = module_sections(mod, (functions, works, pubs), lines)
        if sections:
            head = (
                f"# Methods of the functions of `{mod}`\n\n"
                "Written by `tools/bibliography_methods.py --write` from the doc comments of "
                f"`src/{mod}.rs`.\n"
            )
            pages[root / "docs/methods" / f"{mod}.md"] = head + "\n" + "\n".join(sections)
    return pages


def main(argv: list[str]) -> int:
    """Write or check the pages."""
    if len(argv) != 1 or argv[0] not in ("--write", "--check"):
        print(__doc__)
        return 2
    root = bib.ROOT
    bad = 0
    for path, text in render(root).items():
        if argv[0] == "--write":
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
        elif not path.is_file() or path.read_text(encoding="utf-8") != text:
            print(f"bibliography_methods: {path.relative_to(root)} differs; run --write")
            bad = 1
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
