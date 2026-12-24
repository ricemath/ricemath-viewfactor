"""Generate the uncertainty inventory and 50-digit seam probes from repository sources.

python3 -I tools/oracle/gen_uncertainty_scope.py --write
No external mathematical source or library implementation is read.
"""

from __future__ import annotations

import argparse
import re
from collections.abc import Callable, Iterator
from importlib import import_module
from pathlib import Path
from runpy import run_path

mp = import_module("mpmath")
Num = mp.mpf
Probe = tuple[str, str, Num, Callable[[Num], Num], Callable[[Num], Num]]
ROOT = Path(__file__).resolve().parents[2]
api = run_path(str(Path(__file__).with_name("gen_plain_api.py")))
coaxial_forms = run_path(str(Path(__file__).with_name("gen_coaxial_cylinders.py")))["forms"]

# Decisions are keyed by public function, not by a stored runtime configuration.
SEAMS = {
    "parallel_rectangles": "P1: a/c or b/c = 1/4; d_term z=0 is an asymptotic boundary",
    "perpendicular_rectangles": "P2: min(w/l,h/l)=1; P3: log argument=-1/2; P4: w=h ordering",
    "reciprocity": "R1: r=f12*a1/a2=1 clamp; R2: r=1+2*eps error boundary; f12=0 boundary",
    "reradiating_exchange": "R3: f12=1 or f12*a1/a2=1, missing indirect path (domain boundary)",
    "two_surface_exchange": "R2: f12*a1/a2=1 is an error boundary; no numeric branch inside",
    "shielded_plates_exchange": "R4: shields=0 versus positive count; discrete parameter",
    "disk_to_coaxial_annulus": "D1: r_inner=0 omitted disk, domain boundary",
    "annulus_to_coaxial_disk": "D2: r_inner=0 omitted source, domain boundary",
    "annulus_to_coaxial_annulus": "D1/D2: either inner radius=0, domain boundaries",
    "element_to_parallel_rectangle_offset": (
        "E1: each corner x=0 or y=0 uses zero; otherwise signed absolute coordinates"
    ),
    "element_to_perpendicular_rectangle_offset": "E2: y corner=0; z0=0 is a domain boundary",
    "element_to_parallel_disk_offset": ("E3: max(r,h,e) ties; E4: h=e; E5: h*h+e*e-r*r=0"),
    "element_to_parallel_annulus_offset": (
        "E3: max(r_outer,h,e) ties; E4: h=e; E6/E7: ai=0 or ao=0 selects straddling branch"
    ),
    "perpendicular_rectangles_offset": "O1: max ties; O2: corner r=0 or q=0",
    "sphere_to_coaxial_annulus": "S1: h=r_outer scale tie",
}


def dterm(x: Num, q: Num, *, series: bool = False) -> Num:
    """Evaluate either side of the rectangle series switch."""
    if series:
        return mp.fsum(
            (-1) ** (k + 1) * x ** (2 * k + 1) / (2 * k + 1) * (1 - (1 + q) ** (-k))
            for k in range(1, 25)
        )
    s = mp.sqrt(1 + q)
    return s * mp.atan(x / s) - mp.atan(x)


def parallel(x: Num, *, series: bool = False) -> Num:
    """Full rectangle value, y=c=1, with the x branch selected explicitly."""
    return (
        2
        / (mp.pi * x)
        * (mp.log1p(x * x / (2 + x * x)) / 2 + x * dterm(x, 1, series=series) + dterm(1, x * x))
    )


def perpendicular(x: Num, y: Num, *, small: bool = False, logarithm: bool | None = None) -> Num:
    """Full perpendicular value with independent evaluation orders at each seam."""
    r = mp.hypot(x, y)
    if small:
        big, little = max(x, y), min(x, y)
        dr = little * little / (big + r)
        j = (
            mp.pi * big * little / (big + little + r)
            - little * mp.atan(little)
            + dr * mp.atan(r)
            + big * mp.atan(dr / (1 + r * big))
        )
    else:
        j = x * mp.atan(1 / x) + y * mp.atan(1 / y) - r * mp.atan(1 / r)

    def logpart(u: Num, v: Num, *, forced: bool | None) -> Num:
        z = -v * v / ((1 + u * u) * r * r)
        if forced is True or (forced is None and z >= -mp.mpf(".5")):
            return mp.log1p(z)
        return 2 * mp.log(u / r) + mp.log1p(v * v / (1 + u * u))

    logs = (
        mp.log1p(x * x * y * y / (1 + x * x + y * y))
        + x * x * logpart(x, y, forced=logarithm)
        + y * y * logpart(y, x, forced=None)
    )
    return (j + logs / 4) / (mp.pi * x)


def disk(r: Num, h: Num, e: Num, *, rational: bool = False) -> Num:
    """Offset differential disk, both equivalent expressions at a=0."""
    a = h * h + e * e - r * r
    s = mp.hypot(h, r - e) * mp.hypot(h, r + e)
    return 2 * r * r * h * h / (s * (s + a)) if rational else (1 - a / s) / 2


def annulus(ri: Num, ro: Num, h: Num, e: Num, *, straddling: bool = False) -> Num:
    """Offset annulus, the two source branches in 50-digit arithmetic."""
    q = h * h + e * e
    ai, ao = q - ri * ri, q - ro * ro
    si = mp.hypot(h, ri - e) * mp.hypot(h, ri + e)
    so = mp.hypot(h, ro - e) * mp.hypot(h, ro + e)
    d = (ro - ri) * (ro + ri)
    if straddling:
        return (d / (si + so)) * (1 - ai / si * ao / so + 4 * h * h * (q / si) / so) / 2
    return 2 * h * h * (d / si) * ((ai * q + ri * ri * ao) / (ai * so + ao * si)) / so


def element_corner(x: Num, y: Num, *, perpendicular: bool = False) -> Num:
    """Signed element corner with its continuous extension at zero."""
    if not x or not y:
        return mp.mpf(0)
    if perpendicular:
        return (mp.atan(x) - mp.atan(x / mp.sqrt(1 + y * y)) / mp.sqrt(1 + y * y)) / (2 * mp.pi)
    return (
        x / mp.sqrt(1 + x * x) * mp.atan(y / mp.sqrt(1 + x * x))
        + y / mp.sqrt(1 + y * y) * mp.atan(x / mp.sqrt(1 + y * y))
    ) / (2 * mp.pi)


def coaxial(r1: Num, r2: Num, h: Num) -> Num:
    """Stable disk form extended to a zero source or target radius for seam limits."""
    root = mp.sqrt((h * h + (r1 - r2) ** 2) * (h * h + (r1 + r2) ** 2))
    return 2 * r2 * r2 / (h * h + r1 * r1 + r2 * r2 + root)


def probes() -> Iterator[Probe]:
    """Return seam, parameter point, left and right continuations, and their locator."""
    root2 = mp.sqrt(2)
    yield "P1", "a=1/4,b=c=1; vary a", mp.mpf(".25"), lambda t: parallel(t, series=True), parallel
    yield (
        "P2",
        "w=l=1,h=2; vary w",
        mp.mpf(1),
        lambda t: perpendicular(t, 2, small=True),
        lambda t: perpendicular(t, 2),
    )
    y = mp.sqrt(mp.mpf(5) / 12)
    yield (
        "P3",
        "w=1/2,h=sqrt(5/12),l=1; vary w",
        mp.mpf(".5"),
        lambda t: perpendicular(t, y, logarithm=False),
        lambda t: perpendicular(t, y, logarithm=True),
    )
    yield (
        "P4",
        "w=h=2,l=1; vary w",
        mp.mpf(2),
        lambda t: perpendicular(t, 2),
        lambda t: perpendicular(t, 2),
    )
    yield (
        "R1",
        "a1=2,a2=1; vary f12 through 1/2 (computed r=1)",
        mp.mpf(".5"),
        lambda t: 2 * t,
        lambda _t: mp.mpf(1),
    )
    for label, perp in (("E1", False), ("E2", True)):
        yield (
            label,
            "lower x/y corner=0, other endpoints=1; vary lower corner",
            mp.mpf(0),
            lambda t, p=perp: (
                element_corner(1, 1, perpendicular=p) - element_corner(t, 1, perpendicular=p)
            ),
            lambda t, p=perp: (
                element_corner(1, 1, perpendicular=p) - element_corner(t, 1, perpendicular=p)
            ),
        )
    yield (
        "E3",
        "r=h=1,e=1/2; vary r across max tie",
        mp.mpf(1),
        lambda t: disk(t, 1, mp.mpf(".5")),
        lambda t: disk(t, 1, mp.mpf(".5")),
    )
    for index, suffix in enumerate(
        ("outer_to_inner", "inner_to_outer", "outer_to_self", "outer_to_end")
    ):
        yield (
            "C1 " + suffix,
            "ri=1,ro=2,l=sqrt(3); vary l",
            mp.sqrt(3),
            lambda t, i=index: coaxial_forms(mp.mpf(2), t, mp)[i],
            lambda t, i=index: coaxial_forms(mp.mpf(2), t, mp)[i],
        )
    yield (
        "D1",
        "r1=h=1,ro=2,ri=0; radius continuation",
        mp.mpf(0),
        lambda t: coaxial(1, 2, 1) - coaxial(1, t, 1),
        lambda t: coaxial(1, 2, 1) - coaxial(1, t, 1),
    )
    yield (
        "D2",
        "ro=2,r2=h=1,ri=0; radius continuation",
        mp.mpf(0),
        lambda t: (4 * coaxial(2, 1, 1) - t * t * coaxial(t, 1, 1)) / (4 - t * t),
        lambda t: (4 * coaxial(2, 1, 1) - t * t * coaxial(t, 1, 1)) / (4 - t * t),
    )
    # h=e branch only changes how a is factored, not the represented expression.
    yield (
        "E4",
        "r=1/2,h=e=1; vary h",
        mp.mpf(1),
        lambda t: disk(mp.mpf(".5"), t, 1),
        lambda t: disk(mp.mpf(".5"), t, 1),
    )
    yield (
        "E5",
        "r=sqrt(2),h=e=1; vary r",
        root2,
        lambda t: disk(t, 1, 1, rational=True),
        lambda t: disk(t, 1, 1),
    )
    yield (
        "E6",
        "ri=sqrt(2),ro=2,h=e=1; vary ri",
        root2,
        lambda t: annulus(t, 2, 1, 1, straddling=True),
        lambda t: annulus(t, 2, 1, 1),
    )
    yield (
        "E7",
        "ri=1,ro=sqrt(2),h=e=1; vary ro",
        root2,
        lambda t: annulus(1, t, 1, 1),
        lambda t: annulus(1, t, 1, 1, straddling=True),
    )
    yield (
        "S1",
        "ri=1/2,ro=h=1; vary h",
        mp.mpf(1),
        lambda t: (t / mp.hypot(t, mp.mpf(".5")) - t / mp.hypot(t, 1)) / 2,
        lambda t: (t / mp.hypot(t, mp.mpf(".5")) - t / mp.hypot(t, 1)) / 2,
    )
    yield (
        "O2",
        "corner x=z=0; vary d through zero",
        mp.mpf(0),
        lambda t: t * t * mp.log(t * t) / 4 if t else mp.mpf(0),
        lambda t: t * t * mp.log(t * t) / 4 if t else mp.mpf(0),
    )


def decision(module: str, name: str, signature: str) -> tuple[str, str, str]:
    """Classify the public callable; mathematical closed forms are still in scope."""
    if module == "float":
        return "not in scope: primitive/conversion helper", "primitive Float domain", "helper"
    if module == "uncertain":
        return "not in scope: uncertainty type, not a view factor", "the type itself", "helper"
    if module == "batch":
        return (
            "not in scope: batch/SIMD helper"
            if not name.endswith("_batch")
            else "not in scope: batch arrays",
            "see batch input slices",
            "batch dispatch",
        )
    if "&" in signature or "[" in signature:
        return "not in scope: array or slice input", "see source contract", "array API"
    source = (ROOT / "src" / f"{module}.rs").read_text()
    before = source.split(f"pub fn {name}", 1)[0]
    domains = re.findall(r"/// Domain and units: (.*)", before)
    limits = domains[-1] if domains else "finite positive geometry; see source checks"
    if name.startswith("cone_lateral_"):
        limits = "half_angle finite in (0, pi/2), radians; dimensionless factor"
    elif name.startswith("frustum_"):
        limits = "all radii and h finite and > 0, in one length unit; dimensionless factor"
    if name in ("two_surface_exchange", "reradiating_exchange"):
        limits += " Requires f12*a1/a2 <= 1."
    seams = SEAMS.get(name, "none in the interior; domain/error boundaries below")
    if name.startswith("coaxial_cylinders_"):
        seams += "; f32/f64 type dispatch, fixed for a call; C1: atan2 b=0 is continuous"
    return "in scope", limits.replace("|", "/"), seams


@mp.workdps(50)
def generate() -> None:
    """Write a complete public function inventory and reproducible numerical evidence."""
    lines = [
        "# Uncertainty scope",
        "",
        "A caller who uses plain f32 or f64 keeps the existing signatures and result bits.",
        "This page inventories the functions that take uncertain numbers. The Rust, Go, Ada, Java,",
        "JavaScript, Perl, MATLAB, Python and R functions that have a `_propagate` C form",
        "accept them;",
        "see the sections Uncertain numbers of docs/pages/functions.md. Plain calls do not change.",
        "",
        "All real scalar geometry and exchange functions are in scope, including closed forms",
        "that are mathematically exact. Exact here does not mean integer-valued. Mixed count",
        "and real inputs are in scope for their real inputs; counts remain fixed. Arrays,",
        "slices, batch operations and primitive helpers are outside this first scope.",
        "",
        "Regenerate this page: `python3 -I tools/oracle/gen_uncertainty_scope.py --write`.",
        "Read from src/; no external catalogue, paper or library implementation was used.",
        "",
        "## Public functions",
        "",
        "Names include the defining module. Root re-exports refer to the same function.",
        "Float methods are included as helpers. There are no callbacks or integer-only",
        "mathematical free functions in this version.",
        "",
        "| Function | Decision | Input limits and units | Seams |",
        "|---|---|---|---|",
    ]
    for module, name, signature in api["functions"]():
        scope, limits, seams = decision(module, name, signature)
        lines.append(f"| `{module}::{name}` | {scope} | {limits} | {seams} |")
    lines += [
        "",
        "## Seam values and slopes",
        "",
        "All lengths below use one arbitrary unit; factors are dimensionless. A typical caller",
        "standard deviation (std_dev) of the returned factor is **0.001**. The classification",
        "threshold is 1% of that, **0.00001**. A finite step at or below that threshold is",
        "called a **corner** here, including smooth joins; a larger step is a **jump**.",
        "This convention does not assert a derivative discontinuity at a smooth join.",
        "A caller with a much smaller std_dev must compare the step to its own threshold.",
        "",
        "The table uses mpmath at 50 decimal digits. Values are the signed right-minus-left",
        "step at the same point, not a finite-width difference. Slopes use a symmetric",
        "secant of each analytic continuation with delta=1e-15 (printed to 12 digits).",
        "This avoids differentiating a branch predicate. O2 has a logarithmic second",
        "derivative; its displayed first slopes tend to zero. Values below 1e-45 are printed",
        "as 0. P1 retains the source's finite 24-term series, rather than replacing it",
        "with the infinite series. Other equivalent expressions agree to working precision.",
        "",
        "| Seam | Point and varying input | Value step | Left slope | Right slope | Result |",
        "|---|---|---:|---:|---:|---|",
    ]
    delta = mp.mpf("1e-15")

    def show(value: Num) -> str:
        return "0" if abs(value) < mp.mpf("1e-45") else mp.nstr(value, 12)

    for label, point, x, left, right in probes():
        step = right(x) - left(x)
        ls = (left(x + delta) - left(x - delta)) / (2 * delta)
        rs = (right(x + delta) - right(x - delta)) / (2 * delta)
        result = "corner" if abs(step) <= mp.mpf("1e-5") else "jump"
        lines.append(f"| {label} | {point} | {show(step)} | {show(ls)} | {show(rs)} | {result} |")
    lines += [
        "",
        "## Boundaries and shared seams",
        "",
        "- C1 probes each full finite coaxial-cylinder result at b=0. D1/D2 show",
        "  analytic radius continuations only; negative radii remain outside the API domain.",
        "- R1's right slope is the clamp continuation, valid only within 2*eps above 1.",
        "  Its width is 4.440892098500626e-16 for f64 and 2.384185791015625e-7 for f32.",
        "  At f12=0 only the nonnegative side is valid, with value 0 and slope a1/a2.",
        "- R2 is a transition to an error, not a number: the value step and the slope on",
        "  the error side are undefined. The two exchange functions reject r>1 immediately;",
        "  reciprocity rejects r>1+2*eps. This is a domain boundary, not a numeric jump.",
        "- R3 has only one valid side at f12=1 or r=1. The indirect path tends to zero;",
        "  there is no finite value jump. At a1=a2=1,e1=e2=1,f12=1 the limiting value is 1,",
        "  inward slope is 1/2, and the other side is an error (slope undefined).",
        "- R4 is discrete, so derivatives with respect to shields do not exist. For black",
        "  plates and shields, count 0 gives 1 and count 1 gives 1/2: a step of -1/2, a jump",
        "  under the typical std_dev rule. No derivative is assigned to this integer input.",
        "- D1/D2 omit a zero-radius term. The subtracted term vanishes quadratically:",
        "  the one-sided radius slope is 0 and step is 0 (corner); negative radius is invalid.",
        "  This applies separately to either inner radius of an annulus pair.",
        "- E1 has symmetric x/y zero crossings. E2's lateral coordinate crosses zero;",
        "  its height coordinate may only approach zero from above, with slope 0 and no step.",
        "- E3 and O1 are changes in the positive scale used to normalize a homogeneous",
        "  formula. Every max tie has step 0 and identical slopes in exact arithmetic",
        "  (corner), including a three-way tie. E3 gives a representative full-value probe;",
        "  annulus scaling uses the same invariance. E4 changes only the factorization of a.",
        "- E6/E7 apply separately at each annulus radius. E4 applies at both radii.",
        "- O2 also has r=0,d!=0: the angular term tends to 0 quadratically and the radial",
        "  first slope is 0; step 0 (corner). At q=0 the shown continuation has value 0",
        "  and limiting slope 0. Only nonnegative radial coordinates are valid. O1's",
        "  candidates are r1.x1,r2.x1, both y widths, and the two cross-endpoint distances.",
        "- The finite coaxial-cylinder atan2 denominators cross b=l²-(r_outer²-r_inner²)=0",
        "  with positive numerators: no branch-cut jump, equal slopes on both sides.",
        "  f32 promotion is a type choice, not an input seam. There are no lookup tables.",
        "- All other strict positivity/order/angle checks are domain boundaries, with an",
        "  error on at least one side; no two numeric slopes or corner/jump classification",
        "  exist across an error. Touching cylinders d=r1+r2 and touching tubes s=d are",
        "  such boundaries, as are cone angles 0 and pi/2 and strip angles 0 and pi.",
        "- Every function can fail on nonfinite intermediates at extreme finite ratios.",
        "  Overflow, underflow, rounding and libm approximations are float effects, not",
        "  additional real-formula regimes. Limits in the table do not promise that every",
        "  finite valid geometry has representable intermediates. The API returns NoValue",
        "  for a nonfinite result. Underflow can also produce a finite zero. The P1 z=0",
        "  continuation atan(z)/z=1 is smooth with zero first slope; z tends to zero in",
        "  the exact geometry only at an excluded zero ratio or asymptotic limit.",
        "",
        "## Release notes",
        "",
        "Added an inventory for planning uncertainty support; plain calls stay unchanged.",
        "",
    ]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", required=True)
    parser.parse_args()
    generate()
