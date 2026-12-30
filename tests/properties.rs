//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_viewfactor::cones::{cone_lateral_to_base, cone_lateral_to_lateral};
use ricemath_viewfactor::cylinder_enclosure::{
    coaxial_cylinders_inner_to_outer, coaxial_cylinders_outer_to_inner,
};
use ricemath_viewfactor::disk_pairs::annulus_to_coaxial_disk;
use ricemath_viewfactor::element_views::element_to_coaxial_disk;
use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset};
use ricemath_viewfactor::polygon::{PolygonOptions, polygon_view_factor};
use ricemath_viewfactor::relations::{reciprocity, shielded_plates_exchange, two_surface_exchange};
use ricemath_viewfactor::sphere_views::sphere_to_coaxial_disk;
use ricemath_viewfactor::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn cone_factors_sum_to_one() {
    law(1, [(0.01, 1.55)], |[alpha]| {
        let a = cone_lateral_to_base(alpha).unwrap();
        let b = cone_lateral_to_lateral(alpha).unwrap();
        close("sum", a + b, 1.0, 1e-14);
    });
}

#[test]
fn cylinder_end_factors_sum_to_one() {
    law(2, [(0.1, 10.0), (0.1, 10.0)], |[r, h]| {
        let end = cylinder_end_to_end(r, h).unwrap();
        let side = cylinder_end_to_side(r, h).unwrap();
        close("sum", end + side, 1.0, 1e-12);
    });
}

#[test]
fn coaxial_cylinders_obey_reciprocity() {
    law(3, [(0.1, 2.0), (2.1, 5.0), (0.1, 10.0)], |[ri, ro, l]| {
        let outer = coaxial_cylinders_outer_to_inner(ri, ro, l).unwrap();
        let inner = coaxial_cylinders_inner_to_outer(ri, ro, l).unwrap();
        // A_i F_io = A_o F_oi with A = 2 pi r l.
        close("reciprocity", ri * inner, ro * outer, 1e-10);
    });
}

#[test]
fn disk_factors_obey_reciprocity_and_scale_law() {
    law(4, [(0.1, 3.0), (0.1, 3.0), (0.1, 5.0)], |[r1, r2, h]| {
        let a = coaxial_disks(r1, r2, h).unwrap();
        let b = coaxial_disks(r2, r1, h).unwrap();
        close("reciprocity", r1 * r1 * a, r2 * r2 * b, 1e-10);
        let k = 7.0;
        close(
            "scale",
            coaxial_disks(k * r1, k * r2, k * h).unwrap(),
            a,
            1e-11,
        );
    });
}

#[test]
fn an_annulus_with_no_hole_is_a_disk() {
    law(5, [(0.5, 3.0), (0.5, 3.0), (0.1, 5.0)], |[ro, r2, h]| {
        let annulus = annulus_to_coaxial_disk(0.0, ro, r2, h).unwrap();
        let disk = coaxial_disks(ro, r2, h).unwrap();
        close("annulus", annulus, disk, 1e-10);
    });
}

#[test]
fn element_factor_falls_with_distance() {
    law(6, [(0.1, 3.0), (0.1, 5.0), (1.01, 3.0)], |[r, h, k]| {
        let near = element_to_coaxial_disk(r, h).unwrap();
        let far = element_to_coaxial_disk(r, h * k).unwrap();
        assert!(far < near, "order: {far:e} not below {near:e}");
    });
}

#[test]
fn rectangle_factors_obey_reciprocity_and_scale_law() {
    law(
        7,
        [(0.2, 2.0), (0.2, 2.0), (0.2, 2.0), (0.2, 2.0), (0.2, 3.0)],
        |[a, b, c, d, z]| {
            let r1 = Rect {
                x0: 0.0,
                x1: a,
                y0: 0.0,
                y1: b,
            };
            let r2 = Rect {
                x0: 0.0,
                x1: c,
                y0: 0.0,
                y1: d,
            };
            let f12 = parallel_rectangles_offset(r1, r2, z).unwrap();
            let f21 = parallel_rectangles_offset(r2, r1, z).unwrap();
            close("reciprocity", a * b * f12, c * d * f21, 1e-8);
            let k = 3.0;
            let s1 = Rect {
                x0: 0.0,
                x1: k * a,
                y0: 0.0,
                y1: k * b,
            };
            let s2 = Rect {
                x0: 0.0,
                x1: k * c,
                y0: 0.0,
                y1: k * d,
            };
            close(
                "scale",
                parallel_rectangles_offset(s1, s2, k * z).unwrap(),
                f12,
                1e-8,
            );
        },
    );
}

#[test]
fn parallel_squares_are_symmetric() {
    law(8, [(0.2, 3.0), (0.2, 3.0), (0.2, 3.0)], |[a, b, c]| {
        let f = parallel_rectangles(a, b, c).unwrap();
        let g = parallel_rectangles(b, a, c).unwrap();
        close("symmetry", f, g, 1e-12);
        assert!((0.0..=1.0).contains(&f), "range: {f}");
    });
}

#[test]
fn reciprocity_is_its_own_inverse() {
    law(9, [(0.0, 1.0), (0.1, 5.0), (5.1, 10.0)], |[f, a1, a2]| {
        let back = reciprocity(reciprocity(f, a1, a2).unwrap(), a2, a1).unwrap();
        close("round trip", back, f, 1e-14);
    });
}

#[test]
fn exchange_identities_and_order() {
    law(10, [(0.1, 1.0), (0.1, 1.0), (0.1, 1.0)], |[e1, e2, es]| {
        let direct = shielded_plates_exchange(e1, e2, es, 0).unwrap();
        close(
            "no shield",
            direct,
            1.0 / (1.0 / e1 + 1.0 / e2 - 1.0),
            1e-13,
        );
        let shielded = shielded_plates_exchange(e1, e2, es, 3).unwrap();
        assert!(shielded < direct, "a shield must lower the exchange");
        let plates = two_surface_exchange(e1, e2, 1.0, 1.0, 1.0).unwrap();
        close("two plates", plates, direct, 1e-13);
    });
}

#[test]
fn sphere_factors_have_closed_forms_and_order() {
    law(11, [(0.1, 3.0), (3.1, 6.0)], |[r, big]| {
        close(
            "concentric",
            concentric_spheres(r, big).unwrap(),
            (r / big).powi(2),
            1e-14,
        );
        let near = sphere_to_coaxial_disk(r, big).unwrap();
        let far = sphere_to_coaxial_disk(r, big * 2.0).unwrap();
        assert!(far < near, "order: {far:e} not below {near:e}");
    });
}

#[test]
fn strip_factors_agree_and_scale() {
    law(12, [(0.2, 3.0), (0.2, 3.0)], |[w, h]| {
        let f = parallel_strips(w, h).unwrap();
        close(
            "same strips",
            parallel_strips_offset(w, w, 0.0, h).unwrap(),
            f,
            1e-10,
        );
        close(
            "scale",
            parallel_strips(5.0 * w, 5.0 * h).unwrap(),
            f,
            1e-12,
        );
    });
}

#[test]
fn tube_factors_have_closed_forms_and_order() {
    law(13, [(0.1, 3.0), (3.1, 6.0), (1.1, 3.0)], |[a, b, k]| {
        close(
            "concentric",
            concentric_cylinders(a, b).unwrap(),
            a / b,
            1e-14,
        );
        let near = plane_to_tube_row(a, 2.0 * a * k).unwrap();
        let far = plane_to_tube_row(a, 2.0 * a * k * 2.0).unwrap();
        assert!(far < near, "order: {far:e} not below {near:e}");
        close(
            "scale",
            parallel_cylinders(3.0 * a, 3.0 * a * (1.0 + k)).unwrap(),
            parallel_cylinders(a, a * (1.0 + k)).unwrap(),
            1e-12,
        );
    });
}

#[test]
fn batch_agrees_with_the_scalar_function() {
    let mut random = Random(14);
    let inner: Vec<f64> = (0..64).map(|_| random.number(0.1, 3.0)).collect();
    let outer: Vec<f64> = (0..64).map(|_| random.number(3.1, 6.0)).collect();
    let mut out = vec![Ok(0.0); 64];
    concentric_spheres_batch(&inner, &outer, &mut out).unwrap();
    for ((a, b), got) in inner.iter().zip(&outer).zip(&out) {
        close(
            "batch",
            *got.as_ref().unwrap(),
            concentric_spheres(*a, *b).unwrap(),
            1e-15,
        );
    }
}

#[test]
fn polygon_factor_scales_and_obeys_reciprocity() {
    let mut random = Random(15);
    let options = PolygonOptions::default();
    for _ in 0..40 {
        let (x, y, z) = (
            random.number(0.5, 2.0),
            random.number(0.5, 2.0),
            random.number(0.5, 3.0),
        );
        let a = [[0.0, 0.0, 0.0], [x, 0.0, 0.0], [0.0, y, 0.0]];
        let b = [[0.0, 0.0, z], [1.0, 0.0, z], [0.0, 1.0, z]];
        let mut work = [[0.0; 3]; 8];
        let r = polygon_view_factor(&a, &b, &mut work, &options).unwrap();
        close("reciprocity", r.f_ab * r.area_a, r.f_ba * r.area_b, 1e-12);
        let big = |p: [[f64; 3]; 3]| p.map(|q| q.map(|v| 4.0 * v));
        let s = polygon_view_factor(&big(a), &big(b), &mut work, &options).unwrap();
        close("scale", s.f_ab, r.f_ab, 1e-8);
    }
}
