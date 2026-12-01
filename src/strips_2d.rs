//! Infinitely long strips (2D): Hottel's crossed strings, equal opposed strips, strips
//! with a common edge, and parallel strips with an offset.
//!
//! Status: implemented (spec `spec/strips_2d.yaml`). Each closed form is evaluated in
//! the operation order the fixture tolerances were measured for. Crossed strings and the
//! offset strips are differences of lengths. The opposed strips and the common edge use
//! a form without cancellation.

use crate::error::{Error, check_finite, check_positive, finite_value, require};
use crate::float::Float;

/// The view factor from Hottel's crossed-strings rule for a two-dimensional enclosure.
///
/// `crossed` is the sum of the lengths of the two strings that join the ends of the two
/// surfaces and cross, `uncrossed` the sum of the two strings that do not cross, and
/// `w1` the width of surface 1. The three lengths are in one unit.
///
/// ```text
/// f = (crossed - uncrossed) / (2 * w1)
/// ```
///
/// A result outside `[0, 1]` is not a view factor: the string lengths do not belong to
/// one pair of surfaces.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `crossed`, `uncrossed` or `w1` is not finite and greater
/// than 0 (checked in this order, names `"crossed"`, `"uncrossed"`, `"w1"`).
/// [`Error::NoValue`] when `f` is outside `[0, 1]`, or when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// // Crossed length 2, uncrossed length 1, width 1: F = (2 - 1) / 2 = 0.5.
/// let f = ricemath_viewfactor::strips_2d::crossed_strings(2.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
pub fn crossed_strings<T: Float>(crossed: T, uncrossed: T, w1: T) -> Result<T, Error> {
    check_positive("crossed", crossed)?;
    check_positive("uncrossed", uncrossed)?;
    check_positive("w1", w1)?;
    let f = (crossed - uncrossed) / (T::TWO * w1);
    if f < T::ZERO || f > T::ONE {
        return Err(Error::NoValue {
            reason: "the crossed-strings result is outside [0, 1]",
        });
    }
    finite_value(f)
}

/// The view factor between two equal, directly opposed strips of width `w` at the
/// distance `h` (infinitely long).
///
/// With `H = h / w` the catalogue form is `sqrt(1 + H^2) - H`. The function evaluates
/// the same value without that cancellation. The two lengths are in one unit; only
/// their ratio counts.
///
/// ```text
/// x = h / w
/// f = 1 / (hypot(1, x) + x)
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w` or `h` is not finite and greater than 0 (checked in
/// this order, names `"w"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// // Distance equal to the width: F = sqrt(2) - 1 = 0.41421356237...
/// let f = ricemath_viewfactor::strips_2d::parallel_strips(1.0_f64, 1.0).unwrap();
/// assert!((f - (2.0_f64.sqrt() - 1.0)).abs() < 1e-15);
/// ```
pub fn parallel_strips<T: Float>(w: T, h: T) -> Result<T, Error> {
    check_positive("w", w)?;
    check_positive("h", h)?;
    let x = h / w;
    finite_value(T::ONE / (T::ONE.hypot(x) + x))
}

/// The view factor from a strip of width `w1` to a strip of width `w2` that shares one
/// edge. `angle` is the angle between the strips, in radians.
///
/// The catalogue form is
/// `(w1 + w2 - sqrt(w1^2 + w2^2 - 2 w1 w2 cos angle)) / (2 w1)`.
/// The function evaluates the same value without that cancellation. The two widths are
/// in one unit; only their ratio and the angle count.
///
/// ```text
/// v = w2 / w1
/// half = angle * 0.5
/// cs = cos(half)
/// sn = sin(half)
/// dv = 1 - v
/// cc = sqrt(dv * dv + (4 * v) * (sn * sn))
/// f = (2 * v * (cs * cs)) / ((1 + v) + cc)
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
/// `"w1"`, `"w2"`), or when `angle` is not finite and strictly between 0 and pi (name
/// `"angle"`). The checks run in that order. [`Error::NoValue`] when a ratio of the
/// inputs overflows the float type.
///
/// # Example
///
/// ```
/// // Equal strips at a right angle: F = 1 - sqrt(2) / 2 = 0.29289321881...
/// let f = ricemath_viewfactor::strips_2d::strips_common_edge(
///     1.0_f64,
///     1.0,
///     core::f64::consts::FRAC_PI_2,
/// )
/// .unwrap();
/// assert!((f - (1.0 - 2.0_f64.sqrt() / 2.0)).abs() < 1e-14);
/// ```
pub fn strips_common_edge<T: Float>(w1: T, w2: T, angle: T) -> Result<T, Error> {
    check_positive("w1", w1)?;
    check_positive("w2", w2)?;
    check_finite("angle", angle)?;
    require(
        angle > T::ZERO && angle < T::PI,
        "angle",
        "must be greater than 0 and less than pi",
    )?;
    let v = w2 / w1;
    let half = angle * T::from_f64(0.5);
    let cs = half.cos();
    let sn = half.sin();
    let dv = T::ONE - v;
    let cc = (dv * dv + (T::from_f64(4.0) * v) * (sn * sn)).sqrt();
    let f = (T::TWO * v * (cs * cs)) / ((T::ONE + v) + cc);
    finite_value(f)
}

/// The view factor from the strip `0 <= x <= w1` to the parallel strip
/// `s <= x <= s + w2` at the distance `h` (infinitely long).
///
/// `s` is the offset of the start of the second strip and may be negative. The function
/// applies Hottel's crossed strings to the four distances between the ends. The lengths
/// are in one unit.
///
/// ```text
/// cross = hypot(s + w2, h) + hypot(s - w1, h)
/// uncross = hypot(s, h) + hypot((s + w2) - w1, h)
/// f = (cross - uncross) / (2 * w1)
/// ```
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
/// `"w1"`, `"w2"`), when `s` is not finite (name `"s"`), or when `h` is not finite and
/// greater than 0 (name `"h"`). The checks run in that order. [`Error::NoValue`] when a
/// ratio of the inputs overflows the float type.
///
/// # Example
///
/// ```
/// // No offset and equal widths: the same value as the opposed strips, sqrt(2) - 1.
/// let f =
///     ricemath_viewfactor::strips_2d::parallel_strips_offset(1.0_f64, 1.0, 0.0, 1.0).unwrap();
/// assert!((f - (2.0_f64.sqrt() - 1.0)).abs() < 1e-14);
/// ```
pub fn parallel_strips_offset<T: Float>(w1: T, w2: T, s: T, h: T) -> Result<T, Error> {
    check_positive("w1", w1)?;
    check_positive("w2", w2)?;
    check_finite("s", s)?;
    check_positive("h", h)?;
    let cross = (s + w2).hypot(h) + (s - w1).hypot(h);
    let uncross = s.hypot(h) + ((s + w2) - w1).hypot(h);
    finite_value((cross - uncross) / (T::TWO * w1))
}
