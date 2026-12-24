#!/usr/bin/env python3
"""Adds the Measured overloads and the Propagate methods for the C _propagate functions
that ViewFactor.java does not bind yet. Run: python3 -I tools/java/gen_uncertain.py --write
Reads capi/src/propagate.rs (input names) and the plain methods of ViewFactor.java (order, text)."""
import re
import sys

JAVA = "java/src/main/java/com/ricemath/viewfactor/ViewFactor.java"
RUST = "capi/src/propagate.rs"


def camel(snake):
    parts = snake.split("_")
    return parts[0] + "".join(p.capitalize() for p in parts[1:])


def c_inputs():
    """Map the C name (f64 form) to its input names."""
    text = open(RUST).read()
    out = {}
    for m in re.finditer(r'prop!\(@one (rm_viewfactor_\w+_propagate), f64, [\w:]+, \[([^\]]*)\]', text):
        out[m.group(1)] = re.findall(r'"(\w+)"', m.group(2))
    for m in re.finditer(r'^prop!\((rm_viewfactor_\w+_propagate), f64[^\n]*?\[([^\]]*)\]', text, re.M):
        out.setdefault(m.group(1), re.findall(r'"(\w+)"', m.group(2)))
    out["rm_viewfactor_shielded_plates_exchange_propagate"] = ["e1", "e2", "e_shield"]
    return out


def main():
    src = open(JAVA).read()
    inputs = c_inputs()
    header = open("capi/include/ricemath_viewfactor_propagate.h").read()
    names = re.findall(r"int32_t (rm_viewfactor_\w+_propagate)\(", header)
    blocks = []
    for cname in names:
        base = cname[len("rm_viewfactor_"):-len("_propagate")]
        jname = camel(base)
        if f"MeasuredResult {jname}Propagate(" in src:
            continue
        ins = inputs.get(cname)
        if not ins:
            sys.exit("no inputs for " + cname)
        m = re.search(r"/\*\*\n\s*\* ([^\n]*)\n(?:.|\n)*?\*/\n    public static double " + jname + r"\(([^)]*)\)", src)
        if not m:
            sys.exit("no plain method " + jname)
        first = m.group(1).strip()
        sentence = re.split(r"(?<=[.?!]) ", first)[0]
        what = "Takes measured inputs and gives the value, the standard deviation and the gradient."
        shields = "shields" in m.group(2)
        extra_decl = ", int shields" if shields else ""
        extra_doc = "     * @param shields the count of shields; it is fixed and has no uncertainty\n" if shields else ""
        params = "".join(f"     * @param {n} the measured {n}\n" for n in ins)
        sig = ", ".join(f"Measured {n}" for n in ins) + extra_decl
        vals = ", ".join(f"{n}.value()" for n in ins)
        sds = ", ".join(f"{n}.stdDev()" for n in ins)
        call_extra = ", shields" if shields else ""
        arg_extra = ", shields" if shields else ""
        quoted = ", ".join(f'"{n}"' for n in ins)
        throws = "     * @throws ViewFactorException when the library rejects the input or the output is unavailable\n"
        blocks.append(f"""
    /**
     * {sentence} {what}
     *
{params}{extra_doc}     * @return the result; its value has the same bits as the plain method
{throws}     */
    public static MeasuredResult {jname}({sig}) {{
        return {jname}Propagate(new double[] {{{vals}}}, new double[] {{{sds}}}, null{call_extra});
    }}

    /**
     * {sentence} Takes arrays of values and standard deviations and a correlation matrix.
     *
     * @param value the nominal inputs, in the order of the plain method
     * @param stdDev the standard deviations, in the same order
     * @param corr the row-major correlation matrix, or null for the identity
{extra_doc}     * @return the result; its value has the same bits as the plain method
{throws}     */
    public static MeasuredResult {jname}Propagate(double[] value, double[] stdDev, double[] corr{extra_decl}) {{
        return Native.propagate("{cname}", new String[] {{{quoted}}}, value, stdDev, corr{arg_extra});
    }}
""")
    if "--write" not in sys.argv:
        print(len(blocks), "functions to add")
        return
    idx = src.rstrip().rfind("}")
    open(JAVA, "w").write(src[:idx].rstrip("\n") + "\n" + "".join(blocks) + "}\n")
    print("added", len(blocks))


main()
