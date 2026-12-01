//! The view-factor relations: reciprocity and the summation rule of an enclosure.
//!
//! Status: implemented in the seed (spec `spec/relations.yaml`). Every catalogue function of
//! the crate gives one view factor `F12`; these two relations give the others: the
//! reciprocity rule `A1 F12 = A2 F21` gives `F21`, and the summation rule (the view factors
//! from one surface of a closed enclosure sum to 1) gives the last unknown view factor of a
//! surface.

use crate::error::{Error, check_fraction, check_positive};
use crate::float::Float;

/// The view factor `F21` from `F12` by reciprocity: `F21 = F12 A1 / A2`.
///
/// `f12` is the view factor from surface 1 to surface 2, `a1` and `a2` are the areas of the
/// surfaces (in one unit; for a 2D configuration, the lengths of the cross sections).
///
/// Method: `f12 = 0` gives 0; else `r = f12 * (a1 / a2)`. A result greater than 1 by at
/// most `2 eps` (rounding) gives exactly 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `f12` is not in `[0, 1]` (name `"f12"`) or an area is not
/// finite and greater than 0 (`"a1"`, `"a2"`), checked in this order.
/// [`Error::NoValue`] when the result is greater than 1: the inputs do not belong to one
/// pair of surfaces.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::reciprocity;
/// // A small sphere (area 1) inside a large one (area 4): F12 = 1 gives F21 = 1/4.
/// assert_eq!(reciprocity(1.0_f64, 1.0, 4.0), Ok(0.25));
/// ```
pub fn reciprocity<T: Float>(f12: T, a1: T, a2: T) -> Result<T, Error> {
    check_fraction("f12", f12)?;
    check_positive("a1", a1)?;
    check_positive("a2", a2)?;
    if f12 <= T::ZERO {
        // Also when a1 / a2 overflows: 0 times infinity would be NaN.
        return Ok(T::ZERO);
    }
    let r = f12 * (a1 / a2);
    if r <= T::ONE {
        Ok(r)
    } else if r <= T::ONE + T::TWO * T::EPSILON {
        Ok(T::ONE)
    } else {
        Err(Error::NoValue {
            reason: "the reciprocity result is greater than 1",
        })
    }
}

/// The last view factor of a surface of an enclosure by the summation rule:
/// `1 - (sum of the known view factors)`.
///
/// `known` holds the other view factors from the same surface (to every other surface of the
/// enclosure, and to itself when it is concave). An empty slice gives 1.
///
/// Method: the sum `s` of the items in the order of the slice, `r = 1 - s`. A negative `r`
/// of at most `n eps` (`n` the number of items; rounding of the sum) gives exactly 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"known"`) when an item is not a view factor in `[0, 1]`.
/// [`Error::NoValue`] when the known view factors sum to more than 1.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::summation_remainder;
/// assert_eq!(summation_remainder(&[0.5_f64, 0.25]), Ok(0.25));
/// assert_eq!(summation_remainder::<f32>(&[]), Ok(1.0));
/// ```
pub fn summation_remainder<T: Float>(known: &[T]) -> Result<T, Error> {
    let mut sum = T::ZERO;
    let mut tol = T::ZERO;
    for &f in known {
        check_fraction("known", f)?;
        sum = sum + f;
        tol = tol + T::EPSILON;
    }
    let r = T::ONE - sum;
    if r >= T::ZERO {
        Ok(r)
    } else if r >= -tol {
        Ok(T::ZERO)
    } else {
        Err(Error::NoValue {
            reason: "the known view factors sum to more than 1",
        })
    }
}
