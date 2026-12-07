//! Boundary tests at the 17 places of mutation list 5.
//!
//! The mutants at these places are equivalent (see `docs/mutants/5-element-views-relations.md`).
//! These tests put the inputs exactly on each compared limit (equal lengths, a zero radius, a
//! unit view factor, a single surface) and compare the result with exact mathematics or with a
//! symmetry of the geometry, so that a later change of the code at these places is seen.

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

/// Closed form of the element-to-offset-disk factor:
/// (1 - (h²+e²-r²)/sqrt((h²+e²+r²)² - 4e²r²))/2.
fn disk_offset_closed_form(r: f64, h: f64, e: f64) -> f64 {
    let q = h * h + e * e;
    0.5 * (1.0 - (q - r * r) / ((q + r * r).powi(2) - 4.0 * e * e * r * r).sqrt())
}

#[test]
fn zero_hole_and_zero_source_hole_match_disk_to_disk() {
    // Equal coaxial disks r = h = 1: F = (3 - sqrt 5)/2; reciprocity gives the same both ways.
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
    // A zero inner radius gives a value with a positive sign bit and no NaN.
    let f32_full = disk_to_coaxial_annulus(2.0_f32, 0.0, 3.0, 0.5).unwrap();
    assert!(f32_full.is_finite() && f32_full > 0.0);
    let f32_back = annulus_to_coaxial_disk(0.0_f32, 3.0, 2.0, 0.5).unwrap();
    assert!(f32_back.is_finite() && f32_back > 0.0);
}

#[test]
fn signed_corners_keep_the_symmetry_of_the_rectangle() {
    // A square centred on the element is four equal corner rectangles.
    let quarter = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
    let centred = element_to_parallel_rectangle_offset(-1.0_f64, 1.0, -1.0, 1.0, 1.0).unwrap();
    close(centred, 4.0 * quarter, 1e-15);
    // Mirror images in x and y have the same view factor.
    let pos = element_to_parallel_rectangle_offset(1.0_f64, 2.0, 1.0, 3.0, 1.5).unwrap();
    let neg = element_to_parallel_rectangle_offset(-2.0_f64, -1.0, -3.0, -1.0, 1.5).unwrap();
    close(neg, pos, 1e-15);
    let pos = element_to_perpendicular_rectangle_offset(1.0_f64, 1.0, 2.0, 0.5, 1.0).unwrap();
    let neg = element_to_perpendicular_rectangle_offset(1.0_f64, -2.0, -1.0, 0.5, 1.0).unwrap();
    close(neg, pos, 1e-15);
}

#[test]
fn disk_offset_with_equal_lengths() {
    // r = h = e: both branches of offset_parts and both scale choices meet here.
    close(
        element_to_parallel_disk_offset(1.0_f64, 1.0, 1.0).unwrap(),
        (1.0 - 1.0 / 5.0_f64.sqrt()) / 2.0,
        1e-15,
    );
    for (r, h, e) in [(2.0, 2.0, 0.5), (0.5, 2.0, 2.0), (3.0, 1.0, 3.0)] {
        close(
            element_to_parallel_disk_offset(r, h, e).unwrap(),
            disk_offset_closed_form(r, h, e),
            1e-14,
        );
    }
}

#[test]
fn annulus_offset_with_equal_lengths() {
    for (ri, ro, h, e) in [
        (0.5, 1.0, 1.0, 1.0),
        (0.5, 2.0, 2.0, 0.0),
        (1.0, 2.0, 1.0, 2.0),
    ] {
        let want = disk_offset_closed_form(ro, h, e) - disk_offset_closed_form(ri, h, e);
        close(
            element_to_parallel_annulus_offset(ri, ro, h, e).unwrap(),
            want,
            1e-14,
        );
    }
}

#[test]
fn perpendicular_offset_with_equal_extents() {
    // Equal x1 for both rectangles and the y extent equal to that scale.
    let r = Rect {
        x0: 0.0_f64,
        x1: 2.0,
        y0: 0.0,
        y1: 2.0,
    };
    close(
        perpendicular_rectangles_offset(r, r).unwrap(),
        perpendicular_rectangles(2.0, 2.0, 2.0).unwrap(),
        1e-15,
    );
}

#[test]
fn reradiating_exchange_at_unit_view_factor() {
    // f12 = 1, equal areas: left = right = 0, black surfaces: F = 1.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 1.0, 1.0), Ok(1.0));
    // f12 = 1, a2 = 2 a1: left = 0, right = 1/2.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 2.0, 1.0), Ok(1.0));
    // a1 = 2 a2, f12 = 1/2: F21 = 1, so right = 0 and left = 1/2.
    assert_eq!(reradiating_exchange(1.0_f64, 1.0, 2.0, 1.0, 0.5), Ok(0.5));
}

#[test]
fn single_surface_enclosure_has_no_net_flow() {
    // One surface that sees only itself: radiosity equals eb, net flow is exactly 0.
    let mut work = [0.0_f64; 2];
    let mut q = [f64::NAN; 1];
    gray_enclosure_heat_flows(1, &[1.0], &[2.0], &[0.5], &[3.0], &mut work, &mut q).unwrap();
    assert_eq!(q[0].to_bits(), 0.0_f64.to_bits());
}

#[test]
fn sphere_views_with_equal_lengths() {
    // Sphere to a coaxial disk of radius h: (1 - 1/sqrt 2)/2.
    close(
        sphere_to_coaxial_annulus(0.0_f64, 1.0, 1.0).unwrap(),
        (1.0 - 0.5_f64.sqrt()) / 2.0,
        1e-15,
    );
    // The octant triangle subtends 1/8 of the sphere, also with a vertex of equal coordinates.
    close(
        sphere_to_triangle([1.0_f64, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap(),
        0.125,
        1e-15,
    );
    let f = sphere_to_triangle([2.0_f64, 2.0, 2.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    let g = sphere_to_triangle([1.0_f64, 1.0, 1.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    close(f, g, 1e-15);
}
