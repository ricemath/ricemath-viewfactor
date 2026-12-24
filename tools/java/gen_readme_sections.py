#!/usr/bin/env python3
"""Adds a README section for each Propagate method of ViewFactor.java that has none.
Run: python3 -I tools/java/gen_readme_sections.py"""
import re

SRC = "java/src/main/java/com/ricemath/viewfactor/ViewFactor.java"
src = open(SRC).read()
readme = open("java/README.md").read()
pattern = (r'public static MeasuredResult (\w+)Propagate\(double\[\] value, double\[\] stdDev, '
           r'double\[\] corr(, int shields)?\) \{\n\s*return Native.propagate\("[^"]+", new String\[\] \{([^}]*)\}')
add = []
for m in re.finditer(pattern, src):
    name = m.group(1)
    if f"### {name}Propagate" in readme:
        continue
    names = ", ".join("`" + x.strip('"') + "`" for x in m.group(3).split(", "))
    extra = " The count `shields` follows the matrix; it has no uncertainty." if m.group(2) else ""
    add.append(
        f"### {name}Propagate\n\n**In plain words:** The lower-level form of `{name}` with `Measured` "
        f"arguments. It takes the arrays `value` and `stdDev` (order {names}) and a row-major correlation "
        f"matrix, or `null` for the identity.{extra}\n"
    )
readme = readme.rstrip("\n") + "\n\n" + "\n".join(add)
readme = readme.replace(
    "This version covers `reciprocity`, `parallelRectangles` and `perpendicularRectangles`.",
    "This version covers every in-scope function of `docs/uncertainty-scope.md` that has a C `_propagate` "
    "export; `perpendicularRectanglesOffset` has no such export yet.",
)
open("java/README.md", "w").write(readme)
changelog = open("CHANGELOG.md").read()
changelog = changelog.replace(
    "for `reciprocity`, `parallelRectangles` and `perpendicularRectangles`. Plain calls",
    "for every in-scope function that has a C `_propagate` export (all but `perpendicularRectanglesOffset`). Plain calls",
)
open("CHANGELOG.md", "w").write(changelog)
print(len(add), "sections added")
