"""The oracle of ricemath-viewfactor: routes O, S and X of every function of the plan.

Route O: the closed form of each view factor in mpmath (the working precision is set by the
generator, 70 digits). Route S: a second calculation that does not use that closed form: a
numerical integral of the defining integral (mpmath.quad, with an inner integral done by hand
where it is short), the corner-function sum for parallel rectangles, or exact rational
arithmetic for the relations. Route X: scipy (float64) quadrature of the same defining integral,
a coarse independent check. No code here is code under test, and the crate does not call it.

Every function takes the arguments in the order of the Rust signature, as mpmath numbers made
from the binary values of the fixture (exact), and returns an mpmath number, or None when the
function has no value (Error::NoValue).
"""

from __future__ import annotations

from fractions import Fraction
from typing import TYPE_CHECKING

import mpmath as mp
from scipy import integrate

if TYPE_CHECKING:
    from collections.abc import Callable

Num = mp.mpf

# ---------------------------------------------------------------- route O: closed forms


def o_reciprocity(f12: Num, a1: Num, a2: Num) -> Num | None:
    """Return F21 = A1 F12 / A2, or None when it is greater than 1."""
    r = f12 * a1 / a2
    return None if r > 1 else r


def o_summation_remainder(*known: Num) -> Num | None:
    """Return 1 - sum(known), or None when it is less than 0."""
    r = 1 - mp.fsum(known)
    return None if r < 0 else r


def o_parallel_rectangles(a: Num, b: Num, c: Num) -> Num:
    """Return F of two equal, directly opposed parallel rectangles a x b at the distance c."""
    x, y = a / c, b / c
    p, q = 1 + x * x, 1 + y * y
    t = (
        mp.log(p * q / (p + q - 1)) / 2
        + x * mp.sqrt(q) * mp.atan(x / mp.sqrt(q))
        + y * mp.sqrt(p) * mp.atan(y / mp.sqrt(p))
        - x * mp.atan(x)
        - y * mp.atan(y)
    )
    return 2 * t / (mp.pi * x * y)


def o_perpendicular_rectangles(w: Num, h: Num, el: Num) -> Num:
    """Return F from the rectangle w x l to the rectangle h x l (common edge l, 90 degrees)."""
    W, H = w / el, h / el
    r = mp.sqrt(W * W + H * H)
    j = W * mp.atan(1 / W) + H * mp.atan(1 / H) - r * mp.atan(1 / r)
    s = 1 + W * W + H * H
    a = (1 + W * W) * (1 + H * H) / s
    b = W * W * s / ((1 + W * W) * (W * W + H * H))
    c = H * H * s / ((1 + H * H) * (W * W + H * H))
    lg = mp.log(a) + W * W * mp.log(b) + H * H * mp.log(c)
    return (j + lg / 4) / (mp.pi * W)


def o_coaxial_disks(r1: Num, r2: Num, h: Num) -> Num:
    """Return F from the disk r1 to the coaxial parallel disk r2 at the distance h."""
    R1, R2 = r1 / h, r2 / h
    s = 1 + (1 + R2 * R2) / (R1 * R1)
    return (s - mp.sqrt(s * s - 4 * (R2 / R1) ** 2)) / 2


def o_disk_to_coaxial_annulus(r1: Num, ri: Num, ro: Num, h: Num) -> Num | None:
    """Return F from the disk r1 to the coaxial annulus ri..ro at the distance h."""
    inner = o_coaxial_disks(r1, ri, h) if ri > 0 else mp.mpf(0)
    return o_coaxial_disks(r1, ro, h) - inner


def o_cylinder_end_to_end(r: Num, h: Num) -> Num:
    """Return F from one end disk of a closed cylinder to the other end."""
    return o_coaxial_disks(r, r, h)


def o_cylinder_end_to_side(r: Num, h: Num) -> Num:
    """Return F from one end disk of a closed cylinder to its side."""
    return 1 - o_coaxial_disks(r, r, h)


def o_cylinder_side_to_end(r: Num, h: Num) -> Num:
    """Return F from the side of a closed cylinder to one end disk."""
    return (r / (2 * h)) * (1 - o_coaxial_disks(r, r, h))


def o_cylinder_side_to_self(r: Num, h: Num) -> Num:
    """Return F from the side of a closed cylinder to itself."""
    return 1 - 2 * o_cylinder_side_to_end(r, h)


def o_sphere_to_coaxial_disk(r: Num, h: Num) -> Num:
    """Return F from a sphere to a disk r whose axis goes through its center (distance h)."""
    return (1 - 1 / mp.sqrt(1 + (r / h) ** 2)) / 2


def o_sphere_to_rectangle_corner(a: Num, b: Num, h: Num) -> Num:
    """Return F from a sphere to a rectangle a x b, center on the normal through a corner."""
    x, y = a / h, b / h
    return mp.atan(x * y / mp.sqrt(1 + x * x + y * y)) / (4 * mp.pi)


def o_concentric_spheres(ri: Num, ro: Num) -> Num | None:
    """Return F from the outer sphere ro to the inner sphere ri."""
    return (ri / ro) ** 2


def o_crossed_strings(crossed: Num, uncrossed: Num, w1: Num) -> Num | None:
    """Return (crossed - uncrossed) / (2 w1), or None outside [0, 1]."""
    f = (crossed - uncrossed) / (2 * w1)
    return f if 0 <= f <= 1 else None


def o_parallel_strips(w: Num, h: Num) -> Num:
    """Return F of two equal, directly opposed parallel strips w at the distance h (2D)."""
    x = h / w
    return mp.sqrt(1 + x * x) - x


def o_strips_common_edge(w1: Num, w2: Num, angle: Num) -> Num:
    """Return F from the strip w1 to the strip w2 with a common edge at the angle (2D)."""
    c = mp.sqrt(w1 * w1 + w2 * w2 - 2 * w1 * w2 * mp.cos(angle))
    return (w1 + w2 - c) / (2 * w1)


def o_parallel_strips_offset(w1: Num, w2: Num, s: Num, h: Num) -> Num:
    """Return F from the strip [0, w1] to the parallel strip [s, s + w2] at the distance h."""

    def d(x1: Num, x2: Num) -> Num:
        return mp.sqrt((x2 - x1) ** 2 + h * h)

    return (d(0, s + w2) + d(w1, s) - d(0, s) - d(w1, s + w2)) / (2 * w1)


def o_parallel_cylinders(r: Num, d: Num) -> Num:
    """Return F between two equal parallel cylinders r with the center distance d (2D)."""
    x = d / (2 * r)
    return (mp.sqrt(x * x - 1) + mp.asin(1 / x) - x) / mp.pi


def o_concentric_cylinders(ri: Num, ro: Num) -> Num | None:
    """Return F from the outer cylinder ro to the inner cylinder ri (2D)."""
    return ri / ro


def o_plane_to_tube_row(d: Num, s: Num) -> Num:
    """Return F from a plane to a parallel row of tubes (diameter d, pitch s) (2D)."""
    x = d / s
    return 1 - mp.sqrt(1 - x * x) + x * mp.atan(mp.sqrt(1 / (x * x) - 1))


def o_strip_to_cylinder(r: Num, b1: Num, b2: Num, c: Num) -> Num:
    """Return F from the strip [b1, b2] to a parallel cylinder r at the axis distance c (2D)."""
    return r / (b2 - b1) * (mp.atan(b2 / c) - mp.atan(b1 / c))


def o_element_to_parallel_rectangle(a: Num, b: Num, c: Num) -> Num:
    """Return F from an element to a parallel rectangle a x b, normal through a corner."""
    x, y = a / c, b / c
    sx, sy = mp.sqrt(1 + x * x), mp.sqrt(1 + y * y)
    return (x / sx * mp.atan(y / sx) + y / sy * mp.atan(x / sy)) / (2 * mp.pi)


def o_element_to_perpendicular_rectangle(a: Num, b: Num, c: Num) -> Num:
    """Return F from an element to a perpendicular rectangle a x b at the distance c."""
    x, y = a / c, b / c
    s = mp.sqrt(1 + y * y)
    return (mp.atan(x) - mp.atan(x / s) / s) / (2 * mp.pi)


def o_element_to_coaxial_disk(r: Num, h: Num) -> Num:
    """Return F from an element to a parallel disk r on its normal at the distance h."""
    x = r / h
    return x * x / (1 + x * x)


def o_element_to_sphere(r: Num, d: Num) -> Num | None:
    """Return F from an element facing the center of a sphere r at the center distance d."""
    return (r / d) ** 2


def corner_g(x: Num, y: Num, z: Num) -> Num:
    """Return the corner function G of the parallel-rectangle sum (Num z the plane distance)."""
    ry, rx = mp.sqrt(y * y + z * z), mp.sqrt(x * x + z * z)
    t = -z * z / 2 * mp.log(x * x + y * y + z * z)
    if x != 0:
        t += x * ry * mp.atan(x / ry)
    if y != 0:
        t += y * rx * mp.atan(y / rx)
    return t


def corner_sum(rect1: tuple[Num, ...], rect2: tuple[Num, ...], z: Num) -> tuple[Num, Num]:
    """Return the 16-term corner sum A1 F12 and the sum of the absolute terms, divided by A1."""
    x0, x1, y0, y1 = rect1
    u0, u1, v0, v1 = rect2
    total, size = mp.mpf(0), mp.mpf(0)
    for i, xi in enumerate((x0, x1)):
        for j, yj in enumerate((y0, y1)):
            for k, uk in enumerate((u0, u1)):
                for m, vm in enumerate((v0, v1)):
                    g = corner_g(uk - xi, vm - yj, z)
                    total += (-1) ** (i + j + k + m) * g
                    size += abs(g)
    area = (x1 - x0) * (y1 - y0)
    return total / (2 * mp.pi * area), size / (2 * mp.pi * area)


def o_parallel_rectangles_offset(*a: Num) -> Num:
    """Return F between two parallel rectangles with edges parallel (corner-function sum)."""
    return corner_sum(a[0:4], a[4:8], a[8])[0]


# ---------------------------------------------------------------- route S


def quad(f: Callable[..., Num], *ranges: list[Num]) -> Num:
    """Return the mpmath tanh-sinh integral of f over the ranges (each a list of break points)."""
    return mp.quad(f, *ranges)


def split(a: Num, b: Num, n: int) -> list[Num]:
    """Return n + 1 equal break points from a to b."""
    return [a + (b - a) * i / n for i in range(n + 1)]


def int_atan(el: Num, m: Num) -> Num:
    """Return the integral of atan(x / m) for x from 0 to el."""
    return el * mp.atan(el / m) - m / 2 * mp.log(1 + (el / m) ** 2)


def s_parallel_rectangles(a: Num, b: Num, c: Num) -> Num:
    """Route S: the corner-function sum of the two rectangles."""
    return corner_sum((0, a, 0, b), (0, a, 0, b), c)[0]


def s_perpendicular_rectangles(w: Num, h: Num, el: Num) -> Num:
    """Route S: the element view factor integrated over the source (inner integral by hand)."""

    def g(c: Num) -> Num:
        m = mp.sqrt(h * h + c * c)
        return (int_atan(el, c) - c / m * int_atan(el, m)) / (2 * mp.pi)

    return 2 * quad(g, [0, w]) / (w * el)


def disk_element(rho: Num, r2: Num, h: Num) -> Num:
    """Return F from an element parallel to a disk r2, at the offset rho from its axis."""
    t = h * h + rho * rho
    return (1 - (t - r2 * r2) / mp.sqrt((t + r2 * r2) ** 2 - 4 * rho * rho * r2 * r2)) / 2


def s_coaxial_disks(r1: Num, r2: Num, h: Num) -> Num:
    """Route S: the off-axis element view factor integrated over the source disk."""
    pts = [0, r1] if r2 >= r1 else [0, r1 / 2, r1]
    return 2 * quad(lambda p: p * disk_element(p, r2, h), pts) / (r1 * r1)


def s_disk_to_coaxial_annulus(r1: Num, ri: Num, ro: Num, h: Num) -> Num:
    """Route S: the element view factor to the annulus integrated over the source disk."""

    def f(p: Num) -> Num:
        inner = disk_element(p, ri, h) if ri > 0 else 0
        return p * (disk_element(p, ro, h) - inner)

    return 2 * quad(f, [0, r1]) / (r1 * r1)


def s_cylinder_end_to_end(r: Num, h: Num) -> Num:
    """Route S: the coaxial disks of route S."""
    return s_coaxial_disks(r, r, h)


def s_cylinder_end_to_side(r: Num, h: Num) -> Num:
    """Route S: the summation rule with the end-to-end value of route S."""
    return 1 - s_coaxial_disks(r, r, h)


def s_cylinder_side_to_end(r: Num, h: Num) -> Num:
    """Route S: reciprocity with the end-to-side value of route S."""
    return (mp.pi * r * r) / (2 * mp.pi * r * h) * (1 - s_coaxial_disks(r, r, h))


def s_cylinder_side_to_self(r: Num, h: Num) -> Num:
    """Route S: the summation rule with the side-to-end value of route S."""
    return 1 - 2 * s_cylinder_side_to_end(r, h)


def s_sphere_to_coaxial_disk(r: Num, h: Num) -> Num:
    """Route S: the solid angle of the disk over 4 pi, by quadrature."""
    return quad(lambda p: p * h / (2 * (p * p + h * h) ** mp.mpf(1.5)), [0, r])


def s_sphere_to_rectangle_corner(a: Num, b: Num, h: Num) -> Num:
    """Route S: the solid angle of the rectangle over 4 pi (inner integral by hand)."""

    def f(x: Num) -> Num:
        m = x * x + h * h
        return b / (m * mp.sqrt(m + b * b))

    return h * quad(f, [0, a]) / (4 * mp.pi)


def exact(*v: Num) -> list[Fraction]:
    """Return the exact rational values of mpmath numbers made from binary floats."""
    return [Fraction(float(x)) for x in v]


def s_reciprocity(f12: Num, a1: Num, a2: Num) -> Num | None:
    """Route S: exact rational arithmetic."""
    f, x, y = exact(f12, a1, a2)
    r = f * x / y
    return None if r > 1 else mp.mpf(r.numerator) / r.denominator


def s_summation_remainder(*known: Num) -> Num | None:
    """Route S: exact rational arithmetic."""
    r = 1 - sum(exact(*known), Fraction(0))
    return None if r < 0 else mp.mpf(r.numerator) / r.denominator


def s_concentric_spheres(ri: Num, ro: Num) -> Num:
    """Route S: exact rational arithmetic."""
    a, b = exact(ri, ro)
    r = (a / b) ** 2
    return mp.mpf(r.numerator) / r.denominator


def s_concentric_cylinders(ri: Num, ro: Num) -> Num:
    """Route S: exact rational arithmetic."""
    a, b = exact(ri, ro)
    r = a / b
    return mp.mpf(r.numerator) / r.denominator


def s_element_to_sphere(r: Num, d: Num) -> Num:
    """Route S: the kernel integrated over the visible cap of the sphere."""

    def f(psi: Num) -> Num:
        c = mp.cos(psi)
        s2 = r * r * mp.sin(psi) ** 2 + (d - r * c) ** 2
        return 2 * r * r * mp.sin(psi) * (d - r * c) * (d * c - r) / (s2 * s2)

    return quad(f, [0, mp.acos(r / d)])


def s_crossed_strings(crossed: Num, uncrossed: Num, w1: Num) -> Num | None:
    """Route S: exact rational arithmetic."""
    c, u, w = exact(crossed, uncrossed, w1)
    f = (c - u) / (2 * w)
    return mp.mpf(f.numerator) / f.denominator if 0 <= f <= 1 else None


def strip_element(x: Num, lo: Num, hi: Num, h: Num) -> Num:
    """Return F from a line element at x to the parallel strip [lo, hi] at the distance h (2D)."""
    return (
        (hi - x) / mp.sqrt((hi - x) ** 2 + h * h) - (lo - x) / mp.sqrt((lo - x) ** 2 + h * h)
    ) / 2


def s_parallel_strips(w: Num, h: Num) -> Num:
    """Route S: the element view factor integrated over the source strip."""
    return quad(lambda x: strip_element(x, 0, w, h), [0, w / 2, w]) / w


def s_parallel_strips_offset(w1: Num, w2: Num, s: Num, h: Num) -> Num:
    """Route S: the element view factor integrated over the source strip."""
    pts = sorted({mp.mpf(0), w1, *(p for p in (s, s + w2) if 0 < p < w1)})
    return quad(lambda x: strip_element(x, s, s + w2, h), pts) / w1


def s_strips_common_edge(w1: Num, w2: Num, angle: Num) -> Num:
    """Route S: the element view factor integrated over the source strip."""
    qx, qy = w2 * mp.cos(angle), w2 * mp.sin(angle)

    def f(t: Num) -> Num:
        return ((qx - t) / mp.sqrt((qx - t) ** 2 + qy * qy) + 1) / 2

    return quad(f, [0, w1]) / w1


def visible(center_angle: Num, half: Num) -> Num:
    """Return (sin(hi) - sin(lo)) / 2 of the angle interval clipped to [-pi/2, pi/2]."""
    lo = max(center_angle - half, -mp.pi / 2)
    hi = min(center_angle + half, mp.pi / 2)
    return (mp.sin(hi) - mp.sin(lo)) / 2 if hi > lo else mp.mpf(0)


def s_parallel_cylinders(r: Num, d: Num) -> Num:
    """Route S: the element view factor integrated around the source cylinder (clipped)."""

    def f(phi: Num) -> Num:
        px, py = r * mp.cos(phi), r * mp.sin(phi)
        nx, ny = mp.cos(phi), mp.sin(phi)
        vx, vy = d - px, -py
        dist = mp.sqrt(vx * vx + vy * vy)
        ang = mp.atan2(nx * vy - ny * vx, nx * vx + ny * vy)
        return visible(ang, mp.asin(r / dist))

    return quad(f, split(-mp.pi / 2, mp.pi / 2, 64)) / (2 * mp.pi)


def s_plane_to_tube_row(d: Num, s: Num) -> Num:
    """Route S: the element view factor (union of the tube shadows) integrated over a pitch."""
    r, c = d / 2, d / 2 + s
    n_far = 20

    def f(x: Num) -> Num:
        spans = []
        for n in range(-n_far, n_far + 1):
            dx = n * s - x
            spans.append((mp.atan2(dx, c), mp.asin(r / mp.sqrt(dx * dx + c * c))))
        lo_cut = spans[-1][0] - spans[-1][1]
        hi_cut = spans[0][0] + spans[0][1]
        ivs = sorted(
            [(a - b, a + b) for a, b in spans] + [(lo_cut, mp.pi / 2), (-mp.pi / 2, hi_cut)]
        )
        total, cur_lo, cur_hi = mp.mpf(0), ivs[0][0], ivs[0][1]
        for lo, hi in ivs[1:]:
            if lo > cur_hi:
                total += mp.sin(cur_hi) - mp.sin(cur_lo)
                cur_lo, cur_hi = lo, hi
            else:
                cur_hi = max(cur_hi, hi)
        return (total + mp.sin(cur_hi) - mp.sin(cur_lo)) / 2

    return quad(f, split(0, s / 2, 8)) / (s / 2)


def s_strip_to_cylinder(r: Num, b1: Num, b2: Num, c: Num) -> Num:
    """Route S: the element view factor r c / (b^2 + c^2) integrated over the strip."""
    pts = sorted({b1, b2, *([mp.mpf(0)] if b1 < 0 < b2 else [])})
    return quad(lambda b: r * c / (b * b + c * c), pts) / (b2 - b1)


def s_element_to_parallel_rectangle(a: Num, b: Num, c: Num) -> Num:
    """Route S: the kernel c^2 / (pi S^4) integrated over the rectangle (inner by hand)."""

    def f(x: Num) -> Num:
        m2 = x * x + c * c
        m = mp.sqrt(m2)
        return c * c * (b / (m2 + b * b) + mp.atan(b / m) / m) / (2 * m2)

    return quad(f, [0, a]) / mp.pi


def s_element_to_perpendicular_rectangle(a: Num, b: Num, c: Num) -> Num:
    """Route S: the kernel integrated over the rectangle (inner integral by hand)."""
    return (
        c * quad(lambda x: 1 / (x * x + c * c) - 1 / (x * x + c * c + b * b), [0, a]) / (2 * mp.pi)
    )


def s_element_to_coaxial_disk(r: Num, h: Num) -> Num:
    """Route S: the kernel integrated over the disk."""
    return quad(lambda p: 2 * p * h * h / (p * p + h * h) ** 2, [0, r])


def e_par(x: Num, y: Num, z: Num) -> Num:
    """Return the signed element view factor to the rectangle [0, x] x [0, y] at the height z."""
    sx, sy = mp.sqrt(z * z + x * x), mp.sqrt(z * z + y * y)
    return (x / sx * mp.atan(y / sx) + y / sy * mp.atan(x / sy)) / (2 * mp.pi)


def s_parallel_rectangles_offset(*a: Num) -> Num:
    """Route S: the element view factor (signed corner sum) integrated over the source."""
    x0, x1, y0, y1, u0, u1, v0, v1, z = a

    def f(x: Num, y: Num) -> Num:
        return (
            e_par(u1 - x, v1 - y, z)
            - e_par(u0 - x, v1 - y, z)
            - e_par(u1 - x, v0 - y, z)
            + e_par(u0 - x, v0 - y, z)
        )

    xs = sorted({x0, x1, *(p for p in (u0, u1) if x0 < p < x1)})
    ys = sorted({y0, y1, *(p for p in (v0, v1) if y0 < p < y1)})
    return quad(f, xs, ys) / ((x1 - x0) * (y1 - y0))


# ---------------------------------------------------------------- route X (scipy, float64)


def q1(f: Callable[[float], float], a: float, b: float, points: list[float] | None = None) -> float:
    """Return the scipy quad integral of f from a to b."""
    return float(integrate.quad(f, a, b, epsabs=0, epsrel=1e-12, limit=400, points=points)[0])


def x_coaxial_disks(r1: float, r2: float, h: float) -> float:
    """Route X: scipy quadrature of the off-axis element view factor."""

    def f(p: float) -> float:
        t = h * h + p * p
        return p * (1 - (t - r2 * r2) / ((t + r2 * r2) ** 2 - 4 * p * p * r2 * r2) ** 0.5) / 2

    return 2 * q1(f, 0, r1) / (r1 * r1)


def x_sphere_to_coaxial_disk(r: float, h: float) -> float:
    """Route X: scipy quadrature of the solid angle."""
    return q1(lambda p: p * h / (2 * (p * p + h * h) ** 1.5), 0, r)


def x_element_to_coaxial_disk(r: float, h: float) -> float:
    """Route X: scipy quadrature of the kernel over the disk."""
    return q1(lambda p: 2 * p * h * h / (p * p + h * h) ** 2, 0, r)


def x_element_to_perpendicular_rectangle(a: float, b: float, c: float) -> float:
    """Route X: scipy quadrature of the kernel over the rectangle (inner by hand)."""
    return (
        c
        * q1(lambda x: 1 / (x * x + c * c) - 1 / (x * x + c * c + b * b), 0, a)
        / (2 * 3.141592653589793)
    )


def x_parallel_strips(w: float, h: float) -> float:
    """Route X: scipy quadrature of the element view factor."""

    def f(x: float) -> float:
        return ((w - x) / ((w - x) ** 2 + h * h) ** 0.5 + x / (x * x + h * h) ** 0.5) / 2

    return q1(f, 0, w) / w


def x_strip_to_cylinder(r: float, b1: float, b2: float, c: float) -> float:
    """Route X: scipy quadrature of the element view factor."""
    pts = [0.0] if b1 < 0 < b2 else None
    return q1(lambda b: r * c / (b * b + c * c), b1, b2, pts) / (b2 - b1)


def x_parallel_rectangles(a: float, b: float, c: float) -> float:
    """Route X: scipy double quadrature of the kernel c^2 / (pi S^4) over both projections."""

    def f(dy: float, dx: float) -> float:
        return (
            (a - abs(dx))
            * (b - abs(dy))
            * c
            * c
            / (3.141592653589793 * (dx * dx + dy * dy + c * c) ** 2)
        )

    v = integrate.dblquad(f, -a, a, -b, b, epsabs=0, epsrel=1e-10)[0]
    return float(v) / (a * b)


O_TABLE: dict[str, Callable[..., Num | None]] = {
    k[2:]: v for k, v in dict(globals()).items() if k.startswith("o_") and callable(v)
}
S_TABLE: dict[str, Callable[..., Num | None]] = {
    k[2:]: v for k, v in dict(globals()).items() if k.startswith("s_") and callable(v)
}
X_TABLE: dict[str, Callable[..., float]] = {
    k[2:]: v for k, v in dict(globals()).items() if k.startswith("x_") and callable(v)
}
