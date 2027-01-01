"""Write the Swift wrapper files, the exception list, the replay table and the page table.

The input is the C headers of the C library. With ``--check`` nothing is written: a difference
between the files on disk and the generated text is an error.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_kotlin import camel

ROOT = Path(__file__).resolve().parent.parent
HEADERS = sorted((ROOT / "capi/include").glob("ricemath_viewfactor*.h"))
OUT = ROOT / "swift/Sources/RiceMathViewfactor"
TEST_OUT = ROOT / "swift/tests/RiceMathViewfactorTests"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
JAVA_PAGE = ROOT / "java/README.md"
BEGIN = "<!-- swift-functions:begin -->"
END = "<!-- swift-functions:end -->"
BANNER = (
    "// DO NOT EDIT: written by tools/gen_swift.py from the C headers.\n"
    "// Change the generator, then run it again.\n\n"
)
SUFFIX = re.compile(r"^(.+?)(_f32)?(_u|_propagate)?(_f32)?$")
SIGNATURE = re.compile(r"^[\w ]+?[ *](rm_viewfactor_\w+)\((.*)\);$", re.MULTILINE)
EXCLUDED = {
    "error_kind": "it works on a status code; read ViewFactorError.kind instead",
    "error_kind_name": "it names a status code; the package gives the kind as the ErrorKind enum",
    "polygon_view_factor": (
        "it takes two vertex lists of any length and a work buffer; this package does not offer it"
    ),
}
BY_HAND = {"version", "note_text"}
KEYWORDS = {"in", "is", "as", "var", "let", "func", "init", "self", "default", "repeat", "case"}
PAGE_FIXES = (
    ("`ViewFactorException`", "`ViewFactorError`"),
    ("`INVALID_INPUT`", "`.invalidInput`"),
    ("`NO_VALUE`", "`.noValue`"),
    ("a Java program", "a Swift program"),
    ("`null`", "`nil`"),
    ("Java", "Swift"),
)
PRECISIONS = (("Double", "", "double"), ("Float", "F32", "float"))


@dataclass(frozen=True)
class CFunc:
    """One function of the C headers."""

    name: str
    params: tuple[tuple[str, str], ...]

    @property
    def split(self) -> tuple[str, str]:
        """Give the stem and the form: plain, f32, u, f32_u, propagate or propagate_f32."""
        m = SUFFIX.match(self.name.removeprefix("rm_viewfactor_"))
        if m is None:
            return self.name, "plain"
        stem, early, kind, late = m.groups()
        single = "_f32" if early or late else ""
        label = {"_u": "u", "_propagate": "propagate"}.get(kind or "", "")
        if label == "u":
            return stem, f"f32_{label}" if single else label
        if label:
            return stem, label + single
        return stem, "f32" if single else "plain"

    @property
    def stem(self) -> str:
        """Give the stem of the name."""
        return self.split[0]

    @property
    def form(self) -> str:
        """Give the form of the function."""
        return self.split[1]

    @property
    def single(self) -> bool:
        """Tell if the function works in single precision."""
        return "f32" in self.form

    @property
    def swift_name(self) -> str:
        """Give the Swift name."""
        name = camel(self.stem)
        return name + "Propagate" if self.form.startswith("propagate") else name


@dataclass
class Plan:
    """The pieces of one wrapper function."""

    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    nest: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    ret: str = ""
    post: str = ""


def sname(name: str) -> str:
    """Give the Swift name of a parameter."""
    text = camel(name)
    return f"`{text}`" if text in KEYWORDS else text


def parse_headers() -> list[CFunc]:
    """Read the functions of the C headers."""
    found: dict[str, CFunc] = {}
    for header in HEADERS:
        for m in SIGNATURE.finditer(header.read_text(encoding="utf-8")):
            params = []
            for item in filter(None, (p.strip() for p in m.group(2).split(","))):
                if item == "void":
                    continue
                head, name = re.match(r"(.*?)(\w+)$", item).groups()  # type: ignore[union-attr]
                params.append((head.strip(), name))
            if any(
                m.group(1).endswith(suffix) and
                m.group(1).removesuffix(suffix) + "(" in header.read_text(encoding="utf-8")
                for suffix in ("_ratio", "_i64")
            ):
                EXCLUDED[m.group(1).removeprefix("rm_viewfactor_")] = (
                    "the forms of this language come with its own task"
                )
            found[m.group(1)] = CFunc(m.group(1), tuple(params))
    return sorted(found.values(), key=lambda f: f.name)


def indent(lines: list[str], depth: int) -> list[str]:
    """Indent lines by a number of 4-space steps."""
    return ["    " * depth + line for line in lines]


def render(plan: Plan, name: str) -> str:
    """Write one Swift function from its plan."""
    head = f"public func {name}({', '.join(plan.sig)}) throws -> {plan.ret} {{"
    lines = plan.pre.copy()
    lines.append("try checked { detailP in")
    depth = 1
    for opener in plan.nest:
        lines.extend(indent([opener], depth))
        depth += 1
    call = f"rm_viewfactor_{{c}}({', '.join([*plan.args, 'detailP'])})"
    lines.extend(indent([call], depth))
    for level in range(depth - 1, 0, -1):
        lines.extend(indent(["}"], level))
    lines.extend(("}", plan.post))
    body = "\n".join(indent(lines, 1))
    return f"/// Calls the C function `{{c}}`.\n{head}\n{body}\n}}\n"


def real_param(plan: Plan, cname: str, swift: str) -> None:
    """Add one number parameter."""
    name = sname(cname)
    plan.sig.append(f"_ {name}: {swift}")
    plan.args.append(name)


def array_param(plan: Plan, cname: str, swift: str, *, counted: bool) -> None:
    """Add one array parameter with its pointer, and its length when the C function has one."""
    name = sname(cname)
    plan.sig.append(f"_ {name}: [{swift}]")
    plan.nest.append(f"{name}.withUnsafeBufferPointer {{ {name}P in")
    plan.args.append(f"{name}P.baseAddress")
    if counted:
        plan.args.append(f"{name}P.count")


def direct_plan(func: CFunc) -> Plan:
    """Build the plan of a plain or measured call (the forms plain, f32, u and f32_u)."""
    suffix = "F32" if func.single else ""
    swift = "Float" if func.single else "Double"
    plan = Plan()
    items = list(func.params[:-1])
    index = 0
    while index < len(items):
        ctype, cname = items[index]
        name = sname(cname)
        counted = index + 1 < len(items) and items[index + 1][1] == cname + "_len"
        if ctype in ("double", "float", "uint32_t"):
            real_param(plan, cname, "UInt32" if ctype == "uint32_t" else swift)
        elif ctype.startswith("rm_measured_out"):
            plan.pre.append("var out = " + ctype.replace(" *", "") + "()")
            plan.args.append("&out")
            plan.ret = f"MeasuredResult{suffix}"
            plan.post = "return MeasuredResult" + suffix + "(out)"
        elif ctype.startswith("rm_measured"):
            plan.sig.append(f"_ {name}: Measured{suffix}")
            plan.args.append(f"{name}.c")
        elif cname == "out":
            plan.pre.append(f"var out: {swift} = 0")
            plan.args.append("&out")
            plan.ret = swift
            plan.post = "return out"
        elif "rect" in ctype:
            kind = "RectMeasured" if "measured" in ctype else "Rect"
            plan.sig.append(f"_ {name}: {kind}{suffix}")
            plan.nest.append(f"withUnsafePointer(to: {name}.c) {{ {name}P in")
            plan.args.append(f"{name}P")
        else:
            array_param(plan, cname, swift, counted=counted)
            if not counted:
                plan.pre.append(f'try requireLength({name}.count, 3, "{cname}", {index})')
        index += 2 if counted else 1
    return plan


def gray_plan(func: CFunc) -> Plan:
    """Build the plan of the gray enclosure heat flows."""
    swift = "Float" if func.single else "Double"
    plan = Plan(ret=f"[{swift}]")
    plan.sig.append("_ n: Int")
    plan.args.append("n")
    plan.pre.append('try requireRange(n, 1, 46340, "n", 0)')
    for cname in ("f", "area", "emissivity", "eb"):
        array_param(plan, cname, swift, counted=True)
    plan.pre.extend((
        f"var work = [{swift}](repeating: 0, count: n * (n + 1))",
        f"var q = [{swift}](repeating: 0, count: n)",
    ))
    for buffer in ("work", "q"):
        plan.nest.append(f"{buffer}.withUnsafeMutableBufferPointer {{ {buffer}P in")
        plan.args.extend([f"{buffer}P.baseAddress", f"{buffer}P.count"])
    plan.post = "return q"
    return plan


def propagate_plan(func: CFunc) -> Plan:
    """Build the plan of a propagation call (arrays of values and standard deviations)."""
    swift = "Float" if func.single else "Double"
    suffix = "F32" if func.single else ""
    plan = Plan(ret=f"PropagatedResult{suffix}")
    plan.sig = [f"_ value: [{swift}]", f"_ stdDev: [{swift}]"]
    shields = any(t == "uint32_t" for t, _ in func.params)
    if shields:
        plan.sig.append("_ shields: UInt32")
    plan.sig.append(f"corr: [{swift}]? = nil")
    plan.pre = [
        'try requireLength(stdDev.count, value.count, "stdDev", 1)',
        'if let corr { try requireLength(corr.count, value.count * value.count, "corr", 2) }',
        f"var outValue: {swift} = 0",
        f"var outStdDev: {swift} = 0",
        "var outNote: Int32 = 0",
        f"var gradient = [{swift}](repeating: 0, count: value.count)",
    ]
    plan.nest = [
        "value.withUnsafeBufferPointer { valueP in",
        "stdDev.withUnsafeBufferPointer { stdDevP in",
        "gradient.withUnsafeMutableBufferPointer { gradientP in",
        "withOptionalBuffer(corr) { corrP in",
    ]
    plan.args = ["valueP.baseAddress", "stdDevP.baseAddress", "corrP"]
    if shields:
        plan.args.append("shields")
    plan.args += ["&outValue", "&outStdDev", "&outNote", "gradientP.baseAddress"]
    plan.post = (
        f"return PropagatedResult{suffix}(value: outValue, stdDev: outStdDev, note: outNote, "
        "gradient: gradient)"
    )
    return plan


def plan_of(func: CFunc) -> Plan:
    """Choose the plan of a function."""
    if func.stem == "gray_enclosure_heat_flows":
        return gray_plan(func)
    if func.form.startswith("propagate"):
        return propagate_plan(func)
    return direct_plan(func)


def wrapped(funcs: list[CFunc]) -> list[CFunc]:
    """Give the functions that get a generated wrapper."""
    return [f for f in funcs if f.stem not in EXCLUDED and f.stem not in BY_HAND]


def functions_file(funcs: list[CFunc]) -> str:
    """Write the file with all wrapper functions."""
    parts = [BANNER + "import CRiceMathViewfactor\n"]
    for func in wrapped(funcs):
        text = render(plan_of(func), func.swift_name)
        parts.append(text.replace("{c}", func.name.removeprefix("rm_viewfactor_")))
    return "\n".join(parts)


def types_file() -> str:
    """Write the file with the types of the package."""
    parts = [BANNER + "import CRiceMathViewfactor\n"]
    for swift, s, c in PRECISIONS:
        cs = "_f32" if s else ""
        parts.append(
            f"""/// A rectangle with the sides x0 to x1 and y0 to y1 ({c} precision).
public struct Rect{s}: Sendable, Equatable {{
    public var x0: {swift}
    public var x1: {swift}
    public var y0: {swift}
    public var y1: {swift}

    /// Makes a rectangle.
    public init(x0: {swift}, x1: {swift}, y0: {swift}, y1: {swift}) {{
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }}

    var c: rm_viewfactor_rect{cs} {{
        rm_viewfactor_rect{cs}(x0: x0, x1: x1, y0: y0, y1: y1)
    }}
}}

/// One measured number: a value and its standard deviation ({c} precision).
public struct Measured{s}: Sendable, Equatable {{
    public var value: {swift}
    public var stdDev: {swift}

    /// Makes a measured number; the standard deviation 0 is an exact input.
    public init(_ value: {swift}, stdDev: {swift} = 0) {{
        self.value = value
        self.stdDev = stdDev
    }}

    var c: rm_measured{cs} {{
        rm_measured{cs}(value: value, std_dev: stdDev)
    }}
}}

/// A rectangle whose sides are measured numbers ({c} precision).
public struct RectMeasured{s}: Sendable, Equatable {{
    public var x0: Measured{s}
    public var x1: Measured{s}
    public var y0: Measured{s}
    public var y1: Measured{s}

    /// Makes a rectangle of measured sides.
    public init(x0: Measured{s}, x1: Measured{s}, y0: Measured{s}, y1: Measured{s}) {{
        self.x0 = x0
        self.x1 = x1
        self.y0 = y0
        self.y1 = y1
    }}

    var c: rm_viewfactor_rect_measured{cs} {{
        rm_viewfactor_rect_measured{cs}(x0: x0.c, x1: x1.c, y0: y0.c, y1: y1.c)
    }}
}}

/// The result of a call with measured inputs ({c} precision).
public struct MeasuredResult{s}: Sendable, Equatable {{
    /// The nominal result.
    public let value: {swift}
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: {swift}
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?

    init(_ out: rm_measured_out{cs}) {{
        value = out.value
        stdDev = out.std_dev
        noteCode = out.note
        note = out.note == 0 ? nil : noteText(out.note)
    }}
}}

/// The result of a propagation call with a gradient ({c} precision).
public struct PropagatedResult{s}: Sendable, Equatable {{
    /// The nominal result.
    public let value: {swift}
    /// The standard deviation of the result, in the unit of the result.
    public let stdDev: {swift}
    /// The note code; 0 when there is no note.
    public let noteCode: Int32
    /// The note as text, or nil when there is no note.
    public let note: String?
    /// The partial derivatives of the result for each input.
    public let gradient: [{swift}]

    init(value: {swift}, stdDev: {swift}, note: Int32, gradient: [{swift}]) {{
        self.value = value
        self.stdDev = stdDev
        self.noteCode = note
        self.note = note == 0 ? nil : noteText(note)
        self.gradient = gradient
    }}
}}
"""
        )
    return "\n".join(parts)


def replay_entry(func: CFunc) -> str | None:
    """Write one line of the replay table, or None when the call has no number list form."""
    if func.stem == "gray_enclosure_heat_flows" or func.stem in EXCLUDED:
        return None
    swift = "Float" if func.single else "Double"
    args = []
    at = 0
    items = list(func.params[:-2])
    for index, (ctype, cname) in enumerate(items):
        if cname.endswith("_len") or ctype == "size_t":
            continue
        if "rect" in ctype:
            sides = ", ".join(f"{s}: v[{at + i}]" for i, s in enumerate(("x0", "x1", "y0", "y1")))
            args.append(f"Rect{'F32' if func.single else ''}({sides})")
            at += 4
        elif ctype.startswith("const"):
            nxt = items[index + 1][1] if index + 1 < len(items) else ""
            width = "" if nxt == cname + "_len" else f"{at}..<{at + 3}"
            args.append(f"Array(v[{width or f'{at}...'}])")
            at += 3 if width else 0
        else:
            args.append(f"UInt32(v[{at}])" if ctype == "uint32_t" else f"v[{at}]")
            at += 1
    call = f"try {func.swift_name}({', '.join(args)})"
    return f'    "{func.stem}": {{ (v: [{swift}]) throws -> {swift} in {call} }},'


def replay_file(funcs: list[CFunc]) -> str:
    """Write the file with the replay tables of the tests."""
    parts = [BANNER + "@testable import RiceMathViewfactor\n"]
    kinds = (("plain", "Double", "replayDouble"), ("f32", "Float", "replayFloat"))
    for form, swift, label in kinds:
        parts.append(f"let {label}: [String: @Sendable ([{swift}]) throws -> {swift}] = [")
        rows = [replay_entry(f) for f in funcs if f.form == form and f.stem not in BY_HAND]
        parts.extend(r for r in rows if r)
        parts.append("]\n")
    return "\n".join(parts)


def missing_of(funcs: list[CFunc]) -> list[tuple[str, str]]:
    """Give the C functions with no Swift call and the reason for each."""
    return [(f.name, EXCLUDED[f.stem]) for f in funcs if f.stem in EXCLUDED]


def tsv_text(funcs: list[CFunc]) -> str:
    """Write the exception list."""
    return "".join(f"{n}\t{r}\n" for n, r in missing_of(funcs))


def java_sections() -> dict[str, str]:
    """Read the function sections of the Java page: the section text by Java function name."""
    text = JAVA_PAGE.read_text(encoding="utf-8")
    start = text.index("### version")
    stop = text.index("\n## ", start)
    sections: dict[str, str] = {}
    for part in re.split(r"(?m)^(?=### )", text[start:stop]):
        if part.strip():
            sections[part.split("\n", 1)[0].removeprefix("### ").strip()] = part.strip()
    return sections


def fix_line(line: str) -> str:
    """Change the Java words of one line of a section to Swift words."""
    if line.startswith(("**In plain words:**", "###")):
        return line
    for old, new in PAGE_FIXES:
        line = line.replace(old, new)
    return line


def table_row(name: str, section: str, forms: list[str]) -> str:
    """Write one line of the table for a function."""
    inputs = re.search(r"\*\*Inputs:\*\* (.*?)(?:  )?$", section, re.MULTILINE)
    result = re.search(r"\*\*Result:\*\* (.*?)(?:  )?$", section, re.MULTILINE)
    given = inputs.group(1) if inputs else "none"
    pairs = re.findall(r"`(\w+)` \(([^()]*(?:\([^()]*\))?[^()]*)\)", given)
    cell = "; ".join(f"`{n}` ({u})" for n, u in pairs) or given.replace("|", "/")
    gives = (result.group(1) if result else "see the function").replace("|", "/")
    return f"| `{name}` | {cell} | {gives} | {', '.join(forms)} |"


def propagate_row(name: str) -> str:
    """Write the table line of a propagation function."""
    plain = name.removesuffix("Propagate")
    return (
        f"| `{name}` | `value` and `stdDev` (arrays; the order and the units of `{plain}`); "
        "`corr` (optional matrix of correlations, no unit) | value (unit of the result), "
        "standard deviation (unit of the result), note and gradient | Double, Float |"
    )


def page_region(funcs: list[CFunc]) -> str:
    """Write the generated part of the page."""
    sections = java_sections()
    forms: dict[str, list[str]] = {}
    for func in wrapped(funcs):
        label = {"plain": "Double", "f32": "Float", "u": "Measured", "f32_u": "MeasuredF32"}.get(
            func.form, "arrays"
        )
        forms.setdefault(func.swift_name, []).append(label)
    rows = ["| Function | Inputs (unit) | Result (unit) | Forms |", "|---|---|---|---|"]
    props = [n for n in forms if n.endswith("Propagate")]
    for name, labels in forms.items():
        if name in props:
            rows.append(propagate_row(name))
        elif name in sections:
            rows.append(table_row(name, fix_line_all(sections[name]), labels))
    rows.extend((
        "| `version` | none | the version text of the C library | text |",
        "| `noteText` | `note` (note code, no unit) | the text of the note | text |",
    ))
    absent = "\n".join(f"- `{c}`: {r}." for c, r in missing_of(funcs))
    body = "\n\n".join(fix_line_all(sections[n]) for n in sections if n in {*forms, "version"})
    return (
        f"{BEGIN}\n\n### Table of functions\n\n" + "\n".join(rows) + "\n\n"
        f"Each function above also has a `Propagate` form ({len(props)} of them), which takes "
        "arrays of values and standard deviations and an optional correlation matrix.\n\n"
        f"Functions of the C library without a Swift call:\n\n{absent}\n\n"
        f"### Each function\n\n{body}\n\n{END}"
    )


def fix_line_all(section: str) -> str:
    """Change the Java words of a whole section to Swift words."""
    return "\n".join(fix_line(line) for line in section.splitlines())


def wanted_files() -> dict[Path, str]:
    """Build the text of every generated file."""
    funcs = parse_headers()
    files = {
        OUT / "Functions.swift": functions_file(funcs),
        OUT / "Types.swift": types_file(),
        TEST_OUT / "ReplayTable.swift": replay_file(funcs),
        TSV: tsv_text(funcs),
    }
    page = PAGE.read_text(encoding="utf-8") if PAGE.is_file() else ""
    if BEGIN in page and END in page:
        pre, rest = page.split(BEGIN, 1)
        files[PAGE] = pre + page_region(funcs) + rest.split(END, 1)[1]
    return files


def main(argv: list[str]) -> int:
    """Write the generated files, or with --check report each difference."""
    check = "--check" in argv
    stale = [
        (path, text)
        for path, text in wanted_files().items()
        if not path.is_file() or path.read_text(encoding="utf-8") != text
    ]
    for path, text in stale:
        if check:
            print(f"gen_swift: {path.relative_to(ROOT)} differs from the generated text")
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return int(check and bool(stale))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
