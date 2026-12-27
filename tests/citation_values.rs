//! One value for each group of functions closed by derivation in `docs/bibliography/functions.toml`.
//!
//! Each expected value is computed here from the closed form that the `Derivation:` part of the
//! doc comment ends with (not from a fixture), and compared with a relative tolerance that fits
//! the printed `f64` digits.

use core::f64::consts::PI;
use ricemath_viewfactor::cylinder_enclosure::*;
use ricemath_viewfactor::disk_pairs::*;
use ricemath_viewfactor::element_views::*;
use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset};
use ricemath_viewfactor::rectangle_pairs::{parallel_rectangles, perpendicular_rectangles};
use ricemath_viewfactor::relations::*;
use ricemath_viewfactor::sphere_views::*;
use ricemath_viewfactor::strips_2d::*;
use ricemath_viewfactor::tubes_2d::*;

fn close(got: f64, want: f64, rel: f64) {
    assert!(
        (got - want).abs() <= rel * want.abs().max(1e-300),
        "got {got:e}, want {want:e}"
    );
}

#[test]
fn strings_group() {
    // crossed strings: (crossed - uncrossed) / (2 w1)
    close(crossed_strings(5.0, 3.0, 2.0).unwrap(), 0.5, 1e-14);
    // parallel strips: (2 sqrt(w^2 + h^2) - 2 h) / (2 w)
    let (w, h) = (1.5_f64, 0.7_f64);
    close(
        parallel_strips(w, h).unwrap(),
        (2.0 * (w * w + h * h).sqrt() - 2.0 * h) / (2.0 * w),
        1e-13,
    );
    // offset strips with s = 0 and equal widths are the equal strips
    close(
        parallel_strips_offset(w, w, 0.0, h).unwrap(),
        parallel_strips(w, h).unwrap(),
        1e-12,
    );
    // common edge: (w1 + w2 - c) / (2 w1), c the third side
    let (w1, w2, ang) = (1.0_f64, 2.0_f64, 1.1_f64);
    let c = (w1 * w1 + w2 * w2 - 2.0 * w1 * w2 * ang.cos()).sqrt();
    close(
        strips_common_edge(w1, w2, ang).unwrap(),
        (w1 + w2 - c) / (2.0 * w1),
        1e-13,
    );
}

#[test]
fn cylinders_group() {
    // the outer surface sees the inner one by the area ratio: r1/r2 and (r1/r2)^2
    close(concentric_spheres(1.0, 2.0).unwrap(), 0.25, 1e-15);
    close(concentric_cylinders(1.0, 4.0).unwrap(), 0.25, 1e-15);
    // equal cylinders: (sqrt(X^2 - 1) + asin(1/X) - X) / pi
    let (r, d) = (1.0_f64, 3.0_f64);
    let x = d / (2.0 * r);
    close(
        parallel_cylinders(r, d).unwrap(),
        ((x * x - 1.0).sqrt() + (1.0 / x).asin() - x) / PI,
        1e-12,
    );
    // unequal: crossed and uncrossed belts of tangent lengths and arcs
    let (r1, r2, d) = (1.0_f64, 2.0_f64, 5.0_f64);
    let (tc, tu) = ((r1 + r2) / d, (r2 - r1) / d);
    let lc = (d * d - (r1 + r2).powi(2)).sqrt();
    let lu = (d * d - (r1 - r2).powi(2)).sqrt();
    let crossed = 2.0 * lc + (r1 + r2) * (PI + 2.0 * tc.asin());
    let uncrossed = 2.0 * lu + r2 * (PI + 2.0 * tu.asin()) + r1 * (PI - 2.0 * tu.asin());
    close(
        parallel_cylinders_unequal(r1, r2, d).unwrap(),
        (crossed - uncrossed) / (4.0 * PI * r1),
        1e-12,
    );
    // plane and tube row: p acos(p) + 1 - sqrt(1 - p^2)
    let p = 0.4_f64;
    close(
        plane_to_tube_row(p, 1.0).unwrap(),
        p * p.acos() + 1.0 - (1.0 - p * p).sqrt(),
        1e-13,
    );
    // strip to cylinder: r (atan(b2/c) - atan(b1/c)) / (b2 - b1)
    let (r, b1, b2, c) = (0.5_f64, -1.0_f64, 2.0_f64, 1.5_f64);
    close(
        strip_to_cylinder(r, b1, b2, c).unwrap(),
        r * ((b2 / c).atan() - (b1 / c).atan()) / (b2 - b1),
        1e-13,
    );
}

#[test]
fn element_rectangles_group() {
    let (a, b, c) = (1.0_f64, 2.0_f64, 1.5_f64);
    let (x, y) = (a / c, b / c);
    let hx = (1.0 + x * x).sqrt();
    let hy = (1.0 + y * y).sqrt();
    close(
        element_to_parallel_rectangle(a, b, c).unwrap(),
        (x / hx * (y / hx).atan() + y / hy * (x / hy).atan()) / (2.0 * PI),
        1e-13,
    );
    close(
        element_to_perpendicular_rectangle(a, b, c).unwrap(),
        ((x).atan() - (x / hy).atan() / hy) / (2.0 * PI),
        1e-13,
    );
    // the offset forms are signed sums of corner rectangles: corner at 0 gives the plain form
    close(
        element_to_parallel_rectangle_offset(0.0, a, 0.0, b, c).unwrap(),
        element_to_parallel_rectangle(a, b, c).unwrap(),
        1e-12,
    );
}

fn g(x: f64, y: f64) -> f64 {
    let (hx, hy) = ((1.0 + x * x).sqrt(), (1.0 + y * y).sqrt());
    x * hy * (x / hy).atan() + y * hx * (y / hx).atan() - (1.0 + x * x + y * y).ln() / 2.0
}

#[test]
fn parallel_rectangles_group() {
    // starting equation: g_xxyy = 2 / (1 + x^2 + y^2)^2 by a central difference of g
    let (x, y, s) = (0.6_f64, 0.9_f64, 0.05_f64);
    let mut d = 0.0;
    for (i, sx) in [-1.0, 0.0, 1.0].iter().enumerate() {
        for (j, sy) in [-1.0, 0.0, 1.0].iter().enumerate() {
            let wx = [1.0, -2.0, 1.0][i];
            let wy = [1.0, -2.0, 1.0][j];
            d += wx * wy * g(x + sx * s, y + sy * s);
        }
    }
    close(d / s.powi(4), 2.0 / (1.0 + x * x + y * y).powi(2), 5e-3);
    // closed form for equal opposite rectangles
    let (a, b, c) = (1.0_f64, 2.0_f64, 1.5_f64);
    let (xx, yy) = (a / c, b / c);
    let sum = 4.0 * (g(xx, yy) - g(xx, 0.0) - g(0.0, yy) + g(0.0, 0.0));
    close(
        parallel_rectangles(a, b, c).unwrap(),
        sum / (2.0 * PI * xx * yy),
        1e-11,
    );
    let r = Rect {
        x0: 0.0,
        x1: a,
        y0: 0.0,
        y1: b,
    };
    close(
        parallel_rectangles_offset(r, r, c).unwrap(),
        parallel_rectangles(a, b, c).unwrap(),
        1e-11,
    );
}

fn h_corner(x: f64, z: f64, d: f64) -> f64 {
    let r2 = x * x + z * z;
    let q = r2 + d * d;
    if q == 0.0 {
        return 0.0;
    }
    let atan_term = if r2 == 0.0 {
        0.0
    } else {
        r2.sqrt() * d * (d / r2.sqrt()).atan()
    };
    (d * d - r2) * q.ln() / 4.0 + atan_term
}

#[test]
fn perpendicular_rectangles_group() {
    // starting equation: H_dd = ln(q)/2 + 3/2 by a central difference
    let (x, z, d, s) = (0.7_f64, 1.1_f64, 0.4_f64, 1e-3_f64);
    let dd = (h_corner(x, z, d + s) - 2.0 * h_corner(x, z, d) + h_corner(x, z, d - s)) / (s * s);
    close(dd, ((x * x + z * z + d * d).ln()) / 2.0 + 1.5, 1e-6);
    // 16-term signed sum of H divided by 2 pi A1
    let (w, h, l) = (1.0_f64, 2.0_f64, 1.5_f64);
    let mut sum = 0.0;
    for (i, xv) in [0.0, w].iter().enumerate() {
        for (j, zv) in [0.0, h].iter().enumerate() {
            for (k, y1) in [0.0, l].iter().enumerate() {
                for (m, y2) in [0.0, l].iter().enumerate() {
                    let sign = if (i + j + k + m) % 2 == 0 { 1.0 } else { -1.0 };
                    sum += sign * h_corner(*xv, *zv, y1 - y2);
                }
            }
        }
    }
    close(
        perpendicular_rectangles(w, h, l).unwrap(),
        (sum / (2.0 * PI * w * l)).abs(),
        1e-11,
    );
}

#[test]
fn disks_group() {
    let (r, h, e) = (1.2_f64, 0.8_f64, 0.5_f64);
    close(
        element_to_coaxial_disk(r, h).unwrap(),
        r * r / (r * r + h * h),
        1e-14,
    );
    let a = h * h + e * e - r * r;
    let s = ((h * h + e * e + r * r).powi(2) - 4.0 * e * e * r * r).sqrt();
    close(
        element_to_parallel_disk_offset(r, h, e).unwrap(),
        (1.0 - a / s) / 2.0,
        1e-12,
    );
    close(element_to_sphere(1.0, 4.0).unwrap(), 1.0 / 16.0, 1e-14);
    // coaxial disks: (X - sqrt(X^2 - 4 (r2/r1)^2)) / 2
    let (r1, r2, hh) = (1.0_f64, 1.5_f64, 2.0_f64);
    let xx = 1.0 + (1.0 + (r2 / hh).powi(2)) / (r1 / hh).powi(2);
    close(
        coaxial_disks(r1, r2, hh).unwrap(),
        (xx - (xx * xx - 4.0 * (r2 / r1).powi(2)).sqrt()) / 2.0,
        1e-12,
    );
    // annulus: area-weighted difference of two disks
    let (ri, ro) = (0.5_f64, 1.0_f64);
    let want = (ro * ro * coaxial_disks(ro, r2, hh).unwrap()
        - ri * ri * coaxial_disks(ri, r2, hh).unwrap())
        / (ro * ro - ri * ri);
    close(
        annulus_to_coaxial_disk(ri, ro, r2, hh).unwrap(),
        want,
        1e-11,
    );
}

#[test]
fn cylinder_and_sphere_group() {
    let (r, h) = (1.0_f64, 2.5_f64);
    let x = r / h;
    let fee = 2.0 * x * x / ((1.0 + 2.0 * x * x) + (1.0 + 4.0 * x * x).sqrt());
    close(cylinder_end_to_end(r, h).unwrap(), fee, 1e-13);
    close(cylinder_end_to_side(r, h).unwrap(), 1.0 - fee, 1e-13);
    close(
        cylinder_side_to_end(r, h).unwrap(),
        x / 2.0 * (1.0 - fee),
        1e-13,
    );
    close(
        cylinder_side_to_self(r, h).unwrap(),
        1.0 - 2.0 * (x / 2.0 * (1.0 - fee)),
        1e-12,
    );
    close(
        sphere_to_coaxial_disk(1.0, 2.0).unwrap(),
        (1.0 - 2.0 / (5.0_f64).sqrt()) / 2.0,
        1e-13,
    );
    let (a, b, hh) = (1.0_f64, 2.0_f64, 1.5_f64);
    close(
        sphere_to_rectangle_corner(a, b, hh).unwrap(),
        (a * b / (hh * (a * a + b * b + hh * hh).sqrt())).atan() / (4.0 * PI),
        1e-13,
    );
}

#[test]
fn exchange_group() {
    let (e1, e2, a1, a2, f12) = (0.8_f64, 0.6_f64, 1.0_f64, 2.0_f64, 0.5_f64);
    close(
        two_surface_exchange(e1, e2, a1, a2, f12).unwrap(),
        1.0 / ((1.0 - e1) / e1 + 1.0 / f12 + (1.0 - e2) / e2 * a1 / a2),
        1e-14,
    );
    // reradiating: direct path in parallel with the two paths in series
    let par = a1 * f12 + 1.0 / (1.0 / (a1 * (1.0 - f12)) + 1.0 / (a2 - a1 * f12));
    let res = (1.0 - e1) / (e1 * a1) + 1.0 / par + (1.0 - e2) / (e2 * a2);
    close(
        reradiating_exchange(e1, e2, a1, a2, f12).unwrap(),
        1.0 / (a1 * res),
        1e-13,
    );
    close(
        shielded_plates_exchange(0.8_f64, 0.6, 0.1, 3).unwrap(),
        1.0 / (1.0 / 0.8 + 1.0 / 0.6 - 1.0 + 3.0 * (2.0 / 0.1 - 1.0)),
        1e-14,
    );
    // two-surface enclosure through the linear system
    let (f, area) = ([0.0, 1.0, a1 / a2, 1.0 - a1 / a2], [a1, a2]);
    let (mut work, mut q) = ([0.0_f64; 6], [0.0_f64; 2]);
    gray_enclosure_heat_flows(2, &f, &area, &[e1, e2], &[10.0, 4.0], &mut work, &mut q).unwrap();
    let want = 6.0 / ((1.0 - e1) / (e1 * a1) + 1.0 / (a1 * f12.max(1.0)) + (1.0 - e2) / (e2 * a2));
    close(q[0], want, 1e-11);
    close(q[0] + q[1], 0.0, 1e-9);
}
