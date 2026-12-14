"""One-off generator for go/README.md and docs/perl.md (reads functions.md and the sources)."""
import os, re, subprocess, sys, tempfile
from pathlib import Path
sys.path.insert(0, "tools")
import check_pages as cp

ROOT = Path.cwd()
B = cp.B
FT = (ROOT / cp.FUNCS).read_text(encoding="utf-8")
PLAIN_LIB = re.search(r"^## In plain words\n\n(.*?)\n\n", FT, re.M | re.S).group(1)


def sections(text):
    out = {}
    for m in re.finditer(r"^### (\w+)\n(.*?)(?=^#{1,3} |^---\n|\Z)", text, re.M | re.S):
        d = {}
        for lab in ("In plain words", "Inputs", "Result", "It fails when", "Method"):
            mm = re.search(r"\*\*" + lab + r":\*\* (.*?)(?:  \n|\n\n|\Z)", m.group(2), re.S)
            d[lab] = " ".join(mm.group(1).split()) if mm else ""
        out[m.group(1)] = d
    return out


CORE = sections(FT)


def parse_inputs(s):
    """Return list of (name, unit, meaning, limits)."""
    marks = [m for m in re.finditer(r"(?:^|(?<=\. ))`(\w+)` \(", s)]
    rows = []
    for i, m in enumerate(marks):
        end = marks[i + 1].start() if i + 1 < len(marks) else len(s)
        depth, j = 1, m.end()
        while depth:
            depth += {"(": 1, ")": -1}.get(s[j], 0)
            j += 1
        unit = s[m.end(): j - 1]
        rest = s[j:end].lstrip(": ").strip()
        parts = re.split(r"(?<=\.) ", rest, maxsplit=1)
        rows.append((m.group(1), unit, parts[0], parts[1] if len(parts) > 1 else "See the meaning."))
    return rows


LEN = "length"


def P(unit, meaning, limits):
    return (unit, meaning, limits)


def RAD(what, lim="Finite and greater than 0."):
    return P(LEN, f"Radius of {what}.", lim)


VF = "The view factor: a number from 0 to 1 with no unit."
GEN_ERR = ("`Error::InvalidInput` when an input is not a finite number or is outside its range. "
           "`Error::NoValue` when the numbers are valid but the result is not a finite number.")
TUBES = [P(LEN, "Radius of the inner tube.", "Finite, greater than 0, and less than `r_outer`."),
         P(LEN, "Radius of the outer tube.", "Finite and greater than `r_inner`."),
         P(LEN, "Length of both tubes.", "Finite and greater than 0.")]
TUBEW = "Two round tubes of the same length share one centre line, one inside the other. "
G0 = "Finite, greater than 0 and at most 1."
A1 = P("area", "Area of surface 1.", "Finite and greater than 0.")
A2 = P("area, same unit as `a1`", "Area of surface 2.", "Finite and greater than 0.")
EX = {
    "coaxial_cylinders_outer_to_inner": (TUBEW + "How much of the radiation that leaves the inner face of the outer tube lands on the outer face of the inner tube?", TUBES, VF, "It uses a closed form with arctangent terms for coaxial cylinders of equal length."),
    "coaxial_cylinders_inner_to_outer": (TUBEW + "How much of the radiation that leaves the outer face of the inner tube lands on the inner face of the outer tube?", TUBES, VF, "It multiplies the outer-to-inner value by the ratio of the radii (reciprocity)."),
    "coaxial_cylinders_outer_to_self": (TUBEW + "How much of the radiation that leaves the inner face of the outer tube lands on another part of the same face?", TUBES, VF, "It uses a closed form with arctangent terms for a tube face that sees itself."),
    "coaxial_cylinders_outer_to_end": (TUBEW + "How much of the radiation that leaves the inner face of the outer tube lands on one ring-shaped end between the tubes?", TUBES, VF, "It uses the summation rule: what does not reach the inner tube or the same face is shared by the two ends."),
    "annulus_to_coaxial_disk": ("How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line?", [RAD("the hole of the ring", "Finite, 0 or more, and less than `r_outer`."), RAD("the outside of the ring", "Finite and greater than `r_inner`."), RAD("the round plate"), P(LEN, "Distance between the two planes.", "Finite and greater than 0.")], VF, "It combines the closed forms for coaxial disks, weighted by area."),
    "annulus_to_coaxial_annulus": ("How much of the radiation that leaves one flat ring lands on a second flat ring that faces it on the same centre line?", [RAD("the hole of the first ring", "Finite, 0 or more, and less than `r1_outer`."), RAD("the outside of the first ring", "Finite and greater than `r1_inner`."), RAD("the hole of the second ring", "Finite, 0 or more, and less than `r2_outer`."), RAD("the outside of the second ring", "Finite and greater than `r2_inner`."), P(LEN, "Distance between the two planes.", "Finite and greater than 0.")], VF, "It combines the closed forms for a disk and a coaxial ring, weighted by area."),
    "element_to_parallel_rectangle_offset": ("A very small patch faces a rectangle on a parallel plane, and the rectangle is not straight above the patch. How much of the radiation that leaves the patch lands on the rectangle?", [P(LEN, "Left edge of the rectangle, measured from the point above the patch.", "Finite; signed."), P(LEN, "Right edge of the rectangle.", "Finite and greater than `x0`."), P(LEN, "Near edge of the rectangle.", "Finite; signed."), P(LEN, "Far edge of the rectangle.", "Finite and greater than `y0`."), P(LEN, "Distance between the patch and the plane of the rectangle.", "Finite and greater than 0.")], VF, "It adds and subtracts four signed corner terms of the closed form."),
    "element_to_perpendicular_rectangle_offset": ("A very small patch faces a rectangle on a plane at a right angle to the patch, and the rectangle can be shifted. How much of the radiation that leaves the patch lands on the rectangle?", [P(LEN, "Distance from the patch to the plane of the rectangle.", "Finite and greater than 0."), P(LEN, "Near edge of the rectangle along the first direction.", "Finite; signed."), P(LEN, "Far edge of the rectangle along the first direction.", "Finite and greater than `y0`."), P(LEN, "Near edge of the rectangle along the second direction.", "Finite and 0 or more."), P(LEN, "Far edge of the rectangle along the second direction.", "Finite and greater than `z0`.")], VF, "It adds and subtracts four signed corner terms of the closed form."),
    "element_to_parallel_disk_offset": ("A very small patch faces a round plate on a parallel plane, and the centre of the plate is not straight above the patch. How much of the radiation that leaves the patch lands on the plate?", [RAD("the plate"), P(LEN, "Distance between the patch and the plane of the plate.", "Finite and greater than 0."), P(LEN, "Sideways distance from the point above the patch to the centre of the plate.", "Finite and 0 or more.")], VF, "It uses the closed form for a small element and an offset disk."),
    "element_to_parallel_annulus_offset": ("A very small patch faces a flat ring on a parallel plane, and the centre of the ring is not straight above the patch. How much of the radiation that leaves the patch lands on the ring?", [RAD("the hole of the ring", "Finite, greater than 0, and less than `r_outer`."), RAD("the outside of the ring", "Finite and greater than `r_inner`."), P(LEN, "Distance between the patch and the plane of the ring.", "Finite and greater than 0."), P(LEN, "Sideways distance from the point above the patch to the centre of the ring.", "Finite and 0 or more.")], VF, "It takes the offset-disk closed form for the outer edge and subtracts the one for the hole."),
    "perpendicular_rectangles_offset": ("How much of the radiation that leaves one rectangle lands on a second rectangle that is at a right angle to it and can be shifted or have another size?", [P("`Rect`, lengths in one unit", "First rectangle, in the plane z = 0, given by the corners `x0`, `x1`, `y0`, `y1`.", "All four finite, with `x0 < x1` and `y0 < y1`."), P("`Rect`", "Second rectangle, in the plane x = 0. Its `x0` and `x1` are positions along z.", "Same rules as `r1`.")], VF, "It adds and subtracts the closed form for corner pieces of the two rectangles."),
    "two_surface_exchange": ("Two grey surfaces exchange heat by radiation and see only each other. This function gives one number that links their temperatures to the heat flow, with the emissivity of both surfaces taken into account.", [P("no unit", "Emissivity of surface 1.", G0), P("no unit", "Emissivity of surface 2.", G0), A1, A2, P("no unit", "View factor from surface 1 to surface 2.", G0)], "The exchange factor: a number with no unit. Heat flow is sigma times `a1` times this factor times (T1 to the power 4 minus T2 to the power 4).", "It uses the grey-surface resistance formula: 1 over the sum of the surface resistances and the space resistance."),
    "reradiating_exchange": ("Two grey surfaces exchange heat by radiation, and a third surface in the same space gives back all it receives (it neither gains nor loses heat). This function gives the exchange factor of the pair.", [P("no unit", "Emissivity of surface 1.", G0), P("no unit", "Emissivity of surface 2.", G0), A1, A2, P("no unit", "View factor from surface 1 to surface 2.", G0)], "The exchange factor: a number with no unit.", "It adds the path through the re-radiating surface to the direct path, then uses the grey-surface resistance formula."),
    "shielded_plates_exchange": ("Two very large parallel grey plates exchange heat, and thin shields stand between them. This function gives the exchange factor with the shields.", [P("no unit", "Emissivity of plate 1.", G0), P("no unit", "Emissivity of plate 2.", G0), P("no unit", "Emissivity of each shield (the same for all).", G0), P("count", "Number of shields.", "Whole number from 0 to 4,294,967,295.")], "The exchange factor: a number with no unit.", "It adds one resistance for each plate and each shield surface."),
    "gray_enclosure_heat_flows": ("A closed space has n grey walls. You know the view factors, areas, emissivities and the emissive power of each wall. This function gives the heat flow that leaves each wall.", [P("count", "Number of walls.", "Whole number greater than 0."), P("no unit", "View factors, row by row: `n` times `n` numbers.", "Each row sums to 1 within 2^-10. You must give values that obey reciprocity."), P("area", "Area of each wall: `n` numbers.", "Finite and greater than 0."), P("no unit", "Emissivity of each wall: `n` numbers.", G0), P("power per area", "Emissive power (blackbody) of each wall: `n` numbers.", "Finite and 0 or more."), P("scratch space", "Work area. The function writes it.", "At least `n*(n+1)` numbers. It must not overlap another argument."), P("power", "Output: the heat flow that leaves each wall. The function writes it.", "Exactly `n` numbers.")], "Nothing. The heat flows are written into `q`.", "It solves the radiosity equations of a grey enclosure by Gauss elimination."),
    "sphere_to_parallel_rectangle_offset": ("How much of the radiation that leaves a small ball lands on a rectangle in a plane at some distance from the ball, where the rectangle can be shifted sideways?", [P(LEN, "Left edge of the rectangle, measured from the point nearest to the ball centre.", "Finite; signed."), P(LEN, "Right edge of the rectangle.", "Finite and greater than `x0`."), P(LEN, "Near edge of the rectangle.", "Finite; signed."), P(LEN, "Far edge of the rectangle.", "Finite and greater than `y0`."), P(LEN, "Distance from the ball centre to the plane of the rectangle.", "Finite and greater than 0.")], VF, "It adds and subtracts four signed corner terms of the closed form."),
    "sphere_to_coaxial_annulus": ("How much of the radiation that leaves a ball lands on a flat ring whose centre line goes through the centre of the ball?", [RAD("the hole of the ring", "Finite, 0 or more, and less than `r_outer`."), RAD("the outside of the ring", "Finite and greater than `r_inner`."), P(LEN, "Distance from the ball centre to the plane of the ring.", "Finite and greater than 0.")], VF, "It uses the closed form for the difference of two coaxial disks."),
    "sphere_to_triangle": ("How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle, measured from the centre of the ball.", [P("array of 3 lengths", "First corner of the triangle (x, y, z).", "Finite numbers. The centre of the ball must not be in the plane of the triangle."), P("array of 3 lengths", "Second corner.", "Finite numbers."), P("array of 3 lengths", "Third corner.", "Finite numbers.")], VF, "It uses the closed form for a spherical triangle, from the triple product and the dot products of the corner vectors."),
    "parallel_cylinders_unequal": ("Two long parallel round rods have different radii. How much of the radiation that leaves the first rod lands on the second rod?", [RAD("rod 1"), RAD("rod 2"), P(LEN, "Distance between the two centre lines.", "Finite, greater than 0 and at least `r1 + r2`. The rods may touch.")], VF, "It uses a closed form for two cylinders of different radius."),
}


def go_names():
    out = {}
    for f in sorted(ROOT.glob("go/*.go")):
        if f.name.endswith("_test.go"):
            continue
        for m in re.finditer(r"^func ([A-Z]\w*)\[T Float\]\((.*?)\) (\(T, error\)|error)", f.read_text(), re.M):
            out[m.group(1)] = (m.group(2), m.group(3))
    return out


GOF = go_names()
snake2go = {re.sub(r"(?<!^)(?=[A-Z])", "_", g).lower(): g for g in GOF}

perl_old = subprocess.run(["git", "show", "HEAD:docs/perl.md"], capture_output=True, text=True).stdout
go_old = (ROOT / "docs/go.md").read_text()
rows = re.findall(r"^\| `(\w+)` / `\w+_f32` \| `([^`]*)` \|", perl_old, re.M)
PERLARGS = {n: [a.strip() for a in a.split(",")] for n, a in rows}
ORDER = [n for n, _ in rows]
assert len(ORDER) == 45 and set(ORDER) == set(snake2go), set(ORDER) ^ set(snake2go)


def go_params(name):
    sig = GOF[snake2go[name]][0]
    return [t.strip().split()[0] for t in sig.split(",")]


def rect(T, a, b):
    return f"viewfactor.Rect[{T}]{{X0: {a}, X1: {b}, Y0: 0, Y1: 1}}"


SC = {
    "cylinder_end_to_end": "1 2", "cylinder_end_to_side": "1 2", "cylinder_side_to_end": "1 2", "cylinder_side_to_self": "1 2",
    "coaxial_cylinders_outer_to_inner": "1 2 3", "coaxial_cylinders_inner_to_outer": "1 2 3", "coaxial_cylinders_outer_to_self": "1 2 3", "coaxial_cylinders_outer_to_end": "1 2 3",
    "coaxial_disks": "1 1 1", "disk_to_coaxial_annulus": "1 0.5 1 2", "annulus_to_coaxial_disk": "0.5 1 1 2", "annulus_to_coaxial_annulus": "0.5 1 0.5 1 2",
    "element_to_parallel_rectangle": "1 1 1", "element_to_perpendicular_rectangle": "1 1 1", "element_to_coaxial_disk": "1 1", "element_to_sphere": "1 2",
    "element_to_parallel_rectangle_offset": "0 1 0 1 1", "element_to_perpendicular_rectangle_offset": "1 0 1 0.5 1.5", "element_to_parallel_disk_offset": "1 1 0.5", "element_to_parallel_annulus_offset": "0.5 1 1 0.5",
    "parallel_rectangles": "1 1 1", "perpendicular_rectangles": "1 1 1", "reciprocity": "0.2 1 2",
    "two_surface_exchange": "0.8 0.5 1 1 0.2", "reradiating_exchange": "0.8 0.5 1 1 0.2", "shielded_plates_exchange": "0.8 0.5 0.1 2",
    "sphere_to_coaxial_disk": "1 2", "sphere_to_rectangle_corner": "1 1 1", "concentric_spheres": "1 2", "sphere_to_parallel_rectangle_offset": "0 1 0 1 1", "sphere_to_coaxial_annulus": "0.5 1 2",
    "crossed_strings": "2.8284 2 1", "parallel_strips": "1 1", "strips_common_edge": "1 1 1.5708", "parallel_strips_offset": "1 1 0.5 1",
    "parallel_cylinders": "1 3", "concentric_cylinders": "1 2", "plane_to_tube_row": "1 2", "strip_to_cylinder": "1 0 1 2", "parallel_cylinders_unequal": "1 2 4",
}


def go_args(name, T):
    if name == "summation_remainder":
        return f"[]{T}{{0.2, 0.3}}"
    if name == "parallel_rectangles_offset":
        return f"{rect(T, 0, 1)}, {rect(T, 1, 2)}, 1"
    if name == "perpendicular_rectangles_offset":
        return f"{rect(T, 0, 1)}, {rect(T, 0, 1)}"
    if name == "sphere_to_triangle":
        return f"[3]{T}{{0, 0, 1}}, [3]{T}{{1, 0, 1}}, [3]{T}{{0, 1, 1}}"
    return ", ".join(v if "." in v else v + ".0" for v in SC[name].split())


def perl_args(name):
    if name == "summation_remainder":
        return "[ 0.2, 0.3 ]"
    r1 = "{ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }"
    r2 = "{ x0 => 1, x1 => 2, y0 => 0, y1 => 1 }"
    if name == "parallel_rectangles_offset":
        return f"{r1}, {r2}, 1"
    if name == "perpendicular_rectangles_offset":
        return f"{r1}, {r1}"
    if name == "sphere_to_triangle":
        return "[ 0, 0, 1 ], [ 1, 0, 1 ], [ 0, 1, 1 ]"
    return ", ".join(SC[name].split())


def example(name, lang):
    if name == "gray_enclosure_heat_flows":
        if lang == "go":
            return ("f := []float64{0, 1, 1, 0}\narea := []float64{1, 1}\nemissivity := []float64{0.8, 0.8}\neb := []float64{100, 50}\n"
                    "work := make([]float64, 6)\nq := make([]float64, 2)\n"
                    "if err := viewfactor.GrayEnclosureHeatFlows(2, f, area, emissivity, eb, work, q); err != nil {\n\tpanic(err)\n}\n"
                    "fmt.Printf(\"%.4f %.4f\\n\", q[0], q[1])")
        return ("use Math::RiceMath::Viewfactor qw(gray_enclosure_heat_flows);\n\nmy @f    = ( 0, 1, 1, 0 );\nmy @work = (0) x 6;\nmy @q    = ( 0, 0 );\n"
                "gray_enclosure_heat_flows( 2, \\@f, [ 1, 1 ], [ 0.8, 0.8 ], [ 100, 50 ], \\@work, \\@q );\nprintf \"%.4f %.4f\\n\", @q;")
    if lang == "go":
        g = snake2go[name]
        return (f"f, err := viewfactor.{g}({go_args(name, 'float64')})\nif err != nil {{\n\tpanic(err)\n}}\n"
                f"g, err := viewfactor.{g}[float32]({go_args(name, 'float32')})\nif err != nil {{\n\tpanic(err)\n}}\n"
                'fmt.Printf("float64: %.6f\\n", f)\nfmt.Printf("float32: %.6f\\n", g)')
    a = perl_args(name)
    return (f"use Math::RiceMath::Viewfactor qw({name} {name}_f32);\n\n"
            f"printf \"f64: %.6f\\n\", {name}({a});\nprintf \"f32: %.4f\\n\", {name}_f32({a});")


def run_go(blocks):
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)
        (d / "go.mod").write_text("module docrun\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-viewfactor-rust/go v0.0.0\n\n"
                                  f"replace github.com/ricemath/ricemath-viewfactor-rust/go => {ROOT / 'go'}\n")
        src = 'package main\n\nimport (\n\t"errors"\n\t"fmt"\n\n\tviewfactor "github.com/ricemath/ricemath-viewfactor-rust/go"\n)\n\nvar _ = errors.New\n\n'
        for i, b in enumerate(blocks):
            src += f"func ex{i}() {{\n" + "".join(("\t" + l if l else "") + "\n" for l in b.split("\n")) + "}\n\n"
        src += "func main() {\n" + "".join(f'\tfmt.Println("=== {i}")\n\tex{i}()\n' for i in range(len(blocks))) + "}\n"
        (d / "main.go").write_text(src)
        env = dict(os.environ, GOFLAGS="-mod=mod", GOPROXY="off", GOWORK="off", GOTOOLCHAIN="local")
        r = subprocess.run(["go", "run", "."], cwd=d, env=env, capture_output=True, text=True)
        assert r.returncode == 0, r.stderr
        return [x.strip("\n") for x in re.split(r"^=== \d+\n", r.stdout, flags=re.M)[1:]]


def run_perl(code):
    r = subprocess.run(["perl", "-Iperl/lib", "-e", code], capture_output=True, text=True, cwd=ROOT)
    assert r.returncode == 0, (code, r.stderr)
    return r.stdout.strip("\n")


def lang_err(s, lang):
    iv = "*InvalidInputError" if lang == "go" else "Math::RiceMath::Viewfactor::Error::InvalidInput"
    nv = "*NoValueError" if lang == "go" else "Math::RiceMath::Viewfactor::Error::NoValue"
    s = s.replace("`Error::InvalidInput`", "`" + iv + "`").replace("`Error::NoValue`", "`" + nv + "`")
    return s.replace("(with the name of the first bad input)",
                     "(its `Name` field gives the first bad input)" if lang == "go" else "(its `field` gives the first bad input)")


def info(name):
    if name in CORE:
        c = CORE[name]
        return dict(plain=c["In plain words"], rows=parse_inputs(c["Inputs"]), result=c["Result"], fails=c["It fails when"], method=c["Method"])
    plain, ps, res, meth = EX[name]
    rows_ = [(a, *p) for a, p in zip(PERLARGS[name], ps)]
    fails = GEN_ERR
    if name in ("two_surface_exchange", "reradiating_exchange"):
        fails += " `Error::NoValue` also when the reverse view factor would be greater than 1."
    if name == "gray_enclosure_heat_flows":
        fails = ("`Error::InvalidInput` when a count, an array length or a value is outside its range (the first bad argument in the order of the call is named). "
                 "`Error::NoValue` when a pivot is zero or a result is not a finite number. The function may have changed `work` and `q` before it failed.")
    return dict(plain=plain, rows=rows_, result=res, fails=fails, method=meth)


def gotype(pn, name):
    if pn == "known":
        return "[]float64"
    if pn in ("r1", "r2") and "rectangles" in name:
        return "Rect[float64]"
    if pn in ("p0", "p1", "p2"):
        return "[3]float64"
    if pn == "n":
        return "int"
    if pn == "shields":
        return "uint32"
    if pn in ("f", "area", "emissivity", "eb", "work", "q"):
        return "[]float64"
    return "float64"


def perltype(pn, name):
    if pn == "known":
        return "array ref of numbers"
    if pn in ("r1", "r2") and "rectangles" in name:
        return "hash ref (x0, x1, y0, y1)"
    if pn in ("p0", "p1", "p2"):
        return "array ref of 3 numbers"
    if pn in ("n", "shields"):
        return "integer"
    if pn in ("f", "area", "emissivity", "eb", "work", "q"):
        return "array ref of numbers"
    return "number"


def table(rows_, lang, names, fname):
    out = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    for (pn, unit, mean, lim), shown in zip(rows_, names):
        ty = f"`{gotype(pn, fname)}`" if lang == "go" else perltype(pn, fname)
        out.append(f"| `{shown}` | {ty} | {unit} | {mean} | {lim} |")
    return "\n".join(out)


def section(name, lang, outs):
    i = info(name)
    gname = snake2go[name]
    head = gname if lang == "go" else name
    L = [f"### `{head}`", "", f"- **In plain words:** {i['plain']}"]
    if lang == "go":
        sig, ret = GOF[gname]
        names = go_params(name)
        rt = "an `error`" if ret == "error" else "`(T, error)`"
        call = (f"`viewfactor.{gname}({', '.join(names)})` returns {rt}, with `T` set to `float64` or `float32`. "
                f"The declaration is `func {gname}[T Float]({sig}) {ret}`. For single precision, write `viewfactor.{gname}[float32](...)`.")
    else:
        names = PERLARGS[name]
        argl = ", ".join("$" + a for a in names)
        call = (f"`Math::RiceMath::Viewfactor::{name}({argl})`, or `{name}({argl})` after `use Math::RiceMath::Viewfactor qw({name});`. "
                f"For single precision, call `{name}_f32` with the same arguments.")
    L += [f"- **Call:** {call}", "- **Inputs:**", "", table(i["rows"], lang, names, name), ""]
    if lang == "go":
        extra = " The call returns the number and then the error." if name != "gray_enclosure_heat_flows" else " The call returns only an `error`."
    else:
        extra = " The call returns a plain Perl number." if name != "gray_enclosure_heat_flows" else " The call returns `undef`."
    if lang == "go":
        fix = "Test it with `errors.Is(err, viewfactor.ErrInvalidInput)` or `errors.Is(err, viewfactor.ErrNoValue)`. Correct the input that the error names."
    else:
        fix = "Catch it with `eval` and read `field` and `reason`. Correct the input that the error names."
    L += [f"- **Result:** {i['result']}{extra}", f"- **Errors:** {lang_err(i['fails'], lang)} {fix}", "- **Example:**", ""]
    L += ["```" + ("go" if lang == "go" else "perl"), example(name, lang), "```", "", "```text", outs[(lang, name)], "```", "",
          f"- **Method:** {i['method']}", ""]
    return "\n".join(L)


def index_table(lang):
    if lang == "go":
        L = ["| Function | Question that it answers |", "|---|---|"]
        for n in ORDER:
            g = snake2go[n]
            p = info(n)["plain"]
            q = p.split("? ")[0] + "?" if "? " in p else p
            L.append(f"| [`{g}`](#{g.lower()}) | {q} |")
    else:
        L = ["| Functions (f64 / f32) | Arguments in order | Result |", "|---|---|---|"]
        for n in ORDER:
            L.append(f"| [`{n}`](#{n}) / `{n}_f32` | `{', '.join(PERLARGS[n])}` | {re.split(r'(?<=[.:]) ', info(n)['result'])[0]} |")
    return "\n".join(L)


def demote(text, titles):
    out = []
    for t in titles:
        m = re.search(r"^## " + re.escape(t) + r"\n(.*?)(?=^## |\Z)", text, re.M | re.S)
        out.append(f"### {t}\n\n" + m.group(1).strip() + "\n")
    return "\n".join(out)


REL = "## Release notes\n\n{notes}\n\nThe full list is in [CHANGELOG.md](" + B + "CHANGELOG.md).\n"
ACC = ("## Accuracy\n\nThe [validation report](" + B + "docs/validation-report.json) covers 26 functions of the Rust core, not all functions. "
       "It compares each function with 1,063 reference rows for each precision: 765 values and 298 error cases. "
       "The reference values are closed forms that the Python library mpmath calculates with 70 digits. "
       "A result passes when `|y - o| <= 16 * eps * scale`, where `y` is the result, `o` is the reference value and `eps` is the size of one step of the number type. "
       "The `scale` term accounts for cancellation, so the bound is not a relative error for all inputs. "
       "{extra}\n")

GO_PAGE = open(ROOT / "docs/worker-notes/go_page.tmpl").read()
PERL_PAGE = open(ROOT / "docs/worker-notes/perl_page.tmpl").read()

QS_GO = ["f, err := viewfactor.ParallelRectangles(1.0, 1.0, 1.0)\nif err != nil {\n\tpanic(err)\n}\nfmt.Printf(\"parallel rectangles: %.6f\\n\", f)",
         "_, err := viewfactor.Reciprocity(0.1, 1.0, 1e-6)\nfmt.Printf(\"is no value: %t\\n\", errors.Is(err, viewfactor.ErrNoValue))\nvar detail *viewfactor.NoValueError\nif errors.As(err, &detail) {\n\tfmt.Printf(\"reason: %s\\n\", detail.Reason)\n}"]
QS_PERL = ("use strict;\nuse warnings;\nuse Math::RiceMath::Viewfactor qw(reciprocity);\n\nmy $ok = eval { reciprocity( 2, 1, 1 ); 1 };\n"
           "if ( !$ok ) {\n    my $error = $@;\n    printf \"kind: %s\\n\", $error->kind_name;\n    printf \"field: %s\\n\", $error->field;\n    printf \"reason: %s\\n\", $error->reason;\n}")


def build():
    outs = {}
    for n, o in zip(ORDER, run_go([example(n, "go") for n in ORDER])):
        outs[("go", n)] = o
    for n in ORDER:
        g = outs[("go", n)]
        if n == "gray_enclosure_heat_flows":
            outs[("perl", n)] = g
        else:
            a, b = g.split("\n")
            outs[("perl", n)] = "f64: " + a.split(": ")[1] + "\nf32: %.4f" % float(b.split(": ")[1])
    sec_go = "\n".join(section(n, "go", outs) for n in ORDER)
    sec_pl = "\n".join(section(n, "perl", outs) for n in ORDER)
    qs1 = run_go(QS_GO)
    chk = run_go(["_, err := viewfactor.Reciprocity(2.0, 1.0, 1.0)\nvar d *viewfactor.InvalidInputError\nif errors.As(err, &d) {\n\tfmt.Printf(\"%s: %s\\n\", d.Name, d.Reason)\n}",
                  "_, err := viewfactor.ElementToSphere(1.0, 1.0)\nvar d *viewfactor.InvalidInputError\nif errors.As(err, &d) {\n\tfmt.Printf(\"%s: %s\\n\", d.Name, d.Reason)\n}"])
    assert chk[1] == "d: must be greater than r", chk
    name_, reason_ = chk[0].split(": ", 1)
    qs2p = "kind: invalid_input\nfield: %s\nreason: %s" % (name_, reason_)
    notes_go = ("- Go is not released. `go get` does not work yet. Build from a copy of the repository.\n"
                "- The package gives all 45 functions for `float64` and `float32`. It uses only the Go standard library.\n"
                "- The Rust crate `ricemath-viewfactor` is on crates.io (0.1.0 and 0.1.1, both 2026-12-08). The Go package follows its functions.")
    notes_pl = ("- Perl is not released, and the module is not on CPAN. Build from a copy of the repository.\n"
                "- Version 0.1.1 of `Math::RiceMath::Viewfactor` gives all 45 functions for `f64` and `f32`. It calls the Rust core through the C library.\n"
                "- The Rust crate `ricemath-viewfactor` is on crates.io (0.1.0 and 0.1.1, both 2026-12-08). The Perl module follows its functions.")
    acc_go = "The Go package uses the same bound as the Rust core. Go calculates its own sine, cosine and similar steps, so its last bits can differ from the Rust result."
    acc_pl = "The Perl module adds no arithmetic: the results have the same bits as the C library and the Rust core."
    tech_go = demote(go_old, ["Status", "Results and bits", "Tests", "cgo package"])
    tech_pl = demote(perl_old, ["Status", "Why this route", "Lint and tests"])
    example_pl = (ROOT / "perl/examples/example.pl").read_text()
    exout = re.search(r"<!-- expected output of perl/examples/example.pl -->\n```text\n(.*?)```", perl_old, re.S).group(1)
    ex_block = "```perl\n" + example_pl + "```\n\n<!-- expected output of perl/examples/example.pl -->\n```text\n" + exout + "```"

    def fill(page, sec, notes, acc, tech):
        page = page.replace("@SECTIONS@", sec).replace("@ACC@", ACC.replace("{extra}", acc)).replace("@REL@", REL.replace("{notes}", notes))
        return page.replace("@TECH@", tech).replace("@LANGS@", cp.LANGUAGES).replace("@FOOTER@", cp.FOOTER).replace("@PLAINLIB@", PLAIN_LIB).replace("@B@", B)

    g = fill(GO_PAGE, sec_go, notes_go, acc_go, tech_go).replace("@INDEX@", index_table("go")).replace("@QS1@", qs1[0]).replace("@QS2@", qs1[1])
    p = fill(PERL_PAGE, sec_pl, notes_pl, acc_pl, tech_pl).replace("@INDEX@", index_table("perl")).replace("@QS2@", qs2p).replace("@EXAMPLE@", ex_block)
    (ROOT / "go/README.md").write_text(g)
    (ROOT / "docs/perl.md").write_text(p)


build()
