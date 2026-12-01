//! Tests of the infinitely long strips: the replay of every fixture row (routes O and X)
//! and properties of the view factors (route P).

mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::strips_2d::{
    crossed_strings, parallel_strips, parallel_strips_offset, strips_common_edge,
};

#[test]
fn replay_f64() {
    {
        let r = common::replay::<f64, _>("crossed_strings", |a| crossed_strings(a[0], a[1], a[2]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 14, 0));
    }
    {
        let r = common::replay::<f64, _>("parallel_strips", |a| parallel_strips(a[0], a[1]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 8, 8));
    }
    {
        let r = common::replay::<f64, _>("strips_common_edge", |a| {
            strips_common_edge(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (61, 12, 0));
    }
    {
        let r = common::replay::<f64, _>("parallel_strips_offset", |a| {
            parallel_strips_offset(a[0], a[1], a[2], a[3])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (127, 15, 0));
    }
}

#[test]
fn replay_f32() {
    {
        let r = common::replay::<f32, _>("crossed_strings", |a| crossed_strings(a[0], a[1], a[2]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 14, 0));
    }
    {
        let r = common::replay::<f32, _>("parallel_strips", |a| parallel_strips(a[0], a[1]));
        assert_eq!((r.rows, r.error_rows, r.x_rows), (21, 8, 0));
    }
    {
        let r = common::replay::<f32, _>("strips_common_edge", |a| {
            strips_common_edge(a[0], a[1], a[2])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (61, 12, 0));
    }
    {
        let r = common::replay::<f32, _>("parallel_strips_offset", |a| {
            parallel_strips_offset(a[0], a[1], a[2], a[3])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), (127, 15, 0));
    }
}

/// Route P: an offset of 0 and equal widths is the opposed-strip view factor.
#[test]
fn offset_zero_matches_parallel_strips() {
    for (w, h) in [(1.0_f64, 1.0), (2.0, 0.5), (0.25, 3.0)] {
        let offset = parallel_strips_offset(w, w, 0.0, h).unwrap();
        let direct = parallel_strips(w, h).unwrap();
        assert!(
            (offset - direct).abs() <= 1e-14,
            "w={w} h={h}: offset={offset} direct={direct}"
        );
    }
}

/// Route P: `w1 F(w1, w2, s, h) = w2 F(w2, w1, -s, h)`.
#[test]
fn offset_strips_obey_reciprocity() {
    for (w1, w2, s, h) in [
        (1.0_f64, 2.0, 0.5, 1.0),
        (2.0, 0.75, -0.4, 1.5),
        (1.2, 1.2, 0.0, 0.8),
    ] {
        let f12 = parallel_strips_offset(w1, w2, s, h).unwrap();
        let f21 = parallel_strips_offset(w2, w1, -s, h).unwrap();
        assert!(
            (w1 * f12 - w2 * f21).abs() <= 1e-13,
            "({w1}, {w2}, {s}, {h}): {f12} {f21}"
        );
    }
}

/// Route P: a right angle is the two-dimensional perpendicular form.
#[test]
fn common_edge_at_right_angle_matches_perpendicular() {
    let right = core::f64::consts::PI / 2.0;
    for (w, h) in [(1.0_f64, 1.0), (2.0, 1.0), (1.0, 3.0)] {
        let f = strips_common_edge(w, h, right).unwrap();
        let expect = (w + h - w.hypot(h)) / (2.0 * w);
        assert!(
            (f - expect).abs() <= 1e-14 * expect.abs(),
            "w={w} h={h}: f={f} expect={expect}"
        );
    }
}

/// Route P: the common-edge view factor falls as the angle rises.
#[test]
fn common_edge_falls_as_the_angle_rises() {
    for (w1, w2) in [(1.0_f64, 1.0), (2.0, 0.5)] {
        let narrow = strips_common_edge(w1, w2, 0.5).unwrap();
        let mid = strips_common_edge(w1, w2, 1.5).unwrap();
        let wide = strips_common_edge(w1, w2, 2.5).unwrap();
        assert!(
            narrow > mid && mid > wide,
            "({w1}, {w2}): {narrow} {mid} {wide}"
        );
    }
}

/// `|got - reference| <= 32 * f32::EPSILON * scale` (the fixture scale of a difference).
fn f32_near(got: f32, reference: f64, scale: f64) {
    let tol = 32.0 * f64::from(f32::EPSILON) * scale;
    assert!(
        (f64::from(got) - reference).abs() <= tol,
        "{got} {reference} scale {scale} tol {tol}"
    );
}

/// Sum of the crossed-strings lengths over `2 w1` (the fixture scale).
fn crossed_scale(crossed: f64, uncrossed: f64, w1: f64) -> f64 {
    (crossed + uncrossed) / (2.0 * w1)
}

/// Sum of the four offset-strip strings over `2 w1` (the fixture scale).
fn offset_scale(w1: f64, w2: f64, s: f64, h: f64) -> f64 {
    let lengths = (s + w2).hypot(h) + (s - w1).hypot(h) + s.hypot(h) + ((s + w2) - w1).hypot(h);
    lengths / (2.0 * w1)
}

/// Route P: f32 agrees with f64, two points per function.
///
/// The bound uses `|F|` for the direct forms and the string lengths over `2 w1` for the
/// two differences, which is the fixture scale.
#[test]
fn f32_agrees_with_f64() {
    for (crossed, uncrossed, w1) in [(2.0_f32, 1.0, 1.0), (4.0, 2.5, 1.5)] {
        let (c64, u64, w64) = (f64::from(crossed), f64::from(uncrossed), f64::from(w1));
        f32_near(
            crossed_strings(crossed, uncrossed, w1).unwrap(),
            crossed_strings(c64, u64, w64).unwrap(),
            crossed_scale(c64, u64, w64),
        );
    }
    for (w, h) in [(1.0_f32, 1.0), (2.5, 0.75)] {
        let (w64, h64) = (f64::from(w), f64::from(h));
        let reference = parallel_strips(w64, h64).unwrap();
        f32_near(parallel_strips(w, h).unwrap(), reference, reference.abs());
    }
    for (w1, w2, angle) in [(1.0_f32, 1.0, 1.2), (0.5, 2.0, 0.8)] {
        let (a, b, ang) = (f64::from(w1), f64::from(w2), f64::from(angle));
        let reference = strips_common_edge(a, b, ang).unwrap();
        f32_near(
            strips_common_edge(w1, w2, angle).unwrap(),
            reference,
            reference.abs(),
        );
    }
    for (w1, w2, s, h) in [(1.0_f32, 1.0, 0.0, 1.0), (1.0, 1.5, 2.0, 0.8)] {
        let (a, b, s64, h64) = (f64::from(w1), f64::from(w2), f64::from(s), f64::from(h));
        f32_near(
            parallel_strips_offset(w1, w2, s, h).unwrap(),
            parallel_strips_offset(a, b, s64, h64).unwrap(),
            offset_scale(a, b, s64, h64),
        );
    }
}

/// A zero angle names `angle`, and strings that cross the wrong way give no view factor.
#[test]
fn named_input_and_range_errors() {
    assert!(matches!(
        strips_common_edge(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        strips_common_edge(1.0_f64, 1.0, core::f64::consts::PI),
        Err(Error::InvalidInput { name: "angle", .. })
    ));
    assert!(matches!(
        crossed_strings(1.0_f64, 2.0, 1.0),
        Err(Error::NoValue { .. })
    ));
}
