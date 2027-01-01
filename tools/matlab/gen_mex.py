"""Generate the scalar, rectangle and vector MEX bindings from the public C declarations."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"


def wrapper(name: str, args: list[str], inputs: list[str]) -> str:
    """Render a documented namespace function."""
    usage = ", ".join(args)
    help_lines = [
        f"% {name.upper()} C library view factor binding.",
        f"% Usage: [out, err] = {name}({usage})",
    ]
    for arg in args:
        unit = "radians" if arg == "angle" else "lengths in one consistent unit"
        if arg in {"f12", "e1", "e2", "e_shield"}:
            unit = "dimensionless"
        if name == "reciprocity" and arg in {"a1", "a2"}:
            unit = "area in the square of the length unit"
        if arg == "shields":
            unit = "integer count, 0 through 2^32-1"
        help_lines.append(f"% Input {arg}: real array; {unit}.")
    help_lines += [
        "% Output: dimensionless array; broadcast shape; single if any input is single.",
        "% Rectangle inputs: scalar structs with x0, x1, y0, y1 coordinate arrays.",
        "% Errors: ricemath:viewfactor:<C kind name>, with C detail text.",
    ]
    checks = ""
    for arg in args:
        if f"{arg}.x0" in inputs:
            checks += (
                f"    if ~isstruct({arg}) || ~isscalar({arg}) ...\n"
                f"            || ~all(isfield({arg}, {{'x0', 'x1', 'y0', 'y1'}}))\n"
                "        error('ricemath:viewfactor:invalid_input', ...\n"
                f"              '{arg}: expected a scalar rectangle struct with x0, x1, y0, y1');\n"
                "    end\n"
            )
    body = f"ricemath_viewfactor_call('{name}', " + ", ".join(inputs)
    help_text = "\n".join(help_lines)
    return (
        f"function varargout = {name}({usage})\n{help_text}\n"
        f"{COPYRIGHT}{checks}    [varargout{{1:nargout}}] = {body});\nend\n"
    )


def vector_binding(name: str, signature: str) -> tuple[str, str, str]:
    """Render vector adapters from pointer/count pairs in the C declaration."""
    params = signature.split(", ")[:-1]
    args, calls, slot = [], [], 0
    for param in params:
        arg = param.split()[-1].lstrip("*")
        if arg == "n":
            args.append(arg)
            calls.append("n")
        elif param.startswith("const double *"):
            args.append(arg)
            calls.append(f"(const {{ctype}} *)x[{slot}]")
            slot += 1
        elif arg.endswith("_len"):
            base = arg[:-4]
            length = "n * (n + 1)" if base == "work" else "n"
            calls.append(length if base in {"work", "q"} else f"lengths[{slot - 1}]")
        elif arg in {"out", "work", "q"}:
            calls.append("({ctype} *)" + ("work" if arg == "work" else "out"))
    variants = []
    for ctype, suffix in (("double", ""), ("float", "_f32")):
        call = ", ".join(c.format(ctype=ctype) for c in calls)
        variants.append(f"        return rm_viewfactor_{name}{suffix}({call}, detail);")
    unused = [
        v
        for v, used in (
            ("n", "n" in args),
            ("lengths", "size_t" in signature),
            ("work", "double *work" in signature),
        )
        if not used
    ]
    adapter = (
        f"static int32_t vector_{name}(size_t n, const void *const *x,\n"
        "    const size_t *lengths, void *work, void *out,\n"
        "    rm_viewfactor_error_detail *detail, int single) {\n"
        + "".join(f"    (void){v};\n" for v in unused)
        + f"    if (single) {{\n{variants[1]}\n    }}\n{variants[0]}\n}}\n"
    )
    count = len(args)
    kind = 2 if "n" in args else 3 if "known" not in args else 1
    entry = f'    {{"{name}", NULL, vector_{name}, {count}, {kind}, NULL, ""}},'
    usage = ", ".join(args)
    doc = "% Inputs: real dense vectors; single if any vector input is single.\n"
    if kind == 2:
        doc += (
            "% n: positive integer surface count; f: n*n row-major view factors.\n"
            "% area, emissivity, eb: n entries each; output: n-by-1 heat flows.\n"
            "% Work storage n*(n+1) is allocated internally.\n"
        )
    elif kind == 3:
        doc += "% p0, p1, p2: three coordinates each; output: scalar view factor.\n"
    else:
        doc += (
            "% known: row or column vector, possibly empty; output: scalar remainder.\n"
        )
    wrapper_text = (
        f"function varargout = {name}({usage})\n% {name.upper()} C library vector binding.\n"
        f"% Usage: [out, err] = {name}({usage})\n{doc}"
        "% Errors: ricemath:viewfactor:<C kind name>, with C detail text.\n"
        f"{COPYRIGHT}    [varargout{{1:nargout}}] = "
        f"ricemath_viewfactor_call('{name}', {usage});\nend\n"
    )
    return adapter, entry, wrapper_text


def scalar_params(signature: str, params: list[str]) -> bool:
    """Identify the elementwise scalar/rectangle declarations."""
    scalar_output = signature.endswith("double *out, rm_viewfactor_error_detail *detail")
    return scalar_output and all(
        re.fullmatch(r"(?:double |uint32_t |const rm_viewfactor_rect \*)\w+", p)
        for p in params
    )


def scalar_binding(name: str, params: list[str]) -> tuple[str, str, str]:
    """Render both precisions of an elementwise scalar adapter."""
    args = [param.split()[-1].lstrip("*") for param in params]
    inputs, variants = [], []
    for ctype, suffix in (("double", ""), ("float", "_f32")):
        setup, call_args, index = [], [], 0
        for param in params:
            arg = param.split()[-1].lstrip("*")
            if "rect *" in param:
                fields = ["x0", "x1", "y0", "y1"]
                values = ", ".join(f"({ctype})x[{index + j}]" for j in range(4))
                setup.append(
                    f"        const rm_viewfactor_rect{suffix} {arg} = {{{values}}};"
                )
                call_args.append(f"&{arg}")
                index += 4
                if not suffix:
                    inputs.extend(f"{arg}.{field}" for field in fields)
            else:
                cast = "uint32_t" if param.startswith("uint32_t") else ctype
                if cast == "uint32_t":
                    setup.append(f"        check_count(x[{index}]);")
                call_args.append(f"({cast})x[{index}]")
                index += 1
                if not suffix:
                    inputs.append(arg)
        call_args += [f"({ctype} *)out", "detail"]
        call = (
            f"        return rm_viewfactor_{name}{suffix}({', '.join(call_args)});"
        )
        variants.append("\n".join([*setup, call]))
    adapter = (
        f"static int32_t call_{name}(const double *x, void *out,\n"
        "    rm_viewfactor_error_detail *detail, int single) {\n"
        f"    if (single) {{\n{variants[1]}\n    }}\n{variants[0]}\n}}\n"
    )
    prop_adapter, prop_name = propagate_adapter(name, params)
    entry = (
        f'    {{"{name}", call_{name}, NULL, {index}, 0, {prop_name}, '
        f'"{",".join(inputs)}"}},'
    )
    return prop_adapter + adapter, entry, wrapper(name, args, inputs)


def propagate_adapter(name: str, params: list[str]) -> tuple[str, str]:
    """Render the double adapter of the _propagate export, or NULL when the export is absent."""
    header = (ROOT / "capi/include/ricemath_viewfactor_propagate.h").read_text()
    if f"int32_t rm_viewfactor_{name}_propagate(" not in header:
        return "", "NULL"
    shield = ""
    index = 0
    for param in params:
        width = 4 if "rect *" in param else 1
        if param.startswith("uint32_t"):
            shield = f"        const uint32_t shields = (uint32_t)x[{index}];\n"
            shield_at = index
        index += width
    if shield:
        compact = (
            "        double value[16] = {0};\n        double spread[16] = {0};\n"
            "        size_t n = 0;\n"
            f"        for (size_t i = 0; i < {index}; ++i) {{\n"
            f"            if (i != {shield_at}) {{ value[n] = x[i]; spread[n] = u[i]; ++n; }}\n"
            "        }\n"
        )
        args = "value, spread, NULL, shields"
    else:
        compact = ""
        args = "x, u, NULL"
    text = (
        f"static int32_t prop_{name}(const double *x, const double *u, double *out,\n"
        "    int32_t *note, double *grad, rm_viewfactor_error_detail *detail) {\n"
        f"{shield}{compact}"
        f"    return rm_viewfactor_{name}_propagate({args},\n"
        "        &out[0], &out[1], note, grad, detail);\n}\n"
    )
    return text, f"prop_{name}"


def polygon_binding() -> tuple[str, str]:
    """Render the polygon wrapper and its table entry; the MEX core evaluates it by name."""
    usage = "a, b, flat_tol, rel_tol, max_depth, max_leaves"
    text = (
        f"function varargout = polygon_view_factor({usage})\n"
        "% POLYGON_VIEW_FACTOR C library polygon binding.\n"
        f"% Usage: [out, err] = polygon_view_factor({usage})\n"
        "% Input a, b: real double 3-by-N point lists (x, y, z in one length unit).\n"
        "% Input flat_tol, rel_tol: double scalars; max_depth, max_leaves: uint32 scalars.\n"
        "% Output: 5-by-1 double [f_ab; f_ba; area_a; area_b; error_estimate].\n"
        "% Errors: ricemath:viewfactor:<C kind name>, with C detail text.\n"
        f"{COPYRIGHT}    [varargout{{1:nargout}}] = "
        f"ricemath_viewfactor_call('polygon_view_factor', {usage});\nend\n"
    )
    entry = '    {"polygon_view_factor", NULL, NULL, 6, 0, NULL, ""},'
    return text, entry


def generate() -> tuple[dict[Path, str], list[str]]:
    """Parse declarations and emit typed adapters and wrappers, without upstream code."""
    header = (ROOT / "capi/include/ricemath_viewfactor.h").read_text()
    declarations = re.findall(r"int32_t rm_viewfactor_(\w+)\(([^;]+)\);", header)
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    adapters, entries, skipped = [], [], []
    for name, signature in declarations:
        # The forms of this language come with its own task.
        if any(
            name.endswith(suffix)
            and any(base == name.removesuffix(suffix) for base, _ in declarations)
            for suffix in ("_ratio", "_i64")
        ):
            continue
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name == "polygon_view_factor":
            text, entry = polygon_binding()
            entries.append(entry)
            files[DEST / "+ricemath/+viewfactor" / f"{name}.m"] = text
            continue
        params = signature.split(", ")[:-2]
        if name in {
            "summation_remainder",
            "gray_enclosure_heat_flows",
            "sphere_to_triangle",
        }:
            adapter, entry, text = vector_binding(name, signature)
            adapters.append(adapter)
            entries.append(entry)
            files[DEST / "+ricemath/+viewfactor" / f"{name}.m"] = text
            continue
        if not scalar_params(signature, params):
            skipped.append(name)
            continue
        adapter, entry, text = scalar_binding(name, params)
        adapters.append(adapter)
        entries.append(entry)
        files[DEST / "+ricemath/+viewfactor" / f"{name}.m"] = text
    files[DEST / "+ricemath/+viewfactor/version.m"] = (
        "function out = version()\n% VERSION Return the C library version string.\n"
        f"% Usage: out = ricemath.viewfactor.version()\n{COPYRIGHT}"
        "    out = ricemath_viewfactor_mex('version');\nend\n"
    )
    files[DEST / "ricemath_viewfactor_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "\n".join(
            [*adapters, "static const Binding bindings[] = {", *entries, "};\n"]
        )
    )
    return files, skipped


def main() -> int:
    """Write generated files, or compare every generated file in memory."""
    parser = argparse.ArgumentParser(description=__doc__)
    options = parser.add_mutually_exclusive_group()
    for option in ("--check", "--list", "--list-skipped"):
        options.add_argument(option, action="store_true")
    args = parser.parse_args()
    files, skipped = generate()
    if args.list or args.list_skipped:
        names = sorted(
            p.stem for p in files if p.suffix == ".m" and p.stem != "version"
        )
        output = skipped if args.list_skipped else names
        if output:
            print("\n".join(output))
        return 0
    stale = {p for p in DEST.rglob("*") if p.is_file()} - files.keys()
    different = False
    for path in sorted(files.keys() | stale):
        expected = files.get(path, "")
        actual = path.read_text() if path.exists() else ""
        if args.check:
            if actual != expected or path in stale or not path.exists():
                different = True
                diff = difflib.unified_diff(
                    actual.splitlines(keepends=True),
                    expected.splitlines(keepends=True),
                    fromfile=str(path),
                    tofile=f"{path} (generated)",
                )
                print("".join(diff), end="")
                print(f"Generated file mismatch: {path.relative_to(ROOT)}")
        elif path in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(different)


if __name__ == "__main__":
    raise SystemExit(main())
