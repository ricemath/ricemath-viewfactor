//! Tests of the infinitely long cylinders: fixture replay (routes O and X, and the error
//! rows) and properties of the view factors (route P).

mod common;

use ricemath_viewfactor::tubes_2d::{
    concentric_cylinders, parallel_cylinders, plane_to_tube_row, strip_to_cylinder,
};
use ricemath_viewfactor::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 4] {
    [
        counts(&common::replay::<T, _>("parallel_cylinders", |a| {
            parallel_cylinders(a[0], a[1])
        })),
        counts(&common::replay::<T, _>("concentric_cylinders", |a| {
            concentric_cylinders(a[0], a[1])
        })),
        counts(&common::replay::<T, _>("plane_to_tube_row", |a| {
            plane_to_tube_row(a[0], a[1])
        })),
        counts(&common::replay::<T, _>("strip_to_cylinder", |a| {
            strip_to_cylinder(a[0], a[1], a[2], a[3])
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

/// Rows, error rows and route X rows: parallel cylinders, concentric cylinders, a plane to
/// a tube row, a strip to a cylinder.
const COUNTS_F64: [(usize, usize, usize); 4] = [(22, 10, 0), (19, 10, 0), (22, 10, 0), (46, 18, 8)];
const COUNTS_F32: [(usize, usize, usize); 4] = [(22, 10, 0), (19, 10, 0), (22, 10, 0), (46, 18, 0)];

fn close(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs()
}

/// Route P: touching cylinders give `1/2 - 1/pi`.
#[test]
fn touching_cylinders() {
    let f = parallel_cylinders(1.0_f64, 2.0).unwrap();
    let expect = 0.5 - 1.0 / core::f64::consts::PI;
    assert!(close(f, expect, 4.0 * f64::EPSILON), "{f} {expect}");
}

/// Route P: touching tubes hide the whole plane, so the view factor is 1.
#[test]
fn touching_tubes() {
    let f = plane_to_tube_row(1.0_f64, 1.0).unwrap();
    assert!((f - 1.0).abs() <= 2.0 * f64::EPSILON, "{f}");
}

/// Route P: far tubes. `F` tends to `(pi/2) (d/s)`.
///
/// At `d/s = 1e-6` the next term of the expansion is `x^2/2`, a relative gap of `x/pi`
/// (about 3.2e-7). `1e-6` relative still requires the `pi/2` term and leaves that gap inside
/// the bound.
#[test]
fn far_tubes() {
    let f = plane_to_tube_row(1.0_f64, 1.0e6).unwrap();
    let expect = core::f64::consts::PI / 2.0 * 1.0e-6;
    assert!(close(f, expect, 1.0e-6), "{f} {expect}");
}

/// Route P: a strip symmetric about `x = 0` sees the cylinder as either half does.
#[test]
fn symmetric_strip() {
    for (r, b, c) in [
        (1.0_f64, 1.0, 2.0),
        (0.5, 0.9, 1.0),
        (0.2, 3.0, 4.0),
        (1.0e-4, 1.0e-3, 1.0),
    ] {
        let full = strip_to_cylinder(r, -b, b, c).unwrap();
        let half = strip_to_cylinder(r, 0.0, b, c).unwrap();
        assert!(close(full, half, 1.0e-14), "{r} {b} {c}: {full} {half}");
    }
}

/// Route P: the `f32` values agree with the `f64` values at the same inputs (two points
/// for each function).
#[test]
fn f32_agrees_with_f64() {
    let rel = 32.0 * f64::from(f32::EPSILON);
    for (r, d) in [(1.0_f32, 2.0), (1.0, 10.0)] {
        let a = parallel_cylinders(r, d).unwrap();
        let b = parallel_cylinders(f64::from(r), f64::from(d)).unwrap();
        assert!(close(f64::from(a), b, rel), "parallel {r} {d}");
    }
    for (ri, ro) in [(1.0_f32, 2.0), (3.0, 7.0)] {
        let a = concentric_cylinders(ri, ro).unwrap();
        let b = concentric_cylinders(f64::from(ri), f64::from(ro)).unwrap();
        assert!(close(f64::from(a), b, rel), "concentric {ri} {ro}");
    }
    for (d, s) in [(1.0_f32, 1.0), (1.0, 10.0)] {
        let a = plane_to_tube_row(d, s).unwrap();
        let b = plane_to_tube_row(f64::from(d), f64::from(s)).unwrap();
        assert!(close(f64::from(a), b, rel), "tubes {d} {s}");
    }
    for (r, b1, b2, c) in [(0.5_f32, -1.0, 1.0, 2.0), (0.25, 0.0, 1.0, 1.0)] {
        let a = strip_to_cylinder(r, b1, b2, c).unwrap();
        let b =
            strip_to_cylinder(f64::from(r), f64::from(b1), f64::from(b2), f64::from(c)).unwrap();
        assert!(close(f64::from(a), b, rel), "strip {r} {b1} {b2} {c}");
    }
}

/// Route P: a center distance below `2 r`, and a cylinder that meets the plane, name the
/// relation that failed. A bad radius is reported before a bad distance.
#[test]
fn invalid_inputs_name_the_argument() {
    assert!(matches!(
        parallel_cylinders(1.0_f64, 1.5),
        Err(Error::InvalidInput { name: "d", .. })
    ));
    assert!(matches!(
        strip_to_cylinder(2.0_f64, 0.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        parallel_cylinders(-1.0_f64, 0.0),
        Err(Error::InvalidInput { name: "r", .. })
    ));
    assert!(matches!(
        concentric_cylinders(1.0_f64, 1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
    assert!(matches!(
        plane_to_tube_row(2.0_f64, 1.0),
        Err(Error::InvalidInput { name: "s", .. })
    ));
    assert!(matches!(
        strip_to_cylinder(0.5_f64, 2.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "b2", .. })
    ));
}
