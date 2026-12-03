//! Boundary regressions for element views and enclosure relations.
use ricemath_viewfactor::element_views::{
    element_to_parallel_annulus_offset as annulus, element_to_parallel_disk_offset as disk,
    element_to_parallel_rectangle_offset as parallel,
    element_to_perpendicular_rectangle_offset as perpendicular,
};
use ricemath_viewfactor::relations::{reciprocity, summation_remainder};
use ricemath_viewfactor::{Error, Float};

#[test]
fn equal_rectangle_bounds_are_rejected_before_height() {
    for (result, field) in [
        (parallel(1.0_f64, 1.0, 0.0, 1.0, 0.0), "x1"),
        (parallel(0.0, 1.0, 1.0, 1.0, 0.0), "y1"),
        (perpendicular(1.0, 1.0, 1.0, -1.0, 1.0), "y1"),
        (perpendicular(1.0, 0.0, 1.0, 1.0, 1.0), "z1"),
    ] {
        assert!(matches!(result, Err(Error::InvalidInput { name, .. }) if name == field));
    }
}

fn rounding_limits<T: Float>() {
    let one = T::ONE;
    let eps = T::EPSILON;
    // Exact binary inputs reach both ends of the documented rounding allowance.
    for excess in [eps, T::TWO * eps] {
        assert_eq!(reciprocity(one, one + excess, one), Ok(one));
    }
    assert!(matches!(
        reciprocity(one, one + (T::TWO + one) * eps, one),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(summation_remainder(&[one, eps]), Ok(T::ZERO));
    assert_eq!(summation_remainder(&[one, T::TWO * eps]), Ok(T::ZERO));
    assert!(matches!(
        summation_remainder(&[one, (T::TWO + one) * eps]),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn rounding_allowance_in_both_precisions() {
    rounding_limits::<f64>();
    rounding_limits::<f32>();
}

#[test]
fn extreme_disk_scales_have_exact_limits() -> Result<(), Error> {
    // After normalization the height or radius underflows to zero: the limits
    // are a complete hemisphere or a zero solid angle, respectively.
    assert_eq!(disk(1e200_f64, 1e-200, 0.0)?.to_bits(), 1.0_f64.to_bits());
    assert_eq!(disk(1e-200_f64, 1e200, 0.0)?.to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        disk(1e-200_f64, 1e-200, 1e200)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        annulus(5e199_f64, 1e200, 1e-200, 0.0)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        annulus(5e-201_f64, 1e-200, 1e200, 0.0)?.to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        annulus(5e-201_f64, 1e-200, 1e-200, 1e200)?.to_bits(),
        0.0_f64.to_bits()
    );
    Ok(())
}

#[test]
fn distant_disk_retains_a_positive_subnormal_solid_angle() -> Result<(), Error> {
    // A finite disk at positive height subtends a strictly positive solid angle.
    // These representable results require scaling before the denominator product.
    assert!(disk(1.0_f64, 1.0, 1e80)? > 0.0);
    assert!(disk(1.0_f32, 1.0, 1e10)? > 0.0);
    Ok(())
}
