"""Write the Kotlin wrapper files, the exception list and the function table of the page.

The input is the Java class ViewFactor and the C headers. With ``--check`` nothing is written:
a difference between the files on disk and the generated text is an error.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = ROOT / "java/src/main/java/com/ricemath/viewfactor/ViewFactor.java"
JAVA_PAGE = ROOT / "java/README.md"
HEADERS = sorted((ROOT / "capi/include").glob("ricemath_viewfactor*.h"))
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/viewfactor/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
BEGIN = "<!-- kotlin-functions:begin -->"
END = "<!-- kotlin-functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_kotlin.py from the Java package.\n"
    "// Change the generator, then run it again.\n"
)
TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "double[]": "DoubleArray",
    "float[]": "FloatArray",
    "String": "String",
}
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "object", "when", "typeof", "interface"}
REASONS = {
    "error_kind": (
        "it works on a status code, and a status code never goes back to a Kotlin caller; "
        "read ViewFactorException.kind instead"
    ),
    "error_kind_name": (
        "it names a status code, and the package gives the kind as the ErrorKind enum instead"
    ),
    "polygon_view_factor": (
        "it takes two vertex lists of any length and a work buffer; "
        "the Java package does not offer it, so this package does not"
    ),
    "note_text": (
        "it names a note code; the package gives the note as text in MeasuredResult.warnings"
    ),
}
DEFAULT_REASON = "the Java package has no method for this form of the function"
SUFFIX = re.compile(r"^(.+?)(_f32)?(_u|_propagate)?(_f32)?$")
SIGNATURE = re.compile(
    r"/\*\*(?P<doc>(?:(?!\*/).)*?)\*/\s*public static (?P<ret>[\w\[\]]+) (?P<name>\w+)"
    r"\((?P<params>[^)]*)\) \{",
    re.DOTALL,
)


@dataclass(frozen=True)
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: tuple[tuple[str, str], ...]
    doc: str
    tags: tuple[tuple[str, str], ...]

    @property
    def category(self) -> str:
        """Give the C-name category that this method covers."""
        types = [t for t, _ in self.params]
        if self.name.endswith("Propagate"):
            return "propagate"
        if "Measured" in types:
            return "u"
        if any(t in ("float", "float[]", "RectF32") for t in types):
            return "f32"
        return "plain"


def camel(snake: str) -> str:
    """Turn a snake_case name into a camelCase name."""
    head, *rest = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def clean(text: str) -> str:
    """Remove the Javadoc markup from a text."""
    text = re.sub(r"<code>(.*?)</code>", r"`\1`", text)
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"</?p>", " ", text)
    text = re.sub(r"\*/", "", text)
    return " ".join(text.split())


def parse_doc(raw: str) -> tuple[str, tuple[tuple[str, str], ...]]:
    """Split a Javadoc body into the description and the tags."""
    lines = [re.sub(r"^\s*\*\s?", "", line) for line in raw.strip().splitlines()]
    body = "\n".join(lines)
    parts = re.split(r"(?m)^@", body)
    tags = []
    for part in parts[1:]:
        key, _, value = part.partition(" ")
        tags.append((key, clean(value)))
    return clean(parts[0]), tuple(tags)


def parse_java() -> list[Method]:
    """Read the public static methods of the Java class ViewFactor."""
    text = JAVA.read_text(encoding="utf-8")
    methods = []
    for m in SIGNATURE.finditer(text):
        params = []
        for item in filter(None, (p.strip() for p in m.group("params").split(","))):
            ptype, pname = item.rsplit(" ", 1)
            params.append((ptype, pname))
        doc, tags = parse_doc(m.group("doc"))
        methods.append(Method(m.group("name"), m.group("ret"), tuple(params), doc, tags))
    return methods


def header_names() -> list[str]:
    """Read the names of the C functions from the headers."""
    names: set[str] = set()
    for header in HEADERS:
        names |= set(re.findall(r"\b(rm_viewfactor_[a-z0-9_]+)\(", header.read_text("utf-8")))
    return sorted(names)


def c_category(name: str) -> tuple[str, str]:
    """Give the stem and the category of a C function name."""
    m = SUFFIX.match(name.removeprefix("rm_viewfactor_"))
    if m is None:
        return name, "plain"
    stem, f32, kind, f32_late = m.groups()
    single = bool(f32 or f32_late)
    if kind == "_propagate":
        return stem, "propagate"
    if kind == "_u":
        return stem, "u"
    return stem, "f32" if single else "plain"


def attach(
    methods: list[Method], names: list[str]
) -> tuple[dict[tuple[str, str], list[str]], list[str]]:
    """Map (Java name, category) to C names; also give the C names with no method."""
    have = {(m.name.removesuffix("Propagate"), m.category) for m in methods}
    mapped: dict[tuple[str, str], list[str]] = {}
    missing = []
    for c in names:
        stem, cat = c_category(c)
        key = (camel(stem), cat)
        if key in have:
            mapped.setdefault(key, []).append(c)
        else:
            missing.append(c)
    return mapped, missing


def reason(name: str) -> str:
    """Give the reason why a C function has no Kotlin call."""
    if name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    stem, _ = c_category(name)
    return REASONS.get(stem, DEFAULT_REASON)


def kname(name: str) -> str:
    """Escape a Kotlin keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def ktype(jtype: str) -> str:
    """Map a Java type to a Kotlin type."""
    return TYPES.get(jtype, jtype)


def kdoc(method: Method, cnames: list[str]) -> str:
    """Write the KDoc comment of one wrapper function."""
    lines = [method.doc or f"Calls `{method.name}` of the Java package."]
    out = ["/**"]
    out.extend(f" * {line}" for line in lines)
    if cnames:
        out.extend((" *", " * C functions: " + ", ".join(f"`{c}`" for c in cnames)))
    out.append(" *")
    for key, value in method.tags:
        if key == "param":
            pname, _, rest = value.partition(" ")
            out.append(f" * @param {pname} {rest}")
        elif key == "return":
            out.append(f" * @return {value}")
        elif key == "throws":
            out.append(" * @throws ViewFactorException " + value.partition(" ")[2])
    out.append(" */")
    return "\n".join(out)


def kfun(method: Method, cnames: list[str]) -> str:
    """Write one wrapper function."""
    params = []
    for ptype, pname in method.params:
        text = f"{kname(pname)}: {ktype(ptype)}"
        if pname == "corr":
            text = f"{kname(pname)}: DoubleArray? = null"
        params.append(text)
    args = ", ".join(kname(p) for _, p in method.params)
    ret = ktype(method.ret)
    return (
        f"{kdoc(method, cnames)}\n"
        f"fun {method.name}({', '.join(params)}): {ret} =\n"
        f"    JavaViewFactor.{method.name}({args})\n"
    )


def functions_file(methods: list[Method], mapped: dict[tuple[str, str], list[str]]) -> str:
    """Write the file with all wrapper functions."""
    head = (
        f"{BANNER}\n"
        '@file:JvmName("ViewFactorFunctions")\n\n'
        "package com.ricemath.viewfactor.kotlin\n\n"
        "import com.ricemath.viewfactor.ViewFactor as JavaViewFactor\n\n"
    )
    body = []
    for m in methods:
        key = (m.name.removesuffix("Propagate"), m.category)
        body.append(kfun(m, mapped.get(key, [])))
    return head + "\n".join(body)


def types_file() -> str:
    """Write the file with the type names and the helper for a measured number."""
    return (
        f"{BANNER}\n"
        "package com.ricemath.viewfactor.kotlin\n\n"
        "/** A rectangle with the sides x0 to x1 and y0 to y1 (double precision). */\n"
        "typealias Rect = com.ricemath.viewfactor.Rect\n\n"
        "/** A rectangle with the sides x0 to x1 and y0 to y1 (single precision). */\n"
        "typealias RectF32 = com.ricemath.viewfactor.RectF32\n\n"
        "/** One measured number: a value and its standard deviation. */\n"
        "typealias Measured = com.ricemath.viewfactor.Measured\n\n"
        "/** A result with `value`, `stdDev`, `gradient` and `warnings`. */\n"
        "typealias MeasuredResult = com.ricemath.viewfactor.MeasuredResult\n\n"
        "/** The kind of an error of the library. */\n"
        "typealias ErrorKind = com.ricemath.viewfactor.ErrorKind\n\n"
        "/** The error that a call throws when the library rejects the input. */\n"
        "typealias ViewFactorException = com.ricemath.viewfactor.ViewFactorException\n\n"
        "/**\n"
        " * Makes a measured number.\n"
        " *\n"
        " * @param value the nominal value\n"
        " * @param stdDev the standard deviation; finite and not negative; 0 for an exact input\n"
        " * @return the measured number\n"
        " */\n"
        "fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)\n"
    )


def tsv_text(missing: list[str]) -> str:
    """Write the exception list."""
    return "".join(f"{c}\t{reason(c)}\n" for c in missing)


def unit_of(text: str) -> str:
    """Give the text of the last pair of parentheses of a tag, or 'see the function'."""
    found = re.findall(r"\(([^()]*)\)", text)
    return found[-1] if found else "see the function"


def table(methods: list[Method]) -> str:
    """Write the function table of the page: one line for each function name."""
    rows = ["| Function | Inputs (unit) | Result (unit) | Forms |", "|---|---|---|---|"]
    seen: dict[str, list[Method]] = {}
    for m in methods:
        seen.setdefault(m.name, []).append(m)
    for name, group in seen.items():
        first = next((g for g in group if g.category in ("plain", "propagate")), group[0])
        inputs = []
        for key, value in first.tags:
            if key == "param":
                pname, _, rest = value.partition(" ")
                inputs.append(f"`{pname}` ({unit_of(rest)})")
        if not inputs:
            inputs = [", ".join(f"`{p}` ({t})" for t, p in first.params) or "none"]
        result = next((v for k, v in first.tags if k == "return"), "see the function")
        forms = ", ".join(sorted({g.category for g in group}))
        rows.append(f"| `{name}` | {'; '.join(inputs)} | {result} | {forms} |")
    return "\n".join(rows)


def java_sections() -> str:
    """Copy the function sections of the Java page that describe the plain calls."""
    text = JAVA_PAGE.read_text(encoding="utf-8")
    start = text.index("### version")
    stop = text.index("\n## ", start)
    return text[start:stop].strip()


def page_region(methods: list[Method], missing: list[str]) -> str:
    """Write the generated part of the page."""
    absent = "\n".join(f"- `{c}`: {reason(c)}." for c in missing)
    java_note = re.search(r"(?m)^Not in this language:.*$", JAVA_PAGE.read_text("utf-8"))
    note = java_note.group(0) if java_note else ""
    return (
        f"{BEGIN}\n\n### Table of functions\n\n{table(methods)}\n\n"
        f"{note}\n\nFunctions of the C library without a Kotlin call:\n\n{absent}\n\n"
        f"### Each function\n\n{java_sections()}\n\n{END}"
    )


def wanted_files() -> dict[Path, str]:
    """Build the text of every generated file."""
    methods = parse_java()
    mapped, missing = attach(methods, header_names())
    files = {
        OUT / "ViewFactorFunctions.kt": functions_file(methods, mapped),
        OUT / "Types.kt": types_file(),
        TSV: tsv_text(missing),
    }
    page = PAGE.read_text(encoding="utf-8")
    region = page_region(methods, missing)
    if BEGIN in page and END in page:
        pre, rest = page.split(BEGIN, 1)
        post = rest.split(END, 1)[1]
        files[PAGE] = pre + region + post
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    check = "--check" in argv
    bad = 0
    for path, text in wanted_files().items():
        have = path.read_text(encoding="utf-8") if path.is_file() else None
        if have == text:
            continue
        if check:
            print(f"gen_kotlin: {path.relative_to(ROOT)} differs from the generated text")
            bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
