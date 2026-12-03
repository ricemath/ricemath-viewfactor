//! Boundary and floating-point regression tests for mutation survivors.
use ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_inner;
use ricemath_viewfactor::disk_pairs::{annulus_to_coaxial_disk, disk_to_coaxial_annulus};
use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset};
use ricemath_viewfactor::sphere_views::{
    sphere_to_coaxial_annulus, sphere_to_parallel_rectangle_offset, sphere_to_triangle,
};
use ricemath_viewfactor::{Error, Float, parallel_rectangles, perpendicular_rectangles};

#[test]
fn nan_predicate_distinguishes_numbers_and_infinities() {
    for value in [0.0_f64, -0.0, 1.0, -1.0, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!<f64 as Float>::is_nan(value));
        assert!(!<f32 as Float>::is_nan(Float::from_f64(value)));
    }
    assert!(<f64 as Float>::is_nan(f64::NAN));
    assert!(<f32 as Float>::is_nan(f32::NAN));
}

#[test]
fn zero_width_sphere_targets_are_invalid() {
    for value in [-1.0_f64, -0.0, 0.0, 1.0] {
        assert!(matches!(
            sphere_to_parallel_rectangle_offset(value, value, 0.0, 1.0, 1.0),
            Err(Error::InvalidInput { name: "x1", .. })
        ));
        assert!(matches!(
            sphere_to_parallel_rectangle_offset(0.0, 1.0, value, value, 1.0),
            Err(Error::InvalidInput { name: "y1", .. })
        ));
    }
    assert!(matches!(
        sphere_to_coaxial_annulus(1.0_f64, 1.0, 1.0),
        Err(Error::InvalidInput {
            name: "r_outer",
            ..
        })
    ));
}

#[test]
fn zero_holes_skip_nonfinite_disk_arithmetic() -> Result<(), Error> {
    // A zero-radius target contributes exact zero even when the source square overflows.
    assert_eq!(
        disk_to_coaxial_annulus(1e200_f64, 0.0, 1.0, 1.0)?.to_bits(),
        0
    );
    assert!(annulus_to_coaxial_disk(0.0_f64, 1.0, 1.0, 1.0)?.is_finite());
    Ok(())
}

#[test]
fn overflowing_cylinder_length_ratio_is_no_value() {
    assert!(matches!(
        coaxial_cylinders_outer_to_inner(1e-200_f64, 2e-200, 1e200),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn tiny_second_rectangle_side_has_exact_zero_limit() -> Result<(), Error> {
    assert_eq!(parallel_rectangles(1.0_f64, 1e-200, 1.0)?.to_bits(), 0);
    assert_eq!(parallel_rectangles(1.0_f32, 1e-30, 1.0)?.to_bits(), 0);
    Ok(())
}

#[test]
fn annulus_scale_avoids_overflow_at_extreme_aspect_ratios() -> Result<(), Error> {
    // Both a remote target and a distant ring underflow to zero after safe scaling.
    assert_eq!(
        sphere_to_coaxial_annulus(0.0_f64, 1e-200, 1e200)?.to_bits(),
        0
    );
    assert_eq!(
        sphere_to_coaxial_annulus(5e199_f64, 1e200, 1e-200)?.to_bits(),
        0
    );
    Ok(())
}

#[test]
fn perpendicular_translation_preserves_shared_edge_geometry() -> Result<(), Error> {
    let side = 1e292_f64;
    for origin in [0.0, 1e308, -1e308] {
        let end = origin + side;
        let width = end - origin;
        let r = Rect {
            x0: 0.0,
            x1: width,
            y0: origin,
            y1: end,
        };
        let actual = perpendicular_rectangles_offset(r, r)?;
        let expected = perpendicular_rectangles(width, width, width)?;
        assert!(
            (actual - expected).abs() < 1e-14,
            "origin={origin}: {actual}"
        );
    }
    Ok(())
}

#[test]
fn degenerate_triangle_is_invalid() {
    assert!(matches!(
        sphere_to_triangle([1.0_f64, 0.0, 1.0], [2.0, 0.0, 1.0], [3.0, 0.0, 1.0]),
        Err(Error::InvalidInput { name: "p0", .. })
    ));
}

#[test]
fn large_cylinder_lengths_preserve_similarity() -> Result<(), Error> {
    let expected = coaxial_cylinders_outer_to_inner(1.0_f64, 2.0, 1.0)?;
    let actual = coaxial_cylinders_outer_to_inner(1e200_f64, 2e200, 1e200)?;
    assert_eq!(actual.to_bits(), expected.to_bits());
    Ok(())
}

#[test]
fn cylinder_f32_rounds_promoted_intermediates() -> Result<(), Error> {
    for (inner, outer, length) in [(1.0_f32, 2.0, 1.0), (0.5, 1.5, 0.25)] {
        let high = coaxial_cylinders_outer_to_inner(
            f64::from(inner),
            f64::from(outer),
            f64::from(length),
        )?;
        let expected: f32 = Float::from_f64(high);
        let actual = coaxial_cylinders_outer_to_inner(inner, outer, length)?;
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
    Ok(())
}

#[test]
fn perpendicular_intervals_touching_zero_preserve_translation() -> Result<(), Error> {
    let first = Rect {
        x0: 0.0_f64,
        x1: 1.0,
        y0: -1.0,
        y1: 0.0,
    };
    let second = Rect {
        y0: 1.0,
        y1: 2.0,
        ..first
    };
    let shifted_first = Rect {
        y0: 1.0,
        y1: 2.0,
        ..first
    };
    let shifted_second = Rect {
        y0: 3.0,
        y1: 4.0,
        ..second
    };
    let actual = perpendicular_rectangles_offset(first, second)?;
    let shifted = perpendicular_rectangles_offset(shifted_first, shifted_second)?;
    assert!(actual > 0.0);
    assert_eq!(actual.to_bits(), shifted.to_bits());
    Ok(())
}
