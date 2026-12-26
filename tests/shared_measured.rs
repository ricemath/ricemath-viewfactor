//! The measured-value type is the one of the shared number crate.

use num_core::measured::Measured;
use ricemath_viewfactor::uncertain::{Fraction, UncertainError};
use ricemath_viewfactor::Float;
use ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_end_u;

#[test]
fn shared_value_goes_into_u_function() {
    let r: Measured<f64> = Measured::new(1.0, 0.01).expect("valid");
    let h: Measured<f64> = Measured::exact(2.0);
    let out = cylinder_end_to_end_u(r, h).expect("valid inputs");
    assert!(out.value > 0.0);
    assert!(out.std_dev > 0.0);
}

#[test]
fn from_fraction_gives_exact_input() {
    let half = Fraction::new(1, 2).expect("fraction");
    let m = Measured::<f64>::from_fraction(half).expect("convertible");
    assert_eq!(m.value(), 0.5);
    assert_eq!(m.std_dev(), 0.0);
}

#[test]
fn shared_error_text_is_unchanged() {
    let shared = Measured::new(1.0_f64, -1.0).expect_err("negative");
    let local = UncertainError::from(shared);
    assert_eq!(local.to_string(), "std_dev is negative, infinite or NaN");
    assert_eq!(local, UncertainError::BadStdDev { input: "" });
    let _ = <f64 as Float>::ZERO;
}
