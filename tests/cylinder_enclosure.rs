//! Tests of the closed right circular cylinder: replay of every fixture row (routes O and X)
//! and the summation, reciprocity and limit properties (route P).

mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::cylinder_enclosure::{
    cylinder_end_to_end, cylinder_end_to_side, cylinder_side_to_end, cylinder_side_to_self,
};

/// Pairs `(r, h)` with `r/h` in {1e-4, 1, 1e4}: long, square and flat.
const RATIOS: [(f64, f64); 3] = [(1e-4, 1.0), (1.0, 1.0), (1e4, 1.0)];

/// Check that replay covers the original grid and its input errors.
fn assert_replay_coverage(report: common::Report) {
    // Denser oracle grids add value rows while retaining the original error rows.
    assert!(report.rows >= 21, "missing fixture rows: {report:?}");
    assert_eq!((report.error_rows, report.x_rows), (8, 0));
}

/// Given a denser grid, when replay succeeds, then extra value rows preserve coverage.
#[test]
fn denser_replay_keeps_coverage() {
    assert_replay_coverage(common::Report {
        rows: 135,
        error_rows: 8,
        x_rows: 0,
        worst: 0.0,
    });
}

/// Given incomplete coverage, when checked, then missing rows and changed routes fail.
#[test]
fn incomplete_replay_coverage_is_rejected() {
    for (rows, error_rows, x_rows) in [(20, 8, 0), (135, 7, 0), (135, 9, 0), (135, 8, 1)] {
        let report = common::Report {
            rows,
            error_rows,
            x_rows,
            worst: 0.0,
        };
        assert!(
            std::panic::catch_unwind(|| assert_replay_coverage(report)).is_err(),
            "accepted incomplete coverage: {report:?}"
        );
    }
}

#[test]
fn replay_f64() {
    {
        let r =
            common::replay::<f64, _>("cylinder_end_to_end", |a| cylinder_end_to_end(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r =
            common::replay::<f64, _>("cylinder_end_to_side", |a| cylinder_end_to_side(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r =
            common::replay::<f64, _>("cylinder_side_to_end", |a| cylinder_side_to_end(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r = common::replay::<f64, _>("cylinder_side_to_self", |a| {
            cylinder_side_to_self(a[0], a[1])
        });
        assert_replay_coverage(r);
    }
}

#[test]
fn replay_f32() {
    {
        let r =
            common::replay::<f32, _>("cylinder_end_to_end", |a| cylinder_end_to_end(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r =
            common::replay::<f32, _>("cylinder_end_to_side", |a| cylinder_end_to_side(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r =
            common::replay::<f32, _>("cylinder_side_to_end", |a| cylinder_side_to_end(a[0], a[1]));
        assert_replay_coverage(r);
    }
    {
        let r = common::replay::<f32, _>("cylinder_side_to_self", |a| {
            cylinder_side_to_self(a[0], a[1])
        });
        assert_replay_coverage(r);
    }
}

/// Route P: `cylinder_end_to_end + cylinder_end_to_side = 1` within 4 eps.
#[test]
fn end_sums_to_one() {
    for (r, h) in RATIOS {
        let sum = cylinder_end_to_end(r, h).unwrap() + cylinder_end_to_side(r, h).unwrap();
        assert!(
            (sum - 1.0).abs() <= 4.0 * f64::EPSILON,
            "r={r} h={h} sum={sum}"
        );
    }
}

/// Route P: `2 cylinder_side_to_end + cylinder_side_to_self = 1` within 8 eps.
#[test]
fn side_sums_to_one() {
    for (r, h) in RATIOS {
        let sum = 2.0 * cylinder_side_to_end(r, h).unwrap() + cylinder_side_to_self(r, h).unwrap();
        assert!(
            (sum - 1.0).abs() <= 8.0 * f64::EPSILON,
            "r={r} h={h} sum={sum}"
        );
    }
}

/// Route P: `pi r^2 F_end_to_side = 2 pi r h F_side_to_end` within 1e-14 relative.
#[test]
fn reciprocity_of_end_and_side() {
    let pi = core::f64::consts::PI;
    for (r, h) in RATIOS {
        let left = pi * r * r * cylinder_end_to_side(r, h).unwrap();
        let right = (2.0 * pi) * r * h * cylinder_side_to_end(r, h).unwrap();
        assert!(
            (left - right).abs() <= 1e-14 * right.abs(),
            "r={r} h={h} left={left} right={right}"
        );
    }
}

/// Route P: a long cylinder is almost all side-to-self; a flat one almost all end-to-end.
#[test]
fn long_and_flat_limits() {
    let r = 1.0_f64;
    let long = cylinder_side_to_self(r, 1e6 * r).unwrap();
    assert!(long > 1.0 - 1e-5, "{long}");
    let h = 1.0_f64;
    let flat = cylinder_end_to_end(1e6 * h, h).unwrap();
    assert!(flat > 1.0 - 1e-5, "{flat}");
}

/// Route P: each f32 value is within 32 f32 eps (relative) of the f64 value.
#[test]
fn f32_agrees_with_f64() {
    for (r, h) in [(1.0_f32, 1.0), (2.0, 1.0)] {
        let (r64, h64) = (f64::from(r), f64::from(h));
        let pairs = [
            (
                cylinder_end_to_end(r, h).unwrap(),
                cylinder_end_to_end(r64, h64).unwrap(),
            ),
            (
                cylinder_end_to_side(r, h).unwrap(),
                cylinder_end_to_side(r64, h64).unwrap(),
            ),
            (
                cylinder_side_to_end(r, h).unwrap(),
                cylinder_side_to_end(r64, h64).unwrap(),
            ),
            (
                cylinder_side_to_self(r, h).unwrap(),
                cylinder_side_to_self(r64, h64).unwrap(),
            ),
        ];
        for (got, full) in pairs {
            assert!(
                (f64::from(got) - full).abs() <= 32.0 * f64::from(f32::EPSILON) * full.abs(),
                "{r} {h}: {got} vs {full}"
            );
        }
    }
}

/// `cylinder_end_to_end(1, 0)` is `InvalidInput` named `h`.
#[test]
fn zero_height_is_invalid() {
    assert!(matches!(
        cylinder_end_to_end(1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "h", .. })
    ));
}

/// A bad radius is named before a bad height, on every function.
#[test]
fn radius_is_checked_before_height() {
    assert!(matches!(
        cylinder_end_to_end(f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        cylinder_end_to_side(-1.0_f64, f64::INFINITY),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        cylinder_side_to_end(0.0_f64, -1.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        cylinder_side_to_self(f64::INFINITY, f64::NAN),
        Err(Error::InvalidInput { name: "r", .. })
    ));
}
