"""Check that each language folder has each function of the C header.

Usage: check_language_functions.py [--write | --self-test | --exports LIBRARY.so]
docs/language-coverage.md has the exceptions: a table with rows `| language | function | reason |`.
The function may be a pattern (`*_u`). A reason such as "later" is refused.
tools/language_gaps/LANGUAGE.txt lists functions not written yet, one sorted name per line.
Lists only become shorter: --write changes only affected language files and removes empty ones.
When the folder does not exist, --write creates the initial lists from the language sources.
--exports compares the header with the names in the compiled C library.
"""

import re
import sys
from collections import Counter
from fnmatch import fnmatch
from pathlib import Path
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parent.parent
TABLE = "docs/language-coverage.md"
GAPS = "tools/language_gaps"
GAP_HEADER = (
    "# Functions of the C header that this language does not have yet. Write them; add no line.\n"
)
LANGUAGES = {  # folder: the endings of its source files
    "wasm": (".rs", ".js", ".ts", ".mjs"),
    "python": (".py", ".pyi", ".rs"),
    "go": (".go",),
    "ada": (".ads", ".adb"),
    "r": (".R", ".r", ".c"),
    "java": (".java",),
    "csharp": (".cs",),
    "fortran": (".f90", ".F90", ".inc"),
    "cobol": (".cpy", ".cob", ".cbl", ".md"),
    "perl": (".pm", ".pl"),
    "matlab": (".m", ".c"),
    "excel": (".ts", ".js", ".mjs", ".json"),
    "excel-xll": (".c", ".h", ".rs"),
}
SKIP = re.compile(r"(^|/)(tests?|t|examples?|package-tests|target|node_modules|build|obj|man)/")
TEST = re.compile(r"_test\.go$|Test\.java$|(^|/)test_|\.test\.")
NAME = re.compile(r"\b(rm_\w+)\s*\(")
WORD = re.compile(r"[A-Za-z0-9_]+")
HELPER = re.compile(
    r"((status|detail|note|error)_?(message|text|name|kind|kind_name)|status|abi_version"
    r"|settings_(align|size|apply_env\w*)|(scratch|work)_len\w*|last_error\w*)$"
)
ENDINGS = {
    "_u": ("u", "uncertain", "uncertainty", "withuncertainty", "measured"),
    "_propagate": ("propagate", "propagated", "p"),
    "_f32": ("f32", "float32", "single", "f"),
}
BAD_REASON = re.compile(
    r"\b(?:not written|to ?do|tbd|later|missing|not done|under construction)\b", re.IGNORECASE
)
Row = tuple[str, str, str]


def plain(name: str) -> str:
    """Return a name in lower case without underscores."""
    return name.lower().replace("_", "")


def c_names(root: Path) -> set[str]:
    """Return the names of the functions in the C headers."""
    found: set[str] = set()
    for path in root.glob("capi/include/*.h"):
        text = path.read_text(encoding="utf-8")
        text = re.sub(r"/\*.*?\*/|//[^\n]*|^\s*#.*?$", " ", text, flags=re.DOTALL | re.MULTILINE)
        found |= set(NAME.findall(text))
    return found


def functions(root: Path) -> list[str]:
    """Return the functions without the common start of their C names and without helpers."""
    parts = [name.split("_")[1:] for name in c_names(root)]
    own = {plain(p.stem.removesuffix("_uncertain")) for p in root.glob("capi/include/*.h")}
    own |= {name.removeprefix("ricemath") for name in own}
    for pieces in parts:  # the start `rm_LIBRARY_`, where LIBRARY can have underscores
        size = next((i for i in (3, 2, 1) if "".join(pieces[:i]) in own and len(pieces) > i), 0)
        del pieces[:size]
    while parts:  # another start that nine of ten names have
        first, count = Counter(p[0] for p in parts).most_common(1)[0]
        if count < max(0.9 * len(parts), 3):
            break
        parts = [p[1:] if p[0] == first and len(p) > 1 else p for p in parts]
    return sorted({n for p in parts if not HELPER.fullmatch(n := "_".join(p))})


def spellings(name: str) -> set[str]:
    """Return the names that another language can have for a function."""
    out = {""}
    again = True
    while again:
        again = False
        for ending, words in ENDINGS.items():
            if name.endswith(ending):
                name, again = name.removesuffix(ending), True
                out = {word + rest for word in words for rest in out}
    return {plain(name) + rest for rest in out}


def names(root: Path, language: str) -> set[str]:
    """Return the names in the sources of a language, also without the start of the C name."""
    found: set[str] = set()
    folder = root / language
    for path in folder.rglob("*"):
        name = str(path.relative_to(folder))
        if path.suffix not in LANGUAGES[language] or SKIP.search(name) or TEST.search(name):
            continue
        for word in {path.stem, *WORD.findall(path.read_text(encoding="utf-8", errors="replace"))}:
            pieces = word.split("_")
            found |= {plain("_".join(pieces[i:])) for i in range(min(len(pieces), 6))}
    return found


def exceptions(root: Path) -> list[Row]:
    """Return the rows of the table of exceptions."""
    path = root / TABLE
    text = path.read_text(encoding="utf-8") if path.is_file() else ""
    rows = [[c.strip(" `") for c in x.strip("| ").split("|", 2)] for x in text.splitlines()]
    return [(r[0], r[1], r[2]) for r in rows if len(r) == 3 and r[0] in LANGUAGES]


def absent(all_names: list[str], have: dict[str, set[str]]) -> set[tuple[str, str]]:
    """Return each language with each function that it does not have."""
    return {(x, n) for x, there in have.items() for n in all_names if not spellings(n) & there}


def check(lost: set[tuple[str, str]], rows: list[Row], gaps: set[tuple[str, str]]) -> list[str]:
    """Return the functions with no reason and no gap line, and the lines that are wrong."""
    out = [f"{x}: {f}: this is no reason: {why}" for x, f, why in rows if BAD_REASON.search(why)]
    excused = {(x, n) for x, n in lost if any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    out += [f"{x}: {n} is absent" for x, n in sorted(lost - excused - gaps)]
    out += [f"{x}: {n} is there: run --write" for x, n in sorted(gaps - (lost - excused))]
    unused = [r for r in rows if not any(x == r[0] and fnmatch(n, r[1]) for x, n in lost)]
    return out + [f"{r[0]}: {r[1]}: the exception is not necessary" for r in unused]


def read_gaps(path: Path) -> set[tuple[str, str]]:
    """Return per-language gaps, rejecting obsolete lists and invalid files."""
    if path.with_suffix(".txt").exists():
        message = (
            "tools/language_gaps.txt is obsolete: take the base version, then run "
            "`git rm tools/language_gaps.txt` and "
            "`python3 -I tools/check_language_functions.py --write`"
        )
        raise ValueError(message)
    found: set[tuple[str, str]] = set()
    if not path.exists():
        return found
    for file in sorted(path.iterdir()):
        if file.name not in {f"{language}.txt" for language in LANGUAGES} or not file.is_file():
            message = f"{file}: unknown language gap file"
            raise ValueError(message)
        text = file.read_text(encoding="utf-8")
        lines = text.removeprefix(GAP_HEADER).splitlines()
        if (
            not text.startswith(GAP_HEADER)
            or not lines
            or lines != sorted(set(lines))
            or any(not WORD.fullmatch(name) for name in lines)
        ):
            message = f"{file}: expected the gap header and sorted unique function names"
            raise ValueError(message)
        found.update((file.stem, name) for name in lines)
    return found


def write_gaps(path: Path, lost: set[tuple[str, str]], rows: list[Row]) -> None:
    """Shorten existing lists, changing only files whose gap sets change."""
    old = read_gaps(path)
    now = {(x, n) for x, n in lost if not any(x == r[0] and fnmatch(n, r[1]) for r in rows)}
    if path.exists():
        now &= old
    path.mkdir(parents=True, exist_ok=True)
    for language in sorted(LANGUAGES):
        before = {n for x, n in old if x == language}
        after = {n for x, n in now if x == language}
        if before == after:
            continue
        file = path / f"{language}.txt"
        if after:
            file.write_text(GAP_HEADER + "".join(f"{n}\n" for n in sorted(after)), encoding="utf-8")
        else:
            file.unlink()


def gap_self_test() -> None:
    """Given gap lists, check independent writes, strict reads and monotone updates."""
    with TemporaryDirectory() as folder:
        path = Path(folder) / "tools/language_gaps"
        pairs = {("python", "alpha"), ("go", "alpha"), ("go", "zeta")}
        write_gaps(path, pairs, [])
        assert read_gaps(path) == pairs
        assert {p.name for p in path.iterdir()} == {"python.txt", "go.txt"}
        other = path / "go.txt"
        before, stamp = other.read_bytes(), other.stat().st_mtime_ns
        lost = pairs - {("python", "alpha")}
        assert check(lost, [], pairs) == ["python: alpha is there: run --write"]
        write_gaps(path, lost | {("python", "new")}, [])
        assert not (path / "python.txt").exists()
        assert other.read_bytes() == before
        assert other.stat().st_mtime_ns == stamp
        assert read_gaps(path) == lost
        assert check(lost | {("python", "new")}, [], read_gaps(path)) == ["python: new is absent"]
        write_gaps(path, lost, [("go", "alpha", "unsupported type")])
        assert read_gaps(path) == {("go", "zeta")}
        write_gaps(path, set(), [])
        assert not list(path.iterdir())
        write_gaps(path, pairs, [])
        assert not list(path.iterdir())
        bad = path / "unknown.txt"
        bad.write_text("alpha\n", encoding="utf-8")
        gap_error_test(path, "unknown.txt")
        bad.unlink()
        gap_format_self_test(path)
        legacy = path.with_suffix(".txt")
        legacy.write_text("alpha: go\n", encoding="utf-8")
        for action in (lambda: read_gaps(path), lambda: write_gaps(path, pairs, [])):
            diagnostic = ""
            try:
                action()
            except ValueError as error:
                diagnostic = str(error)
            assert "git rm tools/language_gaps.txt" in diagnostic
            assert "python3 -I tools/check_language_functions.py --write" in diagnostic


def gap_format_self_test(path: Path) -> None:
    """Given malformed language files, reject every format that could hide a gap."""
    file = path / "python.txt"
    for text in (
        "alpha\n",
        GAP_HEADER,
        GAP_HEADER + "alpha\nalpha\n",
        GAP_HEADER + "zeta\nalpha\n",
        GAP_HEADER + "alpha: go\n",
        GAP_HEADER + "alpha\n\n",
    ):
        file.write_text(text, encoding="utf-8")
        gap_error_test(path, "sorted unique function names")
    file.unlink()
    file.mkdir()
    gap_error_test(path, "unknown language gap file")
    file.rmdir()


def gap_error_test(path: Path, message: str) -> None:
    """Given invalid gap data, require a diagnostic instead of silently dropping it."""
    diagnostic = ""
    try:
        read_gaps(path)
    except ValueError as error:
        diagnostic = str(error)
    assert message in diagnostic


def self_test(all_names: list[str], have: dict[str, set[str]]) -> list[str]:
    """Take one function away from each language; the check must name it."""
    gap_self_test()
    # COBOL names can contain LATERAL; this is a name, not a deferred implementation.
    lost = {("cobol", "cone_lateral_to_base_u")}
    alias = ("cobol", "cone_lateral_to_base_u", "the name is CONE-LATERAL-TO-BASE-U")
    assert check(lost, [alias], set()) == []
    for reason in ("later", "not written", "to do", "todo", "tbd", "missing",
                   "not done", "under construction"):
        row = ("cobol", "cone_lateral_to_base_u", reason)
        assert any("this is no reason" in line for line in check(lost, [row], set()))
    out = []
    for language, there in have.items():
        name = next((n for n in all_names if spellings(n) & there), None)
        if name is None:
            out.append(f"self-test: {language}: no function was found")
            continue
        lost = absent(all_names, {language: there - spellings(name)})
        if f"{language}: {name} is absent" not in check(lost, [], set()):
            out.append(f"self-test: {language}: the absent function {name} was not found")
    return out


def dynamic_symbols(path: Path) -> set[str]:
    """Return the defined dynamic symbol names of a 64-bit little-endian ELF library."""
    data = path.read_bytes()
    if data[:4] != b"\x7fELF" or data[4] != 2 or data[5] != 1:
        sys.exit(f"{path}: not a 64-bit little-endian ELF library")
    shoff, shentsize, shnum = (
        int.from_bytes(data[o : o + n], "little") for o, n in ((0x28, 8), (0x3A, 2), (0x3C, 2))
    )
    sections = []
    for i in range(shnum):
        base = shoff + i * shentsize
        kind = int.from_bytes(data[base + 4 : base + 8], "little")
        offset, size = (
            int.from_bytes(data[base + o : base + o + 8], "little") for o in (0x18, 0x20)
        )
        link = int.from_bytes(data[base + 0x28 : base + 0x2C], "little")
        sections.append((kind, offset, size, link))
    found: set[str] = set()
    for kind, offset, size, link in sections:
        if kind != 11:  # SHT_DYNSYM
            continue
        _, str_offset, _, _ = sections[link]
        for at in range(offset, offset + size, 24):
            name = int.from_bytes(data[at : at + 4], "little")
            section = int.from_bytes(data[at + 6 : at + 8], "little")
            if name and section:
                end = data.index(b"\0", str_offset + name)
                found.add(data[str_offset + name : end].decode("ascii", "replace"))
    return found


def exports(root: Path, library: str) -> list[str]:
    """Compare the names in the header with the names in the compiled library."""
    there = {n for n in dynamic_symbols(Path(library)) if n.startswith("rm_")}
    want = c_names(root)
    out = [f"{n} is in the header and not in the library" for n in sorted(want - there)]
    return out + [f"{n} is in the library and not in the header" for n in sorted(there - want)]


def main() -> None:
    """Run the check that the arguments name."""
    all_names, rows, gap_file = functions(ROOT), exceptions(ROOT), ROOT / GAPS
    if not all_names:
        sys.exit("no function in capi/include/")
    have = {x: names(ROOT, x) for x in LANGUAGES if (ROOT / x).is_dir()}
    mode = sys.argv[1] if sys.argv[1:] else ""
    if mode == "--exports":
        errors = exports(ROOT, sys.argv[2])
    elif mode == "--self-test":
        errors = self_test(all_names, have)
    else:
        lost = absent(all_names, have)
        if mode == "--write":
            write_gaps(gap_file, lost, rows)
        errors = check(lost, rows, read_gaps(gap_file))
    if errors:
        sys.exit("\n".join(errors))
    print(f"languages: good, {len(all_names)} functions, {len(have)} languages")


if __name__ == "__main__":
    try:
        main()
    except ValueError as error:
        sys.exit(str(error))
