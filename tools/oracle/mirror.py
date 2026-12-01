"""A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs.

Each function here follows the method that the module doc of its Rust module states, step by
step and in the same operation order, in the type of the file (numpy float64 or float32). The
generator measures the largest error of the mirror against the oracle and sets the tolerance
factor k of each value row from it (k = the smallest power of two at least 4 times that
error, at least 16). It also gives the input check of each row (`check`), with the
comparisons of the crate in the same type. This is not code under test, and the crate does
not call it.
"""

from __future__ import annotations

from typing import TYPE_CHECKING

import numpy as np

if TYPE_CHECKING:
    from collections.abc import Callable

Num = np.floating
SERIES_LIMIT = 0.25  # parallel_rectangles: below this ratio the series form of d is used
SERIES_TERMS = 24


def pi(D: type) -> Num:
    """Return pi in the type D."""
    return D(np.pi)


def reciprocity(D: type, f12: Num, a1: Num, a2: Num) -> Num | None:
    """Mirror of relations::reciprocity."""
    r = f12 * (a1 / a2)
    if r > D(1):
        if r <= D(1) + D(2) * np.finfo(D).eps:
            return D(1)
        return None
    return r


def summation_remainder(D: type, *known: Num) -> Num | None:
    """Mirror of relations::summation_remainder."""
    s, tol = D(0), D(0)
    for f in known:
        s = s + f
        tol = tol + np.finfo(D).eps
    r = D(1) - s
    if r < D(0):
        return D(0) if r >= -tol else None
    return r


def d_term(D: type, x: Num, p: Num, q: Num) -> Num:
    """Mirror of the helper d(x, p, q) = s atan(x / s) - atan(x), s = sqrt(1 + q)."""
    if x < D(SERIES_LIMIT):
        lq = np.log1p(q)
        pw, sign, total = x * p, D(1), D(0)
        for k in range(1, SERIES_TERMS + 1):
            e = -np.expm1(-D(k) * lq)
            total = total + sign * (pw / D(2 * k + 1)) * e
            pw = pw * p
            sign = -sign
        return total
    s = np.sqrt(D(1) + q)
    u = q / (D(1) + s)
    w = x / (s + p)
    z = u * w
    at = np.arctan(z) / z if z > D(0) else D(1)
    return u * (np.arctan(x / s) - w * at)


def parallel_rectangles(D: type, a: Num, b: Num, c: Num) -> Num:
    """Mirror of rectangle_pairs::parallel_rectangles."""
    x, y = a / c, b / c
    p, q = x * x, y * y
    t1 = D(0.5) * np.log1p((p / ((D(1) + p) + q)) * q)
    t2 = x * d_term(D, x, p, q)
    t3 = y * d_term(D, y, q, p)
    return ((t1 + t2) + t3) / (x * y) * (D(2) / pi(D))


def log_part(D: type, u: Num, v: Num, r: Num, r2: Num) -> Num:
    """Mirror of the helper ln(u^2 (1 + u^2 + v^2) / ((1 + u^2) r^2)), r = hypot(u, v)."""
    x = -(v * v) / ((D(1) + u * u) * r2)
    if x >= D(-0.5):
        return np.log1p(x)
    return D(2) * np.log(u / r) + np.log1p(v * v / (D(1) + u * u))


def perpendicular_rectangles(D: type, w: Num, h: Num, el: Num) -> Num:
    """Mirror of rectangle_pairs::perpendicular_rectangles."""
    W, H = w / el, h / el
    ww, hh = W * W, H * H
    r = np.hypot(W, H)
    r2 = ww + hh
    big, sm = (W, H) if W >= H else (H, W)
    if sm >= D(1):
        j = (W * np.arctan(D(1) / W) + H * np.arctan(D(1) / H)) - r * np.arctan(D(1) / r)
    else:
        dr = sm * sm / (big + r)
        j = (
            (pi(D) * big * sm / ((big + sm) + r) - sm * np.arctan(sm)) + dr * np.arctan(r)
        ) + big * np.arctan(dr / (D(1) + r * big))
    lsum = (
        np.log1p((ww / ((D(1) + ww) + hh)) * hh) + ww * log_part(D, W, H, r, r2)
    ) + hh * log_part(D, H, W, r, r2)
    return (j + D(0.25) * lsum) / (pi(D) * W)


def disk_core(D: type, r1: Num, r2: Num, h: Num) -> Num:
    """Mirror of the coaxial-disk method (also used by the annulus)."""
    R1, R2 = r1 / h, r2 / h
    dm, sp = R1 - R2, R1 + R2
    root = np.sqrt(D(1) + dm * dm) * np.sqrt(D(1) + sp * sp)
    return (D(2) * R2 * R2) / (((D(1) + R1 * R1) + R2 * R2) + root)


def coaxial_disks(D: type, r1: Num, r2: Num, h: Num) -> Num:
    """Mirror of disk_pairs::coaxial_disks."""
    return disk_core(D, r1, r2, h)


def disk_to_coaxial_annulus(D: type, r1: Num, ri: Num, ro: Num, h: Num) -> Num:
    """Mirror of disk_pairs::disk_to_coaxial_annulus."""
    inner = disk_core(D, r1, ri, h) if ri > D(0) else D(0)
    return disk_core(D, r1, ro, h) - inner


def cyl_parts(D: type, r: Num, h: Num) -> tuple[Num, Num, Num]:
    """Return R, s = sqrt(1 + 4 R^2) and the denominator (1 + 2 R^2) + s."""
    R = r / h
    tr = D(2) * R
    s = np.sqrt(D(1) + tr * tr)
    return R, s, (D(1) + D(2) * R * R) + s


def cylinder_end_to_end(D: type, r: Num, h: Num) -> Num:
    """Mirror of cylinder_enclosure::cylinder_end_to_end."""
    R, _, den = cyl_parts(D, r, h)
    return D(2) * R * R / den


def cylinder_end_to_side(D: type, r: Num, h: Num) -> Num:
    """Mirror of cylinder_enclosure::cylinder_end_to_side."""
    _, s, den = cyl_parts(D, r, h)
    return (D(1) + s) / den


def cylinder_side_to_end(D: type, r: Num, h: Num) -> Num:
    """Mirror of cylinder_enclosure::cylinder_side_to_end."""
    R, s, den = cyl_parts(D, r, h)
    return (R * D(0.5)) * ((D(1) + s) / den)


def cylinder_side_to_self(D: type, r: Num, h: Num) -> Num:
    """Mirror of cylinder_enclosure::cylinder_side_to_self."""
    R, s, den = cyl_parts(D, r, h)
    delta = D(1) / (s + D(2) * R)
    return ((D(1) + R) + delta * (D(1) - R)) / den


def sphere_to_coaxial_disk(D: type, r: Num, h: Num) -> Num:
    """Mirror of sphere_views::sphere_to_coaxial_disk."""
    R = r / h
    s = np.sqrt(D(1) + R * R)
    return R * R / (s * (D(1) + s)) * D(0.5)


def sphere_to_rectangle_corner(D: type, a: Num, b: Num, h: Num) -> Num:
    """Mirror of sphere_views::sphere_to_rectangle_corner."""
    x, y = a / h, b / h
    return np.arctan((x * y) / np.sqrt((D(1) + x * x) + y * y)) / (D(4) * pi(D))


def concentric_spheres(_D: type, ri: Num, ro: Num) -> Num:
    """Mirror of sphere_views::concentric_spheres."""
    t = ri / ro
    return t * t


def crossed_strings(D: type, crossed: Num, uncrossed: Num, w1: Num) -> Num | None:
    """Mirror of strips_2d::crossed_strings."""
    f = (crossed - uncrossed) / (D(2) * w1)
    return f if D(0) <= f <= D(1) else None


def parallel_strips(D: type, w: Num, h: Num) -> Num:
    """Mirror of strips_2d::parallel_strips."""
    x = h / w
    return D(1) / (np.hypot(D(1), x) + x)


def strips_common_edge(D: type, w1: Num, w2: Num, angle: Num) -> Num:
    """Mirror of strips_2d::strips_common_edge."""
    v = w2 / w1
    half = angle * D(0.5)
    cs, sn = np.cos(half), np.sin(half)
    dv = D(1) - v
    c = np.sqrt(dv * dv + (D(4) * v) * (sn * sn))
    return (D(2) * v * (cs * cs)) / ((D(1) + v) + c)


def parallel_strips_offset(D: type, w1: Num, w2: Num, s: Num, h: Num) -> Num:
    """Mirror of strips_2d::parallel_strips_offset."""
    cross = np.hypot(s + w2, h) + np.hypot(s - w1, h)
    uncross = np.hypot(s, h) + np.hypot((s + w2) - w1, h)
    return (cross - uncross) / (D(2) * w1)


def parallel_cylinders(D: type, r: Num, d: Num) -> Num:
    """Mirror of tubes_2d::parallel_cylinders."""
    x = d / (D(2) * r)
    q = np.sqrt((x - D(1)) * (x + D(1)))
    return (np.arctan2(D(1), q) - D(1) / (x + q)) / pi(D)


def concentric_cylinders(_D: type, ri: Num, ro: Num) -> Num:
    """Mirror of tubes_2d::concentric_cylinders."""
    return ri / ro


def plane_to_tube_row(D: type, d: Num, s: Num) -> Num:
    """Mirror of tubes_2d::plane_to_tube_row."""
    x = d / s
    q = np.sqrt((D(1) - x) * (D(1) + x))
    return x * x / (D(1) + q) + x * np.arctan2(q, x)


def strip_to_cylinder(D: type, r: Num, b1: Num, b2: Num, c: Num) -> Num:
    """Mirror of tubes_2d::strip_to_cylinder."""
    rho, p1, p2 = r / c, b1 / c, b2 / c
    dp = p2 - p1
    return rho * np.arctan2(dp, D(1) + p1 * p2) / dp


def element_to_parallel_rectangle(D: type, a: Num, b: Num, c: Num) -> Num:
    """Mirror of element_views::element_to_parallel_rectangle."""
    x, y = a / c, b / c
    sx, sy = np.hypot(D(1), x), np.hypot(D(1), y)
    return ((x / sx) * np.arctan(y / sx) + (y / sy) * np.arctan(x / sy)) / (D(2) * pi(D))


def element_to_perpendicular_rectangle(D: type, a: Num, b: Num, c: Num) -> Num:
    """Mirror of element_views::element_to_perpendicular_rectangle."""
    x, y = a / c, b / c
    s = np.hypot(D(1), y)
    u = (y * y) / (D(1) + s)
    return (np.arctan((x * u) / (s + x * x)) + np.arctan(x / s) * (u / s)) / (D(2) * pi(D))


def element_to_coaxial_disk(D: type, r: Num, h: Num) -> Num:
    """Mirror of element_views::element_to_coaxial_disk."""
    x = r / h
    t = x * x
    return t / (D(1) + t)


def element_to_sphere(_D: type, r: Num, d: Num) -> Num:
    """Mirror of element_views::element_to_sphere."""
    t = r / d
    return t * t


def corner(D: type, x: Num, y: Num) -> Num:
    """Mirror of the corner function g(x, y) of offset_rectangles (plane distance 1)."""
    hy, hx = np.hypot(y, D(1)), np.hypot(x, D(1))
    return (x * hy * np.arctan(x / hy) + y * hx * np.arctan(y / hx)) - D(0.5) * np.log1p(
        x * x + y * y
    )


def parallel_rectangles_offset(D: type, *a: Num) -> Num:
    """Mirror of offset_rectangles::parallel_rectangles_offset."""
    x0, x1, y0, y1, u0, u1, v0, v1, z = a
    total = D(0)
    for i, xi in enumerate((x0, x1)):
        for j, yj in enumerate((y0, y1)):
            for k, uk in enumerate((u0, u1)):
                for m, vm in enumerate((v0, v1)):
                    g = corner(D, (uk - xi) / z, (vm - yj) / z)
                    total = total + g if (i + j + k + m) % 2 == 0 else total - g
    area = ((x1 - x0) / z) * ((y1 - y0) / z)
    return total / (D(2) * pi(D) * area)


METHODS: dict[str, Callable[..., Num | None]] = {
    n: v
    for n, v in dict(globals()).items()
    if callable(v)
    and not n.startswith("_")
    and n not in {"pi", "d_term", "log_part", "disk_core", "cyl_parts", "corner"}
    and getattr(v, "__module__", None) == __name__
}

# The input checks of each function, in the order of the arguments: (name, rule, other).
# Rules: gt0 (finite, > 0), ge0 (finite, >= 0), frac (finite, in [0, 1]), fin (finite),
# gt (> argument `other`), ge2 (>= 2 times argument `other`), ge (>= argument `other`),
# angle (finite, 0 < v < pi), rect (the four values from this index: finite, x0 < x1, y0 < y1).
CHECKS: dict[str, list[tuple[str, str, int]]] = {
    "reciprocity": [("f12", "frac", 0), ("a1", "gt0", 0), ("a2", "gt0", 0)],
    "parallel_rectangles": [("a", "gt0", 0), ("b", "gt0", 0), ("c", "gt0", 0)],
    "perpendicular_rectangles": [("w", "gt0", 0), ("h", "gt0", 0), ("l", "gt0", 0)],
    "coaxial_disks": [("r1", "gt0", 0), ("r2", "gt0", 0), ("h", "gt0", 0)],
    "disk_to_coaxial_annulus": [
        ("r1", "gt0", 0),
        ("r_inner", "ge0", 0),
        ("r_outer", "gt0", 0),
        ("r_outer", "gt", 1),
        ("h", "gt0", 0),
    ],
    "cylinder_end_to_end": [("r", "gt0", 0), ("h", "gt0", 0)],
    "cylinder_end_to_side": [("r", "gt0", 0), ("h", "gt0", 0)],
    "cylinder_side_to_end": [("r", "gt0", 0), ("h", "gt0", 0)],
    "cylinder_side_to_self": [("r", "gt0", 0), ("h", "gt0", 0)],
    "sphere_to_coaxial_disk": [("r", "gt0", 0), ("h", "gt0", 0)],
    "sphere_to_rectangle_corner": [("a", "gt0", 0), ("b", "gt0", 0), ("h", "gt0", 0)],
    "concentric_spheres": [("r_inner", "gt0", 0), ("r_outer", "gt0", 0), ("r_outer", "gt", 0)],
    "crossed_strings": [("crossed", "gt0", 0), ("uncrossed", "gt0", 0), ("w1", "gt0", 0)],
    "parallel_strips": [("w", "gt0", 0), ("h", "gt0", 0)],
    "strips_common_edge": [("w1", "gt0", 0), ("w2", "gt0", 0), ("angle", "angle", 0)],
    "parallel_strips_offset": [
        ("w1", "gt0", 0),
        ("w2", "gt0", 0),
        ("s", "fin", 0),
        ("h", "gt0", 0),
    ],
    "parallel_cylinders": [("r", "gt0", 0), ("d", "gt0", 0), ("d", "ge2", 0)],
    "concentric_cylinders": [("r_inner", "gt0", 0), ("r_outer", "gt0", 0), ("r_outer", "gt", 0)],
    "plane_to_tube_row": [("d", "gt0", 0), ("s", "gt0", 0), ("s", "ge", 0)],
    "strip_to_cylinder": [
        ("r", "gt0", 0),
        ("b1", "fin", 0),
        ("b2", "fin", 0),
        ("b2", "gt", 1),
        ("c", "gt0", 0),
        ("c", "gt", 0),
    ],
    "element_to_parallel_rectangle": [("a", "gt0", 0), ("b", "gt0", 0), ("c", "gt0", 0)],
    "element_to_perpendicular_rectangle": [("a", "gt0", 0), ("b", "gt0", 0), ("c", "gt0", 0)],
    "element_to_coaxial_disk": [("r", "gt0", 0), ("h", "gt0", 0)],
    "element_to_sphere": [("r", "gt0", 0), ("d", "gt0", 0), ("d", "gt", 0)],
    "parallel_rectangles_offset": [("r1", "rect", 0), ("r2", "rect", 4), ("z", "gt0", 0)],
}


def rule_ok(D: type, rule: str, args: list[Num], i: int, other: int) -> bool:
    """Return True when the argument i passes the rule (comparisons in the type D)."""
    v = args[i] if rule != "rect" else D(0)
    fin = bool(np.isfinite(v))
    simple = {
        "gt0": fin and v > D(0),
        "ge0": fin and v >= D(0),
        "frac": fin and D(0) <= v <= D(1),
        "fin": fin,
        "gt": v > args[other],
        "ge": v >= args[other],
        "ge2": v >= D(2) * args[other],
        "angle": fin and D(0) < v < pi(D),
    }
    if rule in simple:
        return bool(simple[rule])
    x0, x1, y0, y1 = args[other : other + 4]
    return bool(np.all(np.isfinite([x0, x1, y0, y1])) and x0 < x1 and y0 < y1)


def check(D: type, name: str, args: list[Num]) -> str | None:
    """Return the name of the first argument that fails its check, or None."""
    if name == "summation_remainder":
        ok = all(np.isfinite(v) and D(0) <= v <= D(1) for v in args)
        return None if ok else "known"
    for arg_name, rule, other in CHECKS[name]:
        idx = other if rule == "rect" else position(name, arg_name)
        if not rule_ok(D, rule, args, idx, other):
            return arg_name
    return None


def position(name: str, arg_name: str) -> int:
    """Return the index of a named argument in the argument list of a function."""
    names: list[str] = []
    for n, rule, _ in CHECKS[name]:
        if rule == "rect":
            names.extend([n] * 4)
        elif n not in names:
            names.append(n)
    return names.index(arg_name)
