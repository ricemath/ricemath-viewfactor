"""Check and write the register of sources and methods of the public functions.

Files (docs/bibliography/README.md explains the form):
  docs/bibliography/works.toml       one table for each work
  docs/bibliography/functions.toml   one table for each public function
  docs/bibliography/modules.txt      the modules of src/ that the register covers
  docs/bibliography/first-gaps.txt   the names that were incomplete at the start (only gets shorter)
  docs/missing-citations.txt         name<TAB>reason for each function that is not complete
  docs/methods/<module>.md           one section for each function that is not same-as

--write makes works.bib, docs/pages/bibliography.md, the "# References" part of each rustdoc, the
"Sources" line of each function in docs/pages/functions.md and one line of README.md.
--check fails, with the name and what to write, when the register is wrong or a written file
differs from what --write gives. Standard library only.
"""

import argparse
import re
import sys
import textwrap
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BLOB = "https://github.com/ricemath/ricemath-viewfactor/blob/main/"
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
SELF_COMPLETE = {"definition", "derived"}
PLAIN = {
    "direct": "read by the authors",
    "via": "read through another work",
    "none": "not read by the authors",
}
BIB_TYPE = {"paper": "article", "book": "book", "report": "techreport"}
FN_RE = re.compile(r"^(\s*)pub (?:const )?fn ([A-Za-z_][A-Za-z0-9_]*)")
IMPL_RE = re.compile(r"^impl(?:<[^>]*>)?\s+([A-Za-z_][A-Za-z0-9_]*)(?:<[^>]*>)?\s*\{")
FIX = "run python3 -I tools/bibliography.py --write"


def slug(heading: str) -> str:
    """Return the anchor of a heading: lower case, hyphens, only letters, digits, - and _."""
    text = heading.strip().replace("`", "").lower().replace(" ", "-")
    return re.sub(r"[^a-z0-9_-]", "", text)


def load_toml(path: Path) -> dict:
    """Read a TOML file, or an empty table when it is absent."""
    if not path.is_file():
        return {}
    return tomllib.loads(path.read_text(encoding="utf-8"))


def read_lines(path: Path) -> list[str]:
    """Return the non-empty lines of a list file that do not start with #."""
    if not path.is_file():
        return []
    rows = [x for x in path.read_text(encoding="utf-8").splitlines() if x.strip()]
    return [x for x in rows if not x.startswith("#")]


def public_functions(root: Path, modules: list[str]) -> dict[str, tuple[str, int]]:
    """Map each public function name (`name` or `Type::name`) to (module, line index)."""
    found: dict[str, tuple[str, int]] = {}
    for mod in modules:
        path = root / "src" / f"{mod}.rs"
        if not path.is_file():
            continue
        current = None
        for i, line in enumerate(path.read_text(encoding="utf-8").splitlines()):
            if line.startswith(("mod tests", "#[cfg(test)]")):
                break
            if line.startswith("}"):
                current = None
            if m := IMPL_RE.match(line):
                current = m.group(1)
            if m := FN_RE.match(line):
                if not m.group(1):
                    found[m.group(2)] = (mod, i)
                elif current:
                    found[f"{current}::{m.group(2)}"] = (mod, i)
    return found


def entry_for(functions: dict, name: str) -> dict | None:
    """Return the entry of a function: its own, or the `Type::*` entry of its type."""
    if name in functions:
        return functions[name]
    if "::" in name:
        return functions.get(name.partition("::")[0] + "::*")
    return None


def real_locator(ref: dict) -> bool:
    """Tell if the reference has a locator that someone read."""
    return str(ref.get("locator", "")).strip().lower() not in ("", "missing")


def has_heading(root: Path, method: str) -> bool:
    """Tell if `docs/methods/<module>.md#<anchor>` names an existing heading."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not (path.startswith("docs/methods/") and anchor and file.is_file()):
        return False
    found = re.findall(r"^#+ +(.*)$", file.read_text(encoding="utf-8"), re.MULTILINE)
    return anchor in {slug(h) for h in found}


def complete(root: Path, functions: dict, name: str, seen: tuple = ()) -> bool:
    """Tell if the function is complete by the rules of docs/bibliography/README.md."""
    entry = entry_for(functions, name)
    if entry is None or name in seen:
        return False
    kind = entry.get("kind")
    if kind == "same-as":
        return complete(root, functions, entry.get("of", ""), (*seen, name))
    if kind in SELF_COMPLETE:
        return has_heading(root, entry.get("method", ""))
    refs = entry.get("refs", [])
    return any(r.get("read") in ("direct", "via") and real_locator(r) for r in refs)


def ref_problems(name: str, ref: dict, works: dict) -> list[str]:
    """Return the problems of one ref of an entry."""
    key = ref.get("work")
    errs = []
    if key not in works:
        errs.append(f"{name}: ref names no work {key!r}; add [{key}] to works.toml")
    if ref.get("role") not in ROLES:
        errs.append(f"{name}: role of ref {key} must be one of {sorted(ROLES)}")
    read = ref.get("read")
    if read not in READS:
        errs.append(f"{name}: read of ref {key} must be direct, via or none")
    if read == "via" and ref.get("via") not in works:
        errs.append(f"{name}: read = via needs via = the key of a work in works.toml")
    if read in ("direct", "via") and not real_locator(ref):
        errs.append(f"{name}: ref {key} is read but has no locator; write the page or section")
    return errs


def check_entry(root: Path, name: str, entry: dict, works: dict, pubs: dict) -> list[str]:
    """Return the problems of one entry."""
    errs = []
    kind = entry.get("kind")
    if kind not in KINDS:
        errs.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if kind == "same-as":
        if entry.get("of") not in pubs:
            errs.append(f"{name}: of = a public function that exists in src/")
        if entry.get("refs"):
            errs.append(f"{name}: a same-as entry has no refs")
        return errs
    if not has_heading(root, entry.get("method", "")):
        errs.append(f"{name}: method = docs/methods/<module>.md#<heading> with that heading")
    for ref in entry.get("refs", []):
        errs.extend(ref_problems(name, ref, works))
    return errs


def spec_problems(root: Path, works: dict, functions: dict) -> list[str]:
    """Check each spec citation that has `work:`: the work exists and read is not too high."""
    rank = {"none": 0, "via": 1, "direct": 2}
    best: dict[str, int] = {}
    for entry in functions.values():
        for ref in entry.get("refs", []):
            key = ref.get("work")
            best[key] = max(best.get(key, 0), rank.get(ref.get("read"), 0))
    errs = []
    for spec in sorted((root / "spec").glob("*.yaml")):
        work = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            if m := re.match(r"\s*(?:-\s+)?work:\s*\"?([^\"\s]+)", line):
                work = m.group(1)
                if work not in works:
                    errs.append(f"{spec.name}: work: {work} is not in works.toml")
                    work = None
            elif (m := re.match(r"\s*read:\s*(\w+)", line)) and work:
                if rank.get(m.group(1), 0) > best.get(work, 0):
                    errs.append(
                        f"{spec.name}: read: {m.group(1)} for {work} says more than the register"
                    )
                work = None
    return errs


def coverage_problems(root: Path, functions: dict, pubs: dict, gaps: dict) -> list[str]:
    """Check that each public function has an entry and the gap list matches completeness."""
    errs = []
    for name in sorted(pubs):
        entry = entry_for(functions, name)
        if entry is None and name not in gaps:
            errs.append(
                f'{name}: no entry; add ["{name}"] to functions.toml'
                " or name it in missing-citations.txt"
            )
        elif entry is not None:
            done = complete(root, functions, name)
            if done and name in gaps:
                errs.append(f"{name}: is complete; remove it from docs/missing-citations.txt")
            if not done and name not in gaps:
                errs.append(
                    f"{name}: is not complete; add `{name}<TAB>reason`"
                    " to docs/missing-citations.txt"
                )
    return errs


def gap_problems(pubs: dict, gaps: dict, first: set[str]) -> list[str]:
    """Check the names and the reasons of the gap list."""
    errs = []
    for name, reason in sorted(gaps.items()):
        if name not in pubs:
            errs.append(f"{name}: gap name does not exist in src/")
        if name not in first:
            errs.append(
                f"{name}: gap name is not in docs/bibliography/first-gaps.txt"
                " (the list only gets shorter)"
            )
        if not reason.strip():
            errs.append(f"{name}: write the reason after a tab in docs/missing-citations.txt")
    return errs


def structure_problems(root: Path) -> list[str]:
    """Return every problem except the comparison with the written files."""
    bib = root / "docs/bibliography"
    works = load_toml(bib / "works.toml")
    functions = load_toml(bib / "functions.toml")
    pubs = public_functions(root, read_lines(bib / "modules.txt"))
    gaps = {}
    for row in read_lines(root / "docs/missing-citations.txt"):
        name, _, reason = row.partition("\t")
        gaps[name] = reason
    first = {x.split("\t")[0] for x in read_lines(bib / "first-gaps.txt")}
    types = {n.split("::")[0] for n in pubs if "::" in n}
    errs = [
        f"work {key}: kind must be one of {sorted(WORK_KINDS)}"
        for key, work in works.items()
        if work.get("kind") not in WORK_KINDS
    ]
    for name in sorted(functions):
        if name not in pubs and not (name.endswith("::*") and name[:-3] in types):
            errs.append(f"{name}: no such public function in src/; remove the entry")
        else:
            errs.extend(check_entry(root, name, functions[name], works, pubs))
    errs.extend(coverage_problems(root, functions, pubs, gaps))
    errs.extend(gap_problems(pubs, gaps, first))
    return errs + spec_problems(root, works, functions)


def author_text(work: dict) -> str:
    """Return the authors of a work in one line."""
    return "; ".join(work.get("authors", [])) or "unknown"


def render_bib(works: dict) -> str:
    """Return the BibTeX file."""
    out = ["% Written by tools/bibliography.py --write from works.toml. Do not edit.\n"]
    for key in sorted(works):
        w = works[key]
        kind = BIB_TYPE.get(w["kind"], "misc")
        year = str(w.get("year", ""))
        fields = [
            ("author", " and ".join(w.get("authors", [])) or None),
            ("title", w.get("title")),
            ("year", year if year.isdigit() else None),
            ("journal" if kind == "article" else "howpublished", w.get("container")),
        ]
        fields.extend((k, w.get(k)) for k in ("volume", "pages", "publisher", "edition"))
        fields.extend((k, w.get(k)) for k in ("doi", "url"))
        fields.append(("number", w.get("issue")))
        body = ",\n".join(f"  {k} = {{{v}}}" for k, v in fields if v)
        out.append(f"@{kind}{{{key},\n{body}\n}}\n")
    return "\n".join(out)


def users_of(functions: dict) -> dict[str, list[tuple[str, dict]]]:
    """Map each work key to the (function, ref) pairs that use it."""
    use: dict[str, list[tuple[str, dict]]] = {}
    for name in sorted(functions):
        for ref in functions[name].get("refs", []):
            use.setdefault(ref["work"], []).append((name, ref))
    return use


def render_page(works: dict, functions: dict, gaps: set[str]) -> str:
    """Return docs/pages/bibliography.md."""
    use = users_of(functions)
    out = [
        "# Sources and methods of the public functions\n",
        (
            "Written by `tools/bibliography.py --write`. Each work below is listed with the"
            " functions that use it and with the plain state of the reading. A function whose"
            " source nobody read stays in [the gap list](../missing-citations.txt) until the"
            " gap is closed.\n"
        ),
    ]
    for key in sorted(works):
        w = works[key]
        pairs = use.get(key, [])
        states = sorted({r["read"] for _, r in pairs})
        state = ", ".join(PLAIN[s] for s in states) or "no function uses it"
        out.extend(
            (
                f"## {key}\n",
                (
                    f"{author_text(w)}. *{w.get('title', '')}*. Kind: {w['kind']}."
                    f" Year: {w.get('year', 'unknown')}. Checked: {w.get('checked', 'no')}."
                    f" Reading state: {state}.\n"
                ),
            )
        )
        groups: dict[str, list[str]] = {}
        for name, ref in pairs:
            head = f"{ref['role']}, locator {ref.get('locator', 'missing')}, {PLAIN[ref['read']]}"
            groups.setdefault(head, []).append(f"`{name}`")
        out.extend(f"- {head}: {', '.join(names)}." for head, names in groups.items())
        out.append("")
    out.append(f"Functions in the gap list: {len(gaps)}.\n")
    return "\n".join(out)


def reference_lines(entry: dict, works: dict) -> list[str]:
    """Return the lines of the `# References` section (without the `///` mark)."""
    lines = ["# References", ""]
    if entry.get("kind") == "same-as":
        lines.append(
            f"- Same method as `{entry['of']}`;"
            " see its entry in `docs/bibliography/functions.toml`."
        )
        return lines
    lines.append(f"- Method: `{entry['method']}`.")
    if not entry.get("refs"):
        lines.append(
            "- No published source is named: the method is a definition or is derived"
            " in the method page."
        )
    for r in entry.get("refs", []):
        w = works[r["work"]]
        via = f" through {r['via']}" if r["read"] == "via" else ""
        text = (
            f"- {author_text(w)}, {w.get('title', '')} ({r['role']});"
            f" locator {r.get('locator', 'missing')}; {PLAIN[r['read']]}{via}."
        )
        lines.extend(textwrap.wrap(text, 96, subsequent_indent="  "))
    if entry.get("note"):
        lines.extend(textwrap.wrap(f"- Note: {entry['note']}", 96, subsequent_indent="  "))
    return lines


def inject_references(text: str, wanted: dict[int, list[str]]) -> str:
    """Put the References section at the end of the doc comment above each function line."""
    lines = text.split("\n")
    for i in sorted(wanted, reverse=True):
        indent = lines[i][: len(lines[i]) - len(lines[i].lstrip())]
        j = i - 1
        while j >= 0 and lines[j].lstrip().startswith("#["):
            j -= 1
        end = j + 1
        k = j
        while k >= 0 and lines[k].lstrip().startswith("///"):
            k -= 1
        start = k + 1
        block = lines[start:end]
        mark = next((n for n, x in enumerate(block) if x.strip() == "/// # References"), None)
        if mark is not None:
            cut = mark - 1 if mark and block[mark - 1].strip() == "///" else mark
            block = block[:cut]
        if block:
            block.append(f"{indent}///")
        block += [f"{indent}///" + (f" {x}" if x else "") for x in wanted[i]]
        lines[start:end] = block
    return "\n".join(lines)


def expected_files(root: Path) -> dict[Path, str]:
    """Return the text of each written file, as --write makes it."""
    bib = root / "docs/bibliography"
    works = load_toml(bib / "works.toml")
    functions = load_toml(bib / "functions.toml")
    modules = read_lines(bib / "modules.txt")
    pubs = public_functions(root, modules)
    gaps = {x.split("\t")[0] for x in read_lines(root / "docs/missing-citations.txt")}
    out = {
        bib / "works.bib": render_bib(works),
        root / "docs/pages/bibliography.md": render_page(works, functions, gaps),
    }
    for mod in modules:
        path = root / "src" / f"{mod}.rs"
        wanted = {}
        for name, (m, i) in pubs.items():
            if m == mod and (entry := entry_for(functions, name)):
                wanted[i] = reference_lines(entry, works)
        if path.is_file():
            out[path] = inject_references(path.read_text(encoding="utf-8"), wanted)
    page = root / "docs/pages/functions.md"
    if page.is_file():
        out[page] = update_functions_page(page.read_text(encoding="utf-8"), pubs, functions, works)
    readme = root / "README.md"
    if readme.is_file():
        done = sum(complete(root, functions, n) for n in pubs)
        out[readme] = update_readme(readme.read_text(encoding="utf-8"), done, len(pubs), len(gaps))
    return out


def sources_line(entry: dict, works: dict) -> str:
    """Return the `**Sources:**` line of a function section."""
    if entry["kind"] == "same-as":
        return f"**Sources:** the same as `{entry['of']}`."
    refs = ", ".join(
        f"{works[r['work']].get('title', r['work'])} ({PLAIN[r['read']]})"
        for r in entry.get("refs", [])
    )
    method = entry["method"]
    return (
        f"**Sources:** {refs or 'a definition or a derivation'}."
        f" Method: [`{method}`](../../{method})."
    )


def update_functions_page(text: str, pubs: dict, functions: dict, works: dict) -> str:
    """Put one `**Sources:**` line after the `**Method:**` line of each function section."""
    text = re.sub(r"^\*\*Sources:\*\*.*\n", "", text, flags=re.MULTILINE)
    for name in sorted(n for n in pubs if "::" not in n):
        entry = functions.get(name)
        if not entry:
            continue
        line = sources_line(entry, works)
        head = rf"(^###+ `?{re.escape(name)}`?\n.*?^\*\*Method:\*\*[^\n]*\n)"
        pat = re.compile(head, re.MULTILINE | re.DOTALL)
        text = pat.sub(lambda m, ln=line: m.group(1) + ln + "\n", text, count=1)
    return text


def update_readme(text: str, done: int, total: int, gaps: int) -> str:
    """Put one line with the true counts before the release notes."""
    line = (
        f"**Sources:** {done} of {total} checked public functions have a complete source or "
        f"derivation; {gaps} are in the [gap list]({BLOB}docs/missing-citations.txt). "
        f"See [sources and methods]({BLOB}docs/pages/bibliography.md)."
    )
    old = re.compile(r"^\*\*Sources:\*\* \d+ of .*\n\n?", re.MULTILINE)
    return old.sub("", text).replace("## Release notes", f"{line}\n\n## Release notes", 1)


def main(argv: list[str]) -> int:
    """Run --check or --write."""
    ap = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    ap.add_argument("--root", default=str(ROOT))
    mode = ap.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--write", action="store_true")
    args = ap.parse_args(argv)
    root = Path(args.root)
    errs = structure_problems(root)
    if not errs:
        for path, text in expected_files(root).items():
            if args.write:
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text, encoding="utf-8")
            elif not path.is_file() or path.read_text(encoding="utf-8") != text:
                errs.append(f"{path.relative_to(root)}: differs from the --write output; {FIX}")
    if args.check or errs:
        print("\n".join(f"bibliography: {e}" for e in (*errs, "FAILED" if errs else "ok")))
    return 1 if errs else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
