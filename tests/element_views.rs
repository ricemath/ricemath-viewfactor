//! Tests of a differential element to a rectangle, a disk and a sphere: the replay of every
//! fixture row (routes O and X) and properties of the view factors (route P).

mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::element_views::{
    element_to_coaxial_disk, element_to_parallel_rectangle, element_to_perpendicular_rectangle,
    element_to_sphere,
};

#[test]
fn replay_f64() {
    {
        let r = common::replay::<f64, _>("element_to_parallel_rectangle", |a| {
            element_to_parallel_rectangle(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (65, 12, 0));
    }
    {
        let r = common::replay::<f64, _>("element_to_perpendicular_rectangle", |a| {
            element_to_perpendicular_rectangle(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (68, 12, 8));
    }
    {
        let r = common::replay::<f64, _>("element_to_coaxial_disk", |a| {
            element_to_coaxial_disk(a[0], a[1])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 8, 8));
    }
    {
        let r = common::replay::<f64, _>("element_to_sphere", |a| element_to_sphere(a[0], a[1]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (19, 10, 0));
    }
}

#[test]
fn replay_f32() {
    {
        let r = common::replay::<f32, _>("element_to_parallel_rectangle", |a| {
            element_to_parallel_rectangle(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (65, 12, 0));
    }
    {
        let r = common::replay::<f32, _>("element_to_perpendicular_rectangle", |a| {
            element_to_perpendicular_rectangle(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (68, 12, 0));
    }
    {
        let r = common::replay::<f32, _>("element_to_coaxial_disk", |a| {
            element_to_coaxial_disk(a[0], a[1])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 8, 0));
    }
    {
        let r = common::replay::<f32, _>("element_to_sphere", |a| element_to_sphere(a[0], a[1]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (19, 10, 0));
    }
}

/// Route P: four parallel rectangles around the foot of the normal cover the infinite plane.
#[test]
fn four_large_parallel_rectangles_sum_to_one() {
    let f = element_to_parallel_rectangle(1e8_f64, 1e8, 1.0).unwrap();
    assert!((4.0 * f - 1.0).abs() <= 1e-7, "{f}");
}

/// Route P: a disk whose radius is huge next to the distance fills the half-space.
#[test]
fn large_coaxial_disk_tends_to_one() {
    let f = element_to_coaxial_disk(1e8_f64, 1.0).unwrap();
    assert!((f - 1.0).abs() <= 1e-15, "{f}");
}

/// Route P: a large perpendicular rectangle on both sides of the element fills a quarter
/// of each side, so twice the one-sided factor is 1/2.
#[test]
fn large_perpendicular_rectangle_near_the_element() {
    let f = element_to_perpendicular_rectangle(1e8_f64, 1e8, 1e-8).unwrap();
    assert!((2.0 * f - 0.5).abs() <= 1e-7, "{f}");
}

/// Route P: a low perpendicular rectangle matches the two-term leading order in `b`.
#[test]
fn low_perpendicular_rectangle_matches_the_leading_term() {
    let b = 1e-8_f64;
    let half_b2 = (b * b) / 2.0;
    for x in [0.5_f64, 1.0, 4.0] {
        let lead = half_b2 * (x.atan() + x / (1.0 + x * x)) / (2.0 * core::f64::consts::PI);
        let f = element_to_perpendicular_rectangle(x, b, 1.0).unwrap();
        assert!(
            (f - lead).abs() <= 1e-7 * lead.abs(),
            "x={x}: f={f} lead={lead}"
        );
    }
}

fn f32_near_f64(got: f32, reference: f64) {
    assert!(
        (f64::from(got) - reference).abs() <= 32.0 * f64::from(f32::EPSILON) * reference.abs(),
        "{got} {reference}"
    );
}

/// Route P: the f32 values agree with the f64 values, two points for each function.
#[test]
fn f32_agrees_with_f64() {
    for (a, b, c) in [(1.0_f32, 2.0, 3.0), (0.5, 4.0, 1.0)] {
        let (a64, b64, c64) = (f64::from(a), f64::from(b), f64::from(c));
        f32_near_f64(
            element_to_parallel_rectangle(a, b, c).unwrap(),
            element_to_parallel_rectangle(a64, b64, c64).unwrap(),
        );
        f32_near_f64(
            element_to_perpendicular_rectangle(a, b, c).unwrap(),
            element_to_perpendicular_rectangle(a64, b64, c64).unwrap(),
        );
    }
    for (r, h) in [(1.0_f32, 2.0), (3.0, 1.0)] {
        let (r64, h64) = (f64::from(r), f64::from(h));
        f32_near_f64(
            element_to_coaxial_disk(r, h).unwrap(),
            element_to_coaxial_disk(r64, h64).unwrap(),
        );
    }
    for (r, d) in [(1.0_f32, 2.0), (0.5, 4.0)] {
        let (r64, d64) = (f64::from(r), f64::from(d));
        f32_near_f64(
            element_to_sphere(r, d).unwrap(),
            element_to_sphere(r64, d64).unwrap(),
        );
    }
}

/// A center distance that is not greater than the radius names the argument `d`.
#[test]
fn sphere_requires_the_center_beyond_the_surface() {
    assert!(matches!(
        element_to_sphere(2.0_f64, 1.0),
        Err(Error::InvalidInput { name: "d", .. })
    ));
}
