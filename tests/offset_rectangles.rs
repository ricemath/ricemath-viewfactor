//! Tests of two parallel rectangles in any position: replay of every fixture row (routes O
//! and X) and properties of the view factor (route P).

mod common;

use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset};
use ricemath_viewfactor::{Error, Float, parallel_rectangles};

fn rect<T: Float>(v: &[T]) -> Rect<T> {
    Rect {
        x0: v[0],
        x1: v[1],
        y0: v[2],
        y1: v[3],
    }
}

fn rect_f64(r: Rect<f32>) -> Rect<f64> {
    Rect {
        x0: f64::from(r.x0),
        x1: f64::from(r.x1),
        y0: f64::from(r.y0),
        y1: f64::from(r.y1),
    }
}

fn abs_within(got: f64, want: f64, tol: f64) -> bool {
    (got - want).abs() <= tol
}

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("parallel_rectangles_offset", |a| {
        parallel_rectangles_offset(rect(&a[0..4]), rect(&a[4..8]), a[8])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (25, 7, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("parallel_rectangles_offset", |a| {
        parallel_rectangles_offset(rect(&a[0..4]), rect(&a[4..8]), a[8])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (25, 7, 0));
}

/// Route P: equal opposed rectangles agree with `parallel_rectangles` (3 points).
#[test]
fn equal_opposed_matches_parallel_rectangles() {
    for (a, b, c) in [(1.0_f64, 1.0, 1.0), (2.0, 3.0, 1.0), (0.5, 1.5, 2.0)] {
        let r = Rect {
            x0: 0.0,
            x1: a,
            y0: 0.0,
            y1: b,
        };
        let got = parallel_rectangles_offset(r, r, c).unwrap();
        let want = parallel_rectangles(a, b, c).unwrap();
        assert!(
            abs_within(got, want, 1e-12),
            "{a} {b} {c}: {got} vs {want}"
        );
    }
}

/// Route P: `A1 F(r1, r2) = A2 F(r2, r1)`.
#[test]
fn reciprocity_of_areas() {
    let r1 = Rect {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 2.0,
    };
    let r2 = Rect {
        x0: 0.5,
        x1: 2.5,
        y0: -1.0,
        y1: 1.0,
    };
    let z = 1.0_f64;
    let f12 = parallel_rectangles_offset(r1, r2, z).unwrap();
    let f21 = parallel_rectangles_offset(r2, r1, z).unwrap();
    let a1 = (r1.x1 - r1.x0) * (r1.y1 - r1.y0);
    let a2 = (r2.x1 - r2.x0) * (r2.y1 - r2.y0);
    assert!(
        abs_within(a1 * f12, a2 * f21, 1e-13),
        "{a1} * {f12} vs {a2} * {f21}"
    );
}

/// Route P: translating both rectangles by `(3, -7)` does not change `F`.
#[test]
fn translation_does_not_change_f() {
    let r1 = Rect {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 2.0,
    };
    let r2 = Rect {
        x0: 0.5,
        x1: 1.5,
        y0: -1.0,
        y1: 1.0,
    };
    let z = 1.0_f64;
    let f = parallel_rectangles_offset(r1, r2, z).unwrap();
    let moved = parallel_rectangles_offset(shift(r1), shift(r2), z).unwrap();
    assert!(abs_within(f, moved, 1e-13), "{f} vs {moved}");
}

fn shift(r: Rect<f64>) -> Rect<f64> {
    Rect {
        x0: r.x0 + 3.0,
        x1: r.x1 + 3.0,
        y0: r.y0 - 7.0,
        y1: r.y1 - 7.0,
    }
}

/// Route P: the target cut into two halves sums to the view factor of the whole.
#[test]
fn target_halves_sum_to_the_whole() {
    let r1 = Rect {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 2.0,
    };
    let r2 = Rect {
        x0: 0.5,
        x1: 2.5,
        y0: -1.0,
        y1: 1.0,
    };
    let z = 1.0_f64;
    let whole = parallel_rectangles_offset(r1, r2, z).unwrap();
    let mid = (r2.y0 + r2.y1) / 2.0;
    let lower = Rect { y1: mid, ..r2 };
    let upper = Rect { y0: mid, ..r2 };
    let sum = parallel_rectangles_offset(r1, lower, z).unwrap()
        + parallel_rectangles_offset(r1, upper, z).unwrap();
    assert!(abs_within(sum, whole, 1e-13), "{sum} vs {whole}");
}

/// Route P: f32 agrees with f64 at two points, within `1e-5` absolute.
#[test]
fn f32_agrees_with_f64() {
    let unit = Rect {
        x0: 0.0_f32,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let narrow = parallel_rectangles_offset(unit, unit, 1.0).unwrap();
    let wide = parallel_rectangles_offset(rect_f64(unit), rect_f64(unit), 1.0).unwrap();
    assert!(abs_within(f64::from(narrow), wide, 1e-5));

    let r1 = Rect {
        x0: 0.0_f32,
        x1: 2.0,
        y0: 0.0,
        y1: 1.0,
    };
    let r2 = Rect {
        x0: 0.5,
        x1: 2.5,
        y0: -1.0,
        y1: 1.0,
    };
    let z = 0.5_f32;
    let narrow = parallel_rectangles_offset(r1, r2, z).unwrap();
    let wide = parallel_rectangles_offset(rect_f64(r1), rect_f64(r2), f64::from(z)).unwrap();
    assert!(abs_within(f64::from(narrow), wide, 1e-5));
}

/// Route P: a reversed `r1`, a NaN in `r2`, and `z = 0` name the failing argument.
#[test]
fn invalid_inputs_name_the_failing_argument() {
    let good = Rect {
        x0: 0.0,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    let reversed = Rect {
        x0: 1.0,
        x1: 0.0,
        y0: 0.0,
        y1: 1.0,
    };
    let nan_r2 = Rect {
        x0: f64::NAN,
        x1: 1.0,
        y0: 0.0,
        y1: 1.0,
    };
    assert!(matches!(
        parallel_rectangles_offset(reversed, nan_r2, 0.0),
        Err(Error::InvalidInput { name: "r1", .. })
    ));
    assert!(matches!(
        parallel_rectangles_offset(good, nan_r2, 0.0),
        Err(Error::InvalidInput { name: "r2", .. })
    ));
    assert!(matches!(
        parallel_rectangles_offset(good, good, 0.0),
        Err(Error::InvalidInput { name: "z", .. })
    ));
}
