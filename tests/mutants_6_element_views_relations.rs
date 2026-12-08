//! Boundary tests at the 17 places of mutation list 6.
//!
//! The mutants at these places are equivalent (see `docs/mutants/6-element-views-relations.md`).
//! Each test puts the inputs exactly on a compared limit (equal lengths, a zero radius, a
//! reciprocity product of exactly 1, a tie in a vertex scale) and checks the result against exact
//! mathematics or a symmetry, so that a later change at these places that is not equivalent is seen.

use ricemath_viewfactor::disk_pairs::{annulus_to_coaxial_disk, disk_to_coaxial_annulus};
use ricemath_viewfactor::element_views::{
    element_to_parallel_annulus_offset, element_to_parallel_disk_offset,
    element_to_parallel_rectangle_offset,
};
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset};
use ricemath_viewfactor::relations::{gray_enclosure_heat_flows, reradiating_exchange};
use ricemath_viewfactor::sphere_views::{sphere_to_coaxial_annulus, sphere_to_triangle};
use ricemath_viewfactor::{element_to_parallel_rectangle, perpendicular_rectangles};

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got:e}, want {want:e}");
}

#[test]
fn zero_inner_radius_gives_the_full_disk_factor() {
    // Coaxial disks r1 = r2 = h: F = (3 - sqrt 5)/2 (exact form in the disk_pairs docs).
    let full = (3.0 - 5.0_f64.sqrt()) / 2.0;
    let f = disk_to_coaxial_annulus(2.0_f64, 0.0, 2.0, 2.0).unwrap();
    close(f, full, 1e-15);
    assert!(f.is_sign_positive());
    let g = annulus_to_coaxial_disk(0.0_f64, 2.0, 2.0, 2.0).unwrap();
    close(g, full, 1e-15);
}

#[test]
fn mirrored_offset_rectangles_have_equal_factors() {
    // Signed corners: mirror images in x, in y and in both give the same factor.
    let base = element_to_parallel_rectangle_offset(0.5_f64, 2.0, 0.25, 1.5, 1.0).unwrap();
    for (x0, x1, y0, y1) in [
        (-2.0, -0.5, 0.25, 1.5),
        (0.5, 2.0, -1.5, -0.25),
        (-2.0, -0.5, -1.5, -0.25),
    ] {
        let m = element_to_parallel_rectangle_offset(x0, x1, y0, y1, 1.0_f64).unwrap();
        close(m, base, 1e-15);
    }
    // A rectangle that straddles the y axis is the sum of its two corner halves.
    let half = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
    let both = element_to_parallel_rectangle_offset(-1.0_f64, 1.0, 0.0, 1.0, 1.0).unwrap();
    close(both, 2.0 * half, 1e-15);
}

#[test]
fn disk_offset_at_equal_height_and_offset() {
    // h == e == r: q = 2, a = 1, s = sqrt(1 * 5); F = (1 - (q-r²)/sqrt((q+r²)² - 4e²r²))/2.
    let want = 0.5 * (1.0 - 1.0 / 5.0_f64.sqrt());
    close(
        element_to_parallel_disk_offset(1.0_f64, 1.0, 1.0).unwrap(),
        want,
        1e-15,
    );
    // Scaling all lengths by 3 (ties in every scale comparison) keeps the factor.
    close(
        element_to_parallel_disk_offset(3.0_f64, 3.0, 3.0).unwrap(),
        want,
        1e-15,
    );
    // r == h with e = 0: F = r²/(h²+r²) = 1/2.
    close(
        element_to_parallel_disk_offset(2.0_f64, 2.0, 0.0).unwrap(),
        0.5,
        1e-15,
    );
}

#[test]
fn annulus_offset_at_equal_outer_radius_height_and_offset() {
    // The annulus factor is the outer disk minus the inner disk.
    for (ri, ro, h, e) in [
        (0.5_f64, 1.0, 1.0, 1.0),
        (1.0, 2.0, 2.0, 0.0),
        (1.0, 2.0, 2.0, 2.0),
    ] {
        let want = element_to_parallel_disk_offset(ro, h, e).unwrap()
            - element_to_parallel_disk_offset(ri, h, e).unwrap();
        close(
            element_to_parallel_annulus_offset(ri, ro, h, e).unwrap(),
            want,
            1e-14,
        );
    }
}

#[test]
fn offset_perpendicular_rectangles_with_equal_extents() {
    // Shared edge, equal x extents and equal y extents: same as perpendicular_rectangles.
    let r = Rect {
        x0: 0.0_f64,
        x1: 2.0,
        y0: 0.0,
        y1: 2.0,
    };
    let want = perpendicular_rectangles(2.0_f64, 2.0, 2.0).unwrap();
    close(perpendicular_rectangles_offset(r, r).unwrap(), want, 1e-14);
}

#[test]
fn reradiating_exchange_at_unit_reciprocity_products() {
    // f12 * a1/a2 == 1 with f12 < 1: right == 0, space == f12 == 0.5, black surfaces.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 2.0, 1.0, 0.5), Ok(0.5));
    // f12 == 1 with a1 < a2: left == 0, space == 1.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 2.0, 1.0), Ok(1.0));
    // f12 == 1 and a1 == a2: left == right == 0, space == 1.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 1.0, 1.0), Ok(1.0));
    // Gray parallel plates: 1/(1/e1 + 1/e2 - 1) = 1/3 for e1 = e2 = 1/2.
    close(
        reradiating_exchange(0.5_f64, 0.5, 1.0, 1.0, 1.0).unwrap(),
        1.0 / 3.0,
        1e-15,
    );
}

#[test]
fn two_gray_plates_heat_flows() {
    // Infinite parallel plates, e = 1/2, eb = (1, 0): q = ±1/(1/e1 + 1/e2 - 1) = ±1/3.
    let mut work = [0.0_f64; 6];
    let mut q = [0.0_f64; 2];
    gray_enclosure_heat_flows(
        2,
        &[0.0, 1.0, 1.0, 0.0],
        &[1.0, 1.0],
        &[0.5, 0.5],
        &[1.0, 0.0],
        &mut work,
        &mut q,
    )
    .unwrap();
    close(q[0], 1.0 / 3.0, 1e-15);
    close(q[1], -1.0 / 3.0, 1e-15);
}

#[test]
fn sphere_annulus_and_triangle_at_scale_ties() {
    // Sphere to coaxial disk: F = (1 - h/sqrt(h²+r²))/2; with r_inner = 0 and h == r_outer.
    let want = 0.5 * (1.0 - 1.0 / 2.0_f64.sqrt());
    close(
        sphere_to_coaxial_annulus(0.0_f64, 3.0, 3.0).unwrap(),
        want,
        1e-15,
    );
    // The octant triangle covers 1/8 of the sphere, for any scale and sign of the axes.
    for s in [1.0_f64, -3.0, 0.5] {
        let f = sphere_to_triangle([s, 0.0, 0.0], [0.0, s, 0.0], [0.0, 0.0, s]).unwrap();
        close(f, 0.125, 1e-15);
    }
}
