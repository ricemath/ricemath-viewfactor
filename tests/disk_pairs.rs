//! Tests of coaxial parallel disks and a disk to a coaxial annulus: replay of every fixture
//! row (routes O and X) and properties of the view factors (route P).

mod common;

use ricemath_viewfactor::Error;
use ricemath_viewfactor::disk_pairs::{coaxial_disks, disk_to_coaxial_annulus};

#[test]
fn replay_f64() {
    let r = common::replay::<f64, _>("coaxial_disks", |a| coaxial_disks(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (44, 12, 8));
    let r = common::replay::<f64, _>("disk_to_coaxial_annulus", |a| {
        disk_to_coaxial_annulus(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (39, 17, 0));
}

#[test]
fn replay_f32() {
    let r = common::replay::<f32, _>("coaxial_disks", |a| coaxial_disks(a[0], a[1], a[2]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (44, 12, 0));
    let r = common::replay::<f32, _>("disk_to_coaxial_annulus", |a| {
        disk_to_coaxial_annulus(a[0], a[1], a[2], a[3])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (39, 17, 0));
}

/// Route P: `r1^2 F(r1, r2, h) = r2^2 F(r2, r1, h)` within `1e-13` relative.
#[test]
fn reciprocity_of_coaxial_disks() {
    let points: [(f64, f64, f64); 3] = [(1.0, 2.0, 1.0), (1.0, 1e-6, 1.0), (5.0, 0.5, 20.0)];
    for (r1, r2, h) in points {
        let left = (r1 * r1) * coaxial_disks(r1, r2, h).unwrap();
        let right = (r2 * r2) * coaxial_disks(r2, r1, h).unwrap();
        assert!(
            (left - right).abs() <= 1e-13 * right.abs(),
            "{r1} {r2} {h}: {left} {right}"
        );
    }
}

/// Route P: an annulus with inner radius 0 is the disk of the outer radius.
#[test]
fn annulus_with_zero_inner_radius_is_the_disk() {
    let points: [(f64, f64, f64); 3] = [(1.0, 1.5, 2.0), (3.0, 0.5, 1.0), (0.2, 4.0, 0.7)];
    for (r1, r_outer, h) in points {
        for inner in [0.0_f64, -0.0] {
            let annulus = disk_to_coaxial_annulus(r1, inner, r_outer, h).unwrap();
            let disk = coaxial_disks(r1, r_outer, h).unwrap();
            assert_eq!(
                annulus.to_bits(),
                disk.to_bits(),
                "{r1} {inner} {r_outer} {h}: {annulus} {disk}"
            );
        }
    }
}

/// Route P: the annuli `0.5..1` and `1..2` sum to the annulus `0.5..2`.
#[test]
fn adjacent_annuli_sum_to_the_span() {
    let points: [(f64, f64); 3] = [(1.0, 1.0), (100.0, 0.1), (1e-8, 1e-8)];
    for (r1, h) in points {
        let inner = disk_to_coaxial_annulus(r1, 0.5, 1.0, h).unwrap();
        let outer = disk_to_coaxial_annulus(r1, 1.0, 2.0, h).unwrap();
        let both = disk_to_coaxial_annulus(r1, 0.5, 2.0, h).unwrap();
        assert!(
            ((inner + outer) - both).abs() <= 1e-13,
            "{r1} {h}: {inner} + {outer} vs {both}"
        );
    }
}

/// Route P: `coaxial_disks(1, r2, 1)` rises with `r2` and stays below 1.
#[test]
fn view_factor_rises_with_target_radius() {
    let radii: [f64; 4] = [0.1, 1.0, 10.0, 1e4];
    let mut previous = None;
    for r2 in radii {
        let f = coaxial_disks(1.0, r2, 1.0).unwrap();
        assert!(f < 1.0, "{r2}: {f}");
        if let Some(prev) = previous {
            assert!(f > prev, "{r2}: {f} does not rise past {prev}");
        }
        previous = Some(f);
    }
}

/// Route P: f32 agrees with f64 at the same f32 inputs, within `32` f32 eps relative.
#[test]
fn f32_agrees_with_f64() {
    let disks: [(f32, f32, f32); 2] = [(0.5, 1.5, 1.0), (2.0, 0.25, 3.0)];
    for (r1, r2, h) in disks {
        let narrow = coaxial_disks(r1, r2, h).unwrap();
        let wide = coaxial_disks(f64::from(r1), f64::from(r2), f64::from(h)).unwrap();
        assert!(
            (f64::from(narrow) - wide).abs() <= 32.0 * f64::from(f32::EPSILON) * wide.abs(),
            "coaxial_disks {r1} {r2} {h}: {narrow} {wide}"
        );
    }
    let annuli: [(f32, f32, f32, f32); 2] = [(1.0, 0.5, 2.0, 1.0), (0.4, 0.0, 1.2, 0.8)];
    for (r1, r_inner, r_outer, h) in annuli {
        let narrow = disk_to_coaxial_annulus(r1, r_inner, r_outer, h).unwrap();
        let wide = disk_to_coaxial_annulus(
            f64::from(r1),
            f64::from(r_inner),
            f64::from(r_outer),
            f64::from(h),
        )
        .unwrap();
        assert!(
            (f64::from(narrow) - wide).abs() <= 32.0 * f64::from(f32::EPSILON) * wide.abs(),
            "annulus {r1} {r_inner} {r_outer} {h}: {narrow} {wide}"
        );
    }
}

/// Route P: inputs are checked in argument order. `r_outer` loses to an earlier failure
/// and is the name when it is not greater than `r_inner`.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        coaxial_disks(-1.0_f64, f64::NAN, 0.0),
        Err(Error::InvalidInput { name: "r1", .. })
    ));
    assert!(matches!(
        coaxial_disks(1.0_f64, f64::INFINITY, 0.0),
        Err(Error::InvalidInput { name: "r2", .. })
    ));
    assert!(matches!(
        disk_to_coaxial_annulus(1.0_f64, -1.0, 0.5, f64::NAN),
        Err(Error::InvalidInput {
            name: "r_inner",
            ..
        })
    ));
    assert!(matches!(
        disk_to_coaxial_annulus(1.0_f64, 2.0, 1.0, 1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
}
