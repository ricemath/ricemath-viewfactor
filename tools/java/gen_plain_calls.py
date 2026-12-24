#!/usr/bin/env python3
"""Writes java/src/test/java/PlainCallsTest.java: one plain double call and one plain float call
for every method that has a Measured overload. The file compiles only if no call is ambiguous.
Run: python3 -I tools/java/gen_plain_calls.py --write"""
import re
import sys

JAVA = "java/src/main/java/com/ricemath/viewfactor/ViewFactor.java"
OUT = "java/src/test/java/PlainCallsTest.java"
src = open(JAVA).read()
measured = set(re.findall(r"public static MeasuredResult (\w+)\(Measured", src))
lines = []
for m in re.finditer(r"public static (double|float) (\w+)\(([^)]*)\) \{", src):
    kind, name, params = m.groups()
    if name not in measured:
        continue
    args = []
    for p in params.split(", "):
        t = p.split(" ")[0]
        if t == "Rect":
            args.append("new Rect(0.0, 1.0, 0.0, 1.0)")
        elif t == "RectF32":
            args.append("new RectF32(0.0f, 1.0f, 0.0f, 1.0f)")
        elif t == "int":
            args.append("1")
        elif t == "float":
            args.append("0.5f")
        else:
            args.append("0.5")
    tag = "d" if kind == "double" else "f"
    lines.append(f'        {kind} {tag}_{name} = attempt{"" if kind == "double" else "F"}(() -> ViewFactor.{name}({", ".join(args)}));')
    lines.append(f"        Check.ok({tag}_{name} == {tag}_{name} || {tag}_{name} != {tag}_{name}, \"{name} {kind}\");")
body = "\n".join(lines)
text = f'''import com.ricemath.viewfactor.Rect;
import com.ricemath.viewfactor.RectF32;
import com.ricemath.viewfactor.ViewFactor;
import com.ricemath.viewfactor.ViewFactorException;
import java.util.function.DoubleSupplier;

/** Plain calls with double and float arguments stay unambiguous: this file compiles without a cast. */
public final class PlainCallsTest {{
    private PlainCallsTest() {{
    }}

    private static double attempt(DoubleSupplier call) {{
        try {{
            return call.getAsDouble();
        }} catch (ViewFactorException e) {{
            return Double.NaN;
        }}
    }}

    private static float attemptF(DoubleSupplier call) {{
        return (float) attempt(call);
    }}

    public static void main(String[] args) {{
{body}
        Check.done("PlainCallsTest");
    }}
}}
'''
if "--write" in sys.argv:
    open(OUT, "w").write(text)
print(len(lines) // 2, "calls")
