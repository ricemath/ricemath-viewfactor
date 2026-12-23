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
/// Use it for any long enclosure with flat sides.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `crossed`, `uncrossed`, `w1` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for a 2D enclosure when the two crossed and two uncrossed string lengths
/// are already known; use [`parallel_strips`] for equal opposed strips from dimensions.
/// `crossed`, `uncrossed` (each a sum of two lengths), and source width `w1` must
/// be finite and positive, in one length unit. The result is dimensionless.
/// Do not swap the string sums or use the target width for `w1`; the resulting
/// factor must lie in `[0, 1]`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `crossed`, `uncrossed` or `w1` is not finite and greater
/// than 0 (checked in this order, names `"crossed"`, `"uncrossed"`, `"w1"`).
/// [`Error::NoValue`] when `f` is outside `[0, 1]`, or extreme input magnitudes
/// produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::crossed_strings;
///
/// // Crossed length 2, uncrossed length 1, width 1: F = (2 - 1) / 2 = 0.5.
/// let f = crossed_strings(2.0_f64, 1.0, 1.0).unwrap();
/// assert_eq!(f, 0.5);
/// ```
///
/// # How it fits
///
/// [`parallel_strips_offset`] applies this rule to strips that you describe by size and
/// position. [`parallel_strips`] is the case of equal strips that face each other. Background:
/// [Hoyt C. Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel).
///
/// # See also
///
/// [`parallel_strips`] takes equal strip dimensions; [`parallel_strips_offset`]
/// handles unequal widths and offsets.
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
/// Use it for two long walls or plates of the same width.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `w`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for equal, directly opposed, infinitely long strips. Use
/// [`parallel_strips_offset`] for unequal widths or a lateral offset.
/// Width `w` and perpendicular gap `h` must be finite and positive, in one length
/// unit. The result is dimensionless. A zero gap is outside the input domain;
/// do not confuse the gap with a lateral offset.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w` or `h` is not finite and greater than 0 (checked in
/// this order, names `"w"` and `"h"`). [`Error::NoValue`] if extreme input
/// magnitudes produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::parallel_strips;
///
/// // Distance equal to the width: F = sqrt(2) - 1 = 0.41421356237...
/// let f = parallel_strips(1.0_f64, 1.0).unwrap();
/// assert!((f - (2.0_f64.sqrt() - 1.0)).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`parallel_strips_offset`] for different widths or a sideways shift. Use
/// [`strips_common_edge`] for strips that meet at an angle. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`parallel_strips_offset`] allows unequal widths and offsets;
/// [`strips_common_edge`] handles strips meeting at an angle.
pub fn parallel_strips<T: Float>(w: T, h: T) -> Result<T, Error> {
    check_positive("w", w)?;
    check_positive("h", h)?;
    let x = h / w;
    finite_value(T::ONE / (T::ONE.hypot(x) + x))
}

/// The view factor from a strip of width `w1` to a strip of width `w2` that shares one
/// edge. `angle` is the angle between the strips, in radians.
/// Use it for two walls of a long duct or a roof.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `w1`, `w2` finite and > 0 in one length unit; `angle` in radians, strictly between 0 and pi. The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for infinitely long strips that share an edge; use [`parallel_strips`]
/// for opposed strips separated by a gap.
/// Widths `w1` (source) and `w2` (target) must be finite and positive, in one
/// length unit. `angle` must be finite and strictly between `0` and `pi` radians.
/// The result is dimensionless. Do not pass degrees or either endpoint angle;
/// swapping unequal widths changes the direction of the view factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
/// `"w1"`, `"w2"`), or when `angle` is not finite and strictly between 0 and pi (name
/// `"angle"`). The checks run in that order. [`Error::NoValue`] if extreme width
/// ratios produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::strips_common_edge;
///
/// // Equal strips at a right angle: F = 1 - sqrt(2) / 2 = 0.29289321881...
/// let f = strips_common_edge(
///     1.0_f64,
///     1.0,
///     core::f64::consts::FRAC_PI_2,
/// )
/// .unwrap();
/// assert!((f - (1.0 - 2.0_f64.sqrt() / 2.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`parallel_strips`] for strips that face each other. Use [`crossed_strings`] when you
/// know the string lengths of any 2D enclosure. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`parallel_strips`] handles opposed strips; [`crossed_strings`] accepts
/// string lengths for a general 2D enclosure.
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
/// Use it for any two parallel strips.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `w1`, `w2`, `h` finite and > 0, `s` finite (any sign); lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for infinitely long parallel strips with unequal widths or a lateral
/// shift; prefer [`parallel_strips`] for equal, directly opposed strips.
/// Source width `w1`, target width `w2`, and perpendicular gap `h` must be finite
/// and positive, in one length unit. Start offset `s` must be finite and uses
/// the same unit; it may be negative or zero. The result is dimensionless.
/// `s` measures the shift between strip starts, not centers; `h = 0` is invalid.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w1` or `w2` is not finite and greater than 0 (names
/// `"w1"`, `"w2"`), when `s` is not finite (name `"s"`), or when `h` is not finite and
/// greater than 0 (name `"h"`). The checks run in that order. [`Error::NoValue`] if
/// extreme input magnitudes make the string-length calculation non-finite.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::parallel_strips_offset;
///
/// // No offset and equal widths: the same value as the opposed strips, sqrt(2) - 1.
/// let f = parallel_strips_offset(1.0_f64, 1.0, 0.0, 1.0).unwrap();
/// assert!((f - (2.0_f64.sqrt() - 1.0)).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It applies the rule of [`crossed_strings`] to four distances. Use [`parallel_strips`] when
/// the strips are equal and face each other. Background: [Hoyt C.
/// Hottel](https://en.wikipedia.org/wiki/Hoyt_C._Hottel).
///
/// # See also
///
/// [`parallel_strips`] specializes to equal opposed strips; [`crossed_strings`]
/// accepts precomputed string sums.
pub fn parallel_strips_offset<T: Float>(w1: T, w2: T, s: T, h: T) -> Result<T, Error> {
    check_positive("w1", w1)?;
    check_positive("w2", w2)?;
    check_finite("s", s)?;
    check_positive("h", h)?;
    let cross = (s + w2).hypot(h) + (s - w1).hypot(h);
    let uncross = s.hypot(h) + ((s + w2) - w1).hypot(h);
    finite_value((cross - uncross) / (T::TWO * w1))
}
