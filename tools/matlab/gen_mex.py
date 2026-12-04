"""Generate the scalar/rectangle MEX bindings from the public C declarations."""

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
        f"% Usage: out = {name}({usage})",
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
    body = f"ricemath_viewfactor_call('{name}'"
    if inputs:
        body += ", " + ", ".join(inputs)
    return (
        f"function out = {name}({usage})\n"
        + "\n".join(help_lines)
        + "\n"
        + COPYRIGHT
        + checks
        + f"    out = {body});\nend\n"
    )


def supported(signature: str, params: list[str]) -> bool:
    """Accept scalar and rectangle inputs with one floating output."""
    return signature.endswith("double *out, rm_viewfactor_error_detail *detail") and all(
        re.fullmatch(r"(?:double |uint32_t |const rm_viewfactor_rect \*)\w+", p) for p in params
    )


def generate() -> tuple[dict[Path, str], list[str]]:
    """Parse declarations and emit typed adapters and wrappers, without upstream code."""
    header = (ROOT / "capi/include/ricemath_viewfactor.h").read_text()
    declarations = re.findall(r"int32_t rm_viewfactor_(\w+)\(([^;]+)\);", header)
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    adapters, entries, skipped = [], [], []
    for name, signature in declarations:
        if name.endswith("_f32") or name == "error_kind":
            continue
        params = signature.split(", ")[:-2]
        if not supported(signature, params):
            skipped.append(name)
            continue
        args = [param.split()[-1].lstrip("*") for param in params]
        inputs, variants = [], []
        for ctype, suffix in (("double", ""), ("float", "_f32")):
            setup, call_args, index = [], [], 0
            for param in params:
                arg = param.split()[-1].lstrip("*")
                if "rect *" in param:
                    fields = ["x0", "x1", "y0", "y1"]
                    values = ", ".join(f"({ctype})x[{index + j}]" for j in range(4))
                    setup.append(f"        const rm_viewfactor_rect{suffix} {arg} = {{{values}}};")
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
            variants.append(
                "\n".join(
                    [
                        *setup,
                        f"        return rm_viewfactor_{name}{suffix}({', '.join(call_args)});",
                    ]
                )
            )
        adapters.append(
            f"static int32_t call_{name}(const double *x, void *out,\n"
            "    rm_viewfactor_error_detail *detail, int single) {\n"
            f"    if (single) {{\n{variants[1]}\n    }}\n{variants[0]}\n}}\n"
        )
        entries.append(f'    {{"{name}", {index}, call_{name}}},')
        files[DEST / "+ricemath/+viewfactor" / f"{name}.m"] = wrapper(name, args, inputs)
    files[DEST / "+ricemath/+viewfactor/version.m"] = (
        "function out = version()\n% VERSION Return the C library version string.\n"
        "% Usage: out = ricemath.viewfactor.version()\n"
        + COPYRIGHT
        + "    out = ricemath_viewfactor_mex('version');\nend\n"
    )
    files[DEST / "ricemath_viewfactor_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n"
        + "\n".join(adapters)
        + "\nstatic const Binding bindings[] = {\n"
        + "\n".join(entries)
        + "\n};\n"
    )
    return files, skipped


def main() -> int:
    """Write generated files, or compare every generated file in memory."""
    parser = argparse.ArgumentParser(description=__doc__)
    options = parser.add_mutually_exclusive_group()
    options.add_argument("--check", action="store_true")
    options.add_argument("--list", action="store_true")
    options.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    files, skipped = generate()
    if args.list or args.list_skipped:
        names = (
            skipped
            if args.list_skipped
            else sorted(p.stem for p in files if p.suffix == ".m" and p.stem != "version")
        )
        print("\n".join(names))
        return 0
    stale = {p for p in DEST.rglob("*") if p.is_file()} - files.keys()
    different = False
    for path in sorted(files.keys() | stale):
        expected = files.get(path, "")
        actual = path.read_text() if path.exists() else ""
        if args.check:
            if actual != expected or path in stale or not path.exists():
                different = True
                print(
                    "".join(
                        difflib.unified_diff(
                            actual.splitlines(keepends=True),
                            expected.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile=f"{path} (generated)",
                        )
                    ),
                    end="",
                )
                print(f"Generated file mismatch: {path.relative_to(ROOT)}")
        elif path in stale:
            path.unlink()
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
    return int(different)


if __name__ == "__main__":
    raise SystemExit(main())
