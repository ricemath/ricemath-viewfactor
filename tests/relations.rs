//! Tests of the relations (seed): the replay of every fixture row with the route O, and
//! properties of reciprocity and of the summation rule (route P).

mod common;

use ricemath_viewfactor::relations::{reciprocity, summation_remainder};
use ricemath_viewfactor::{Error, Float};

fn counts(r: &common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 2] {
    [
        counts(&common::replay::<T, _>("reciprocity", |a| {
            reciprocity(a[0], a[1], a[2])
        })),
        counts(&common::replay::<T, _>("summation_remainder", |a| {
            summation_remainder(a)
        })),
    ]
}

/// Rows, error rows and route X rows of the two functions (the same in f64 and f32).
const COUNTS: [(usize, usize, usize); 2] = [(79, 30, 0), (18, 7, 0)];

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), COUNTS);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), COUNTS);
}

/// Route P: reciprocity there and back gives the start value.
#[test]
fn reciprocity_round_trip() {
    for (f, a1, a2) in [(0.3_f64, 2.0, 5.0), (0.01, 1e-6, 1e-3), (1.0, 1.0, 1.0)] {
        let back = reciprocity(reciprocity(f, a1, a2).unwrap(), a2, a1).unwrap();
        assert!((back - f).abs() <= 4.0 * f64::EPSILON * f, "{f} {a1} {a2}");
    }
}

/// Route P: a result above 1 by rounding only gives 1; a larger one is no value.
#[test]
fn reciprocity_limits() {
    assert_eq!(reciprocity(0.5_f64, 2.0, 1.0), Ok(1.0));
    assert_eq!(reciprocity(1.0_f32, 1.0, 1.0), Ok(1.0));
    assert!(matches!(
        reciprocity(0.6_f64, 2.0, 1.0),
        Err(Error::NoValue { .. })
    ));
    assert_eq!(reciprocity(0.0_f64, 1e300, 1e-300), Ok(0.0));
}

/// Route P: the summation rule: an empty list gives 1; a sum above 1 by rounding gives 0.
#[test]
fn summation_limits() {
    assert_eq!(summation_remainder::<f64>(&[]), Ok(1.0));
    assert_eq!(summation_remainder(&[0.2_f64; 5]), Ok(0.0));
    assert_eq!(summation_remainder(&[0.5_f32, 0.5]), Ok(0.0));
    assert!(matches!(
        summation_remainder(&[0.5_f64, 0.5, 1e-9]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        summation_remainder(&[0.5_f64, f64::NAN]),
        Err(Error::InvalidInput { name: "known", .. })
    ));
}

/// The input checks come first, in the order of the arguments.
#[test]
fn inputs_are_checked_in_order() {
    assert!(matches!(
        reciprocity(1.5_f64, -1.0, 0.0),
        Err(Error::InvalidInput { name: "f12", .. })
    ));
    assert!(matches!(
        reciprocity(0.5_f32, f32::NAN, 0.0),
        Err(Error::InvalidInput { name: "a1", .. })
    ));
    assert!(matches!(
        reciprocity(0.5_f64, 1.0, 0.0),
        Err(Error::InvalidInput { name: "a2", .. })
    ));
}
