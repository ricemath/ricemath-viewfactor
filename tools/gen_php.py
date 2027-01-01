"""Make the PHP declarations, the wrapper classes and the function table of the page.

Standard library only. `python3 -I tools/gen_php.py` writes the files;
`python3 -I tools/gen_php.py --check` fails when a file is out of date.
"""

import re
import sys
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_kotlin import camel  # type: ignore[import-not-found]

ROOT = Path(__file__).resolve().parent.parent
HEADERS = (
    "ricemath_viewfactor.h",
    "ricemath_viewfactor_uncertain.h",
    "ricemath_viewfactor_measured.h",
    "ricemath_viewfactor_propagate.h",
)
PREFIX = "rm_viewfactor_"
BANNER = "DO NOT EDIT: made by tools/gen_php.py from the C headers."
SPECIAL = {"error_kind", "error_kind_name", "note_text", "version"}
BEGIN = "<!-- {0}:begin -->"
END = "<!-- {0}:end -->"
PARAM = re.compile(r"^(const\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*(\*?)\s*([A-Za-z_][A-Za-z0-9_]*)$")
GRAY = """        $count = max($n, 0);
        $ffi = Library::ffi();
        $out = Support::zeros('{T}', $count);
        $work = Support::zeros('{T}', $count * ($count + 1));
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->{C}($n, Support::array('{T}', $f), count($f), Support::array('{T}', $area),
            count($area), Support::array('{T}', $emissivity), count($emissivity),
            Support::array('{T}', $eb), count($eb), $work, $count * ($count + 1), $out, $count,
            FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, $count);
"""
POLYGON = """        $ffi = Library::ffi();
        $workLength = 3 * (intdiv(count($a), 3) + intdiv(count($b), 3)) + 8;
        $work = Support::zeros('{T}', $workLength);
        $out = Support::zeros('{T}', 5);
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->{C}(Support::array('{T}', $a), intdiv(count($a), 3),
            Support::array('{T}', $b), intdiv(count($b), 3), $work, $workLength, $flatTol, $relTol,
            $maxDepth, $maxLeaves, $out, FFI::addr($detail));
        if ($code !== 0) {
            Support::fail($code, $detail);
        }
        return Support::list($out, 5);
"""
SPECIAL_BODIES = {
    "gray_enclosure_heat_flows": (
        "array $f, array $area, array $emissivity, array $eb", "int $n", GRAY, "array"),
    "polygon_view_factor": (
        "array $b, float $flatTol, float $relTol, int $maxDepth, int $maxLeaves",
        "array $a", POLYGON, "array"),
}


@dataclass
class Func:
    """One C function: name without prefix, return type and (type, name) parameters."""

    name: str
    ret: str
    params: list[tuple[str, str]]


def strip_comments(text: str) -> str:
    """Remove C comments and preprocessor lines."""
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    return "\n".join(x for x in text.splitlines() if not x.lstrip().startswith("#"))


def read_headers(root: Path) -> str:
    """Return the text of the four headers without comments and preprocessor lines."""
    parts = [(root / "capi/include" / h).read_text(encoding="utf-8") for h in HEADERS]
    return "\n".join(strip_comments(p) for p in parts)


def parse_types(text: str) -> list[str]:
    """Return each typedef of struct type one time, in header order."""
    seen: set[str] = set()
    out = []
    for m in re.finditer(r"^typedef struct[^\n]*;$", text, re.MULTILINE):
        line = m.group(0)
        name = re.search(r"\}\s*(\w+);$", line)
        key = name.group(1) if name else line
        if key not in seen:
            seen.add(key)
            out.append(line)
    return out


def parse_param(raw: str) -> tuple[str, str]:
    """Split one parameter into its C type text and its name."""
    m = PARAM.match(raw.strip())
    if m is None:
        message = f"cannot read parameter: {raw!r}"
        raise ValueError(message)
    const, base, star, name = m.groups()
    return (f"{const or ''}{base}{' *' if star else ''}".strip(), name)


def parse_functions(text: str) -> list[Func]:
    """Return the function declarations of the headers."""
    out = []
    pattern = r"^((?:const\s+)?[A-Za-z0-9_]+\s*\*?)\s*(rm_viewfactor_\w+)\((.*)\);$"
    for m in re.finditer(pattern, text, re.MULTILINE):
        ret, name, args = m.groups()
        raw = [] if args.strip() == "void" else [a for a in args.split(",") if a.strip()]
        out.append(Func(name[len(PREFIX):], ret.strip(), [parse_param(a) for a in raw]))
    return out


def declarations(text: str, funcs: list[Func]) -> str:
    """Return the cdef text: each type one time, then each function."""
    lines = parse_types(text)
    for f in funcs:
        args = ", ".join(f"{t}{'' if t.endswith('*') else ' '}{n}" for t, n in f.params)
        ret = f.ret if f.ret.endswith("*") else f.ret + " "
        lines.append(f"{ret}{PREFIX}{f.name}({args or 'void'});")
    return "\n".join(lines) + "\n"


def classify(name: str) -> tuple[str, str]:
    """Return the base name and the variant of a function name."""
    for suffix, variant in (
        ("_propagate_f32", "propagate_f32"), ("_propagate", "propagate"),
        ("_f32_u", "f32_u"), ("_u", "u"), ("_f32", "f32"),
    ):
        if name.endswith(suffix):
            return name[: -len(suffix)], variant
    return name, "plain"


def ctype(t: str) -> str:
    """Return the element type name of a C type text."""
    return t.replace("const ", "").replace("*", "").strip()


def is_real(t: str) -> bool:
    """Tell if a C type is a floating type."""
    return t in {"double", "float"}


class Body:
    """Collect the PHP lines of one wrapper method."""

    def __init__(self) -> None:
        """Start with no line, no PHP parameter and no call argument."""
        self.decl: list[str] = []
        self.prep: list[str] = []
        self.args: list[str] = []
        self.ret = "float"
        self.final = ""


def add_param(b: Body, params: list[tuple[str, str]], i: int) -> int:
    """Add the parameter at index `i`; return how many C parameters it used."""
    t, n = params[i]
    var = "$" + camel(n)
    nxt = params[i + 1] if i + 1 < len(params) else ("", "")
    if is_real(t):
        b.decl.append(f"float {var}")
        b.args.append(var)
    elif t == "uint32_t":
        b.decl.append(f"int {var}")
        b.args.append(var)
    elif t in {"rm_measured", "rm_measured_f32"}:
        b.decl.append(f"Measured {var}")
        b.prep.append(f"{var}C = Support::measured('{t}', {var});")
        b.args.append(f"{var}C")
    elif t.startswith("const rm_viewfactor_rect_measured"):
        b.decl.append(f"array {var}")
        b.prep.append(f"{var}C = Support::rectMeasured('{ctype(t)}', {var});")
        b.args.append(f"FFI::addr({var}C)")
    elif t.startswith("const rm_viewfactor_rect"):
        b.decl.append(f"array {var}")
        b.prep.append(f"{var}C = Support::rect('{ctype(t)}', {var});")
        b.args.append(f"FFI::addr({var}C)")
    elif t.startswith("const ") and nxt[1] == n + "_len":
        b.decl.append(f"array {var}")
        b.args.extend([f"Support::array('{ctype(t)}', {var})", f"count({var})"])
        return 2
    elif t.startswith("const "):
        b.decl.append(f"array {var}")
        b.args.append(f"Support::array('{ctype(t)}', {var})")
    else:
        return add_out(b, t, n)
    return 1


def add_out(b: Body, t: str, name: str) -> int:
    """Add an output or detail parameter."""
    if name == "detail":
        b.args.append("FFI::addr($detail)")
    elif t.startswith("rm_measured_out"):
        b.prep.append(f"$out = $ffi->new('{ctype(t)}');")
        b.args.append("FFI::addr($out)")
        b.ret = "MeasuredResult"
        b.final = "return Support::measuredResult($out);"
    else:
        b.prep.append(f"$out = $ffi->new('{ctype(t)}');")
        b.args.append("FFI::addr($out)")
        b.final = "return $out->cdata;"
    return 1


def plain_method(f: Func, php_name: str) -> str:
    """Return the PHP method text for a plain or measured function."""
    c = f"{PREFIX}{f.name}"
    if f.name.split("_f32")[0] in SPECIAL_BODIES:
        base = f.name.removesuffix("_f32")
        first, second, body, ret = SPECIAL_BODIES[base]
        elem = "float" if f.name.endswith("_f32") else "double"
        text = body.replace("{T}", elem).replace("{C}", c)
        sig = f"{second}, {first}"
        return method(php_name, sig, ret, text, f"Call {c}.")
    b = Body()
    i = 0
    while i < len(f.params):
        i += add_param(b, f.params, i)
    decl = ", ".join(b.decl)
    lines = [
        "        $ffi = Library::ffi();",
        "        $detail = $ffi->new('rm_viewfactor_error_detail');",
    ]
    lines += [f"        {p}" for p in b.prep]
    lines += [
        f"        $code = $ffi->{c}({', '.join(b.args)});",
        "        if ($code !== 0) {", "            Support::fail($code, $detail);", "        }",
        f"        {b.final}",
    ]
    return method(php_name, decl, b.ret, "\n".join(lines) + "\n", f"Call {c}.")


def propagate_method(f: Func, php_name: str) -> str:
    """Return the PHP method text for a correlated propagation function."""
    c = f"{PREFIX}{f.name}"
    elem = "float" if f.name.endswith("_f32") else "double"
    shields = any(n == "shields" for _, n in f.params)
    decl = "array $values, array $stdDevs, "
    decl += "int $shields, " if shields else ""
    decl += "?array $corr = null, bool $gradient = false"
    sh = "$shields, " if shields else ""
    text = f"""        $ffi = Library::ffi();
        $count = count($values);
        $outValue = $ffi->new('{elem}');
        $outStd = $ffi->new('{elem}');
        $outNote = $ffi->new('int32_t');
        $grad = $gradient ? Support::zeros('{elem}', $count) : null;
        $detail = $ffi->new('rm_viewfactor_error_detail');
        $code = $ffi->{c}(Support::array('{elem}', $values), Support::array('{elem}', $stdDevs),
            $corr === null ? null : Support::array('{elem}', $corr), {sh}FFI::addr($outValue),
            FFI::addr($outStd), FFI::addr($outNote), $grad, FFI::addr($detail));
        if ($code !== 0) {{
            Support::fail($code, $detail);
        }}
        return Support::propagateResult($outValue->cdata, $outStd->cdata, $outNote->cdata,
            $grad === null ? null : Support::list($grad, $count));
"""
    return method(php_name, decl, "PropagateResult", text, f"Call {c}.")


def method(name: str, decl: str, ret: str, body: str, doc: str) -> str:
    """Return one static method."""
    head = f"    /** {doc} */\n    public static function {name}({decl}): {ret}\n"
    return f"{head}    {{\n{body}    }}\n"


def php_class(name: str, methods: list[str], uses: str) -> str:
    """Return the text of one generated PHP class file."""
    return (
        f"<?php\n// {BANNER}\n\ndeclare(strict_types=1);\n\nnamespace RiceMath\\Viewfactor;\n\n"
        f"use FFI;\n\n/** {uses} */\nfinal class {name}\n{{\n" + "\n".join(methods) + "}\n"
    )


def build_classes(funcs: list[Func]) -> tuple[str, str]:
    """Return the text of ViewFactor.php and of ViewFactorUncertain.php."""
    plain, unc = [], []
    for f in funcs:
        if any(f.name.endswith(suffix) and any(
            other.name == f.name.removesuffix(suffix) for other in funcs
        ) for suffix in ("_ratio", "_i64")):
            continue
        base, variant = classify(f.name)
        if f.name in SPECIAL:
            if f.name == "version":
                plain.append(
                    method("version", "", "string",
                           "        return Library::ffi()->rm_viewfactor_version();\n",
                           f"Call {PREFIX}version."))
            continue
        name = camel(base)
        if variant == "plain":
            plain.append(plain_method(f, name))
        elif variant == "f32":
            plain.append(plain_method(f, name + "F32"))
        elif variant == "u":
            unc.append(plain_method(f, name))
        elif variant == "f32_u":
            unc.append(plain_method(f, name + "F32"))
        elif variant == "propagate":
            unc.append(propagate_method(f, name + "Propagate"))
        else:
            unc.append(propagate_method(f, name + "PropagateF32"))
    return (
        php_class("ViewFactor", plain, "The view factor functions: double, and float as F32."),
        php_class("ViewFactorUncertain", unc, "The functions with inputs that have a std dev."),
    )


def functions_md(root: Path) -> dict[str, dict[str, str]]:
    """Read the In plain words, Inputs and Result lines of each function of the shared page."""
    text = (root / "docs/pages/functions.md").read_text(encoding="utf-8")
    out: dict[str, dict[str, str]] = {}
    head = r"^### `?(\w+)`?[^\n]*\n(.*?)(?=^#{1,3} |\Z)"
    for m in re.finditer(head, text, re.MULTILINE | re.DOTALL):
        fields = {}
        for key in ("In plain words", "Inputs", "Result"):
            pat = rf"^\*\*{key}:\*\*[ \t]*(.+?)(?:  \n|\n\s*\n|\Z)"
            f = re.search(pat, m.group(2), re.MULTILINE | re.DOTALL)
            if f:
                fields[key] = " ".join(f.group(1).split())
        out[m.group(1)] = fields
    return out


def unit_of(inputs: str, name: str) -> str:
    """Return the unit word of an input from the Inputs line of the shared page."""
    m = re.search(rf"`{re.escape(name)}` \(([^)]*)\)", inputs)
    return m.group(1).split(",")[0].strip() if m else "number"


def table_and_sections(funcs: list[Func], docs: dict[str, dict[str, str]]) -> tuple[str, str]:
    """Return the function table and the per-function sections of the page."""
    rows = ["| Function | Forms | Inputs, with unit | Result, with unit |", "|---|---|---|---|"]
    sections = []
    for f in funcs:
        if f.name == "version":
            rows.append("| `version` | `version` | none | version text of the C library |")
            continue
        if any(f.name.endswith(suffix) and any(
            other.name == f.name.removesuffix(suffix) for other in funcs
        ) for suffix in ("_ratio", "_i64")):
            continue
        if f.name in SPECIAL or classify(f.name)[1] != "plain":
            continue
        info = docs.get(f.name, {})
        inputs = info.get("Inputs", "")
        cells = [
            f"{camel(n)} ({unit_of(inputs, n) if is_real(ctype(t)) else 'list'})"
            for t, n in f.params
            if n not in {"out", "detail", "work", "q"} and not n.endswith("_len")
        ]
        result = info.get("Result", "number").split(":")[0].rstrip(".")
        name = camel(f.name)
        forms = f"`{name}`, `{name}F32`"
        if f.name not in SPECIAL_BODIES and f.name != "shielded_plates_exchange":
            forms += f", `ViewFactorUncertain::{name}`"
        rows.append(f"| `{name}` | {forms} | {', '.join(cells)} | {result} |")
        if "In plain words" in info:
            sections.append(f"### {name}\n\n**In plain words:** {info['In plain words']}\n")
    return "\n".join(rows) + "\n", "\n".join(sections)


def replace_block(text: str, tag: str, block: str) -> str:
    """Replace the text between the two marker comments of `tag`."""
    start, end = BEGIN.format(tag), END.format(tag)
    head, rest = text.split(start, 1)
    _, tail = rest.split(end, 1)
    return f"{head}{start}\n{block}{end}{tail}"


def outputs(root: Path) -> dict[Path, str]:
    """Return the text of each file that this tool makes."""
    text = read_headers(root)
    funcs = parse_functions(text)
    plain, unc = build_classes(funcs)
    page = root / "php/README.md"
    table, sections = table_and_sections(funcs, functions_md(root))
    readme = replace_block(page.read_text(encoding="utf-8"), "functions", table)
    readme = replace_block(readme, "sections", sections + "\n")
    return {
        root / "php/src/declarations.h": declarations(text, funcs),
        root / "php/src/ViewFactor.php": plain,
        root / "php/src/ViewFactorUncertain.php": unc,
        page: readme,
        root / "php/not-in-this-package.tsv": (
            "function\treason\n"
            "rm_viewfactor_error_kind_name\tThe package gives the kind as the ErrorKind enum, "
            "so the name text of a status code is not needed.\n"
        ) + "".join(
            f"{PREFIX}{f.name}\tthe forms of this language come with its own task\n"
            for f in funcs if f.name.endswith(("_ratio", "_i64"))
        ),
    }


def main() -> int:
    """Write the files, or check them with --check."""
    want = outputs(ROOT)
    if "--check" in sys.argv:
        stale = [str(p) for p, t in want.items() if p.read_text(encoding="utf-8") != t]
        for p in stale:
            print(f"gen_php: out of date: {p}")
        return 1 if stale else 0
    for p, t in want.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
