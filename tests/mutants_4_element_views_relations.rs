//! Boundary tests at the 17 places of mutation list 4.
//!
//! Each test puts an input exactly on the compared limit (equal values, a zero radius, a unit
//! view factor) and checks the result against exact mathematics. The mutants at these places are
//! equivalent (see `docs/mutants/4-element-views-relations.md`); these tests pin the boundary
//! behaviour so that a future change of the code at these places is seen.

use ricemath_viewfactor::disk_pairs::{annulus_to_coaxial_disk, disk_to_coaxial_annulus};
use ricemath_viewfactor::element_views::{
    element_to_parallel_annulus_offset, element_to_parallel_disk_offset,
    element_to_parallel_rectangle_offset, element_to_perpendicular_rectangle_offset,
};
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset};
use ricemath_viewfactor::relations::{gray_enclosure_heat_flows, reradiating_exchange};
use ricemath_viewfactor::sphere_views::{sphere_to_coaxial_annulus, sphere_to_triangle};
use ricemath_viewfactor::{element_to_parallel_rectangle, perpendicular_rectangles};

fn close(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "got {got:e}, want {want:e}");
}

/// Exact element-to-offset-disk factor: (1 - (h²+e²-r²)/sqrt((h²+e²+r²)² - 4e²r²))/2.
fn disk_offset_exact(r: f64, h: f64, e: f64) -> f64 {
    let q = h * h + e * e;
    0.5 * (1.0 - (q - r * r) / ((q + r * r).powi(2) - 4.0 * e * e * r * r).sqrt())
}

#[test]
fn zero_inner_radius_gives_the_full_disk() {
    // Disk r1 = 1 to disk r = 1 at h = 1: F = (3 - sqrt 5)/2.
    let full = (3.0 - 5.0_f64.sqrt()) / 2.0;
    close(
        disk_to_coaxial_annulus(1.0_f64, 0.0, 1.0, 1.0).unwrap(),
        full,
        1e-15,
    );
    close(
        annulus_to_coaxial_disk(0.0_f64, 1.0, 1.0, 1.0).unwrap(),
        full,
        1e-15,
    );
    assert!(disk_to_coaxial_annulus(1.0_f64, 0.0, 1.0, 1.0).unwrap() > 0.0);
}

#[test]
fn signed_corners_keep_their_signs() {
    // A rectangle centred on the element is four equal corner rectangles.
    let quarter = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
    close(
        element_to_parallel_rectangle_offset(-1.0_f64, 1.0, -1.0, 1.0, 1.0).unwrap(),
        4.0 * quarter,
        1e-15,
    );
    // A rectangle on the far side of one corner: the signed corners cancel to one corner.
    close(
        element_to_parallel_rectangle_offset(-1.0_f64, 0.0, -1.0, 0.0, 1.0).unwrap(),
        quarter,
        1e-15,
    );
    let side = element_to_perpendicular_rectangle_offset(1.0_f64, -1.0, 1.0, 0.0, 1.0).unwrap();
    let half = element_to_perpendicular_rectangle_offset(1.0_f64, 0.0, 1.0, 0.0, 1.0).unwrap();
    close(side, 2.0 * half, 1e-15);
}

#[test]
fn equal_radius_height_and_offset() {
    // r = h = e = 1: F = (5 - sqrt 5)/10.
    let want = (5.0 - 5.0_f64.sqrt()) / 10.0;
    close(
        element_to_parallel_disk_offset(1.0_f64, 1.0, 1.0).unwrap(),
        want,
        1e-15,
    );
    close(disk_offset_exact(1.0, 1.0, 1.0), want, 1e-15);
    // r = h > e and r = e > h.
    close(
        element_to_parallel_disk_offset(1.0_f64, 1.0, 0.5).unwrap(),
        disk_offset_exact(1.0, 1.0, 0.5),
        1e-15,
    );
    close(
        element_to_parallel_disk_offset(1.0_f64, 0.5, 1.0).unwrap(),
        disk_offset_exact(1.0, 0.5, 1.0),
        1e-15,
    );
    // Annulus with r_outer = h = e: difference of two disk factors.
    let ring = disk_offset_exact(1.0, 1.0, 1.0) - disk_offset_exact(0.5, 1.0, 1.0);
    close(
        element_to_parallel_annulus_offset(0.5_f64, 1.0, 1.0, 1.0).unwrap(),
        ring,
        1e-15,
    );
    let ring = disk_offset_exact(1.0, 1.0, 0.5) - disk_offset_exact(0.5, 1.0, 0.5);
    close(
        element_to_parallel_annulus_offset(0.5_f64, 1.0, 1.0, 0.5).unwrap(),
        ring,
        1e-15,
    );
}

#[test]
fn equal_rectangle_extents() {
    let r = Rect {
        x0: 0.0_f64,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let shared = perpendicular_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    close(
        perpendicular_rectangles_offset(r, r).unwrap(),
        shared,
        1e-14,
    );
}

#[test]
fn reradiating_exchange_at_unit_view_factor() {
    // f12 = 1: no path through the third surface; F = 1/((1-e1)/e1 + 1 + (1-e2)/e2 * a1/a2).
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 1.0, 1.0), Ok(1.0));
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 2.0, 1.0), Ok(1.0));
    close(
        reradiating_exchange(0.5_f64, 0.5, 1.0, 1.0, 1.0).unwrap(),
        1.0 / 3.0,
        1e-15,
    );
    // F21 = 1 exactly while F12 < 1: right term is zero.
    close(
        reradiating_exchange(1.0_f64, 1.0, 2.0, 1.0, 0.5).unwrap(),
        0.5,
        1e-15,
    );
}

#[test]
fn two_plate_enclosure_heat_flows() {
    // Two facing plates, e = 1/2, eb = (1, 0): q = ±1/(1/e1 + 1/e2 - 1) = ±1/3.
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
fn sphere_ties_at_the_limit() {
    // h = r_outer = 1, no hole: F = (1 - 1/sqrt 2)/2.
    close(
        sphere_to_coaxial_annulus(0.0_f64, 1.0, 1.0).unwrap(),
        0.5 * (1.0 - 0.5_f64.sqrt()),
        1e-15,
    );
    // Octant triangle (vertex components tie at 0): one eighth of the sphere.
    close(
        sphere_to_triangle([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap(),
        0.125,
        1e-15,
    );
    // Scaled vertices on the axes: the same octant.
    close(
        sphere_to_triangle([2.0_f64, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 1.0]).unwrap(),
        0.125,
        1e-15,
    );
}
