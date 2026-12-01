//! Tests of the two rectangle pairs (seed): the replay of every fixture row with the routes O
//! and X, and properties of the view factors (route P).

mod common;

use ricemath_viewfactor::rectangle_pairs::{parallel_rectangles, perpendicular_rectangles};
use ricemath_viewfactor::{Error, Float, reciprocity};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 2] {
    [
        counts(&common::replay::<T, _>("parallel_rectangles", |a| {
            parallel_rectangles(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("perpendicular_rectangles", |a| {
            perpendicular_rectangles(a[0], a[1], a[2])
        })),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS_F64);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS_F32);
}

/// Rows, error rows and route X rows of the two functions.
const COUNTS_F64: [(usize, usize, usize); 2] = [(83, 12, 8), (74, 12, 0)];
const COUNTS_F32: [(usize, usize, usize); 2] = [(83, 12, 0), (74, 12, 0)];

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

/// Route P: a cube. One face sees the opposite face and four side faces; the sum is 1.
#[test]
fn cube_faces_sum_to_one() {
    for s in [1e-20_f64, 1.0, 3e20] {
        let opposite = parallel_rectangles(s, s, s).unwrap();
        let side = perpendicular_rectangles(s, s, s).unwrap();
        assert!(
            close(opposite + 4.0 * side, 1.0, 8.0 * f64::EPSILON),
            "s={s}"
        );
    }
}

/// Route P: a box `a` by `b` by `c`: the summation rule over the five other faces.
#[test]
fn box_faces_sum_to_one() {
    for (a, b, c) in [(1.0_f64, 2.0, 3.0), (0.01, 5.0, 0.2), (40.0, 0.5, 7.0)] {
        // The face a x b sees the opposite face (distance c), two faces a x c (common edge a)
        // and two faces b x c (common edge b).
        let sum = parallel_rectangles(a, b, c).unwrap()
            + 2.0 * perpendicular_rectangles(b, c, a).unwrap()
            + 2.0 * perpendicular_rectangles(a, c, b).unwrap();
        assert!(close(sum, 1.0, 16.0 * f64::EPSILON), "{a} {b} {c}: {sum}");
    }
}

/// Route P: the symmetry of the parallel rectangles and the reciprocity of the
/// perpendicular rectangles (`w l F12 = h l F21`).
#[test]
fn symmetry_and_reciprocity() {
    for (w, h, l) in [(1.0_f64, 2.0, 0.5), (1e-3, 4.0, 2.0), (300.0, 0.7, 1.0)] {
        let f = parallel_rectangles(w, h, l).unwrap();
        assert!(close(
            parallel_rectangles(h, w, l).unwrap(),
            f,
            4.0 * f64::EPSILON
        ));
        let f12 = perpendicular_rectangles(w, h, l).unwrap();
        let f21 = perpendicular_rectangles(h, w, l).unwrap();
        let back = reciprocity(f12, w * l, h * l).unwrap();
        assert!(close(back, f21, 16.0 * f64::EPSILON), "{w} {h} {l}");
    }
}

/// Route P: the limits. Far apart, `F` tends to `a b / (pi c^2)`; with a long common edge,
/// the perpendicular value tends to the 2D value `(w + h - sqrt(w^2 + h^2)) / (2 w)`.
#[test]
fn limits() {
    let f = parallel_rectangles(1e-5_f64, 2e-5, 1.0).unwrap();
    assert!(close(f, 2e-10 / core::f64::consts::PI, 1e-9));
    let (w, h) = (1.0_f64, 3.0);
    let f = perpendicular_rectangles(w, h, 1e9).unwrap();
    let two_d = (w + h - w.hypot(h)) / (2.0 * w);
    assert!(close(f, two_d, 1e-7), "{f} {two_d}");
}

/// Route P: the f32 functions agree with the f64 functions at f32 inputs.
#[test]
fn f32_agrees_with_f64() {
    for (a, b, c) in [(0.3_f32, 2.0, 1.0), (1e-4, 7.0, 0.5), (50.0, 50.0, 1.0)] {
        let (a64, b64, c64) = (f64::from(a), f64::from(b), f64::from(c));
        let pairs = [
            (
                parallel_rectangles(a, b, c).unwrap(),
                parallel_rectangles(a64, b64, c64).unwrap(),
            ),
            (
                perpendicular_rectangles(a, b, c).unwrap(),
                perpendicular_rectangles(a64, b64, c64).unwrap(),
            ),
        ];
        for (x, y) in pairs {
            assert!(
                (f64::from(x) - y).abs() <= 32.0 * f64::from(f32::EPSILON) * y,
                "{a} {b} {c}"
            );
        }
    }
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        parallel_rectangles(-1.0_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "a", .. })
    ));
    assert!(matches!(
        parallel_rectangles(1.0_f32, f32::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "b", .. })
    ));
    assert!(matches!(
        perpendicular_rectangles(1.0_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "l", .. })
    ));
}
