//! The closed right circular cylinder: the view factors between its two ends and its side.
//!
//! Status: implemented (row `CYLINDER-ENCLOSURE`, spec `spec/cylinder_enclosure.yaml`).
//! Radius `r` and height `h`, closed by two end disks. End to end is the equal coaxial
//! disks; end to side, side to end and side to self follow by the summation rule and
//! reciprocity. Each form is written without cancellation. `r` and `h` are finite and
//! greater than 0, checked in that order. The operation order below is the one the
//! fixture tolerances were measured for (`c(x)` is `T::from_f64(x)`):
//!
//! ```text
//! x = r / h; tr = 2 * x
//! s = sqrt(1 + tr * tr)
//! den = (1 + 2 * x * x) + s
//! end_to_end:   f = 2 * x * x / den
//! end_to_side:  f = (1 + s) / den
//! side_to_end:  f = (x * c(0.5)) * ((1 + s) / den)
//! side_to_self: delta = 1 / (s + 2 * x)
//!               f = ((1 + x) + delta * (1 - x)) / den
//! ```
//!
//! `delta = 1 / (s + 2x)` equals `s - 2x`. The difference `1 - 2 side_to_end` cancels
//! for a flat cylinder; this form does not.

use crate::error::{Error, check_positive, finite_value};
use crate::float::Float;

/// `x = r / h`, `s = sqrt(1 + (2 x)^2)` and `den = (1 + 2 x^2) + s`.
fn common_parts<T: Float>(r: T, h: T) -> (T, T, T) {
    let x = r / h;
    let tr = T::TWO * x;
    let s = (T::ONE + tr * tr).sqrt();
    let den = (T::ONE + T::TWO * x * x) + s;
    (x, s, den)
}

/// The view factor from one end disk of a closed right circular cylinder to the other.
///
/// Radius `r` and height `h` (`R = r / h`). This is the equal coaxial disks,
/// `F = 2 R^2 / ((1 + 2 R^2) + sqrt(1 + 4 R^2))`, evaluated as `2 x^2 / den` with
/// `x = r / h`, `s = sqrt(1 + (2 x)^2)` and `den = (1 + 2 x^2) + s`. The two lengths
/// share one unit; only their ratio counts. Both must be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_end;
/// // Radius equal to the height: F = 0.381966011250105, within 1e-14.
/// let f = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.381_966_011_250_105).abs() < 1e-14);
/// ```
pub fn cylinder_end_to_end<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let (x, _, den) = common_parts(r, h);
    finite_value(T::TWO * x * x / den)
}

/// The view factor from one end disk of a closed right circular cylinder to its side.
///
/// Radius `r` and height `h`. With the common parts of [`cylinder_end_to_end`],
/// `F = (1 + s) / den`, which is `1` minus end-to-end without a subtraction: a long
/// cylinder (small `r / h`) keeps a result near `1`, and a flat one keeps a small
/// positive result. The two lengths share one unit. Both must be finite and greater
/// than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::cylinder_end_to_side;
/// // Radius equal to the height: F = 0.618033988749895, within 1e-14.
/// let f = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.618_033_988_749_895).abs() < 1e-14);
/// ```
pub fn cylinder_end_to_side<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let (_, s, den) = common_parts(r, h);
    finite_value((T::ONE + s) / den)
}

/// The view factor from the side of a closed right circular cylinder to one end disk.
///
/// Radius `r` and height `h` (`R = r / h`). Reciprocity with the end area `pi r^2` and
/// the side area `2 pi r h` gives `F = (R / 2)` times [`cylinder_end_to_side`], evaluated
/// as `(x * 0.5) * ((1 + s) / den)`. The two lengths share one unit. Both must be finite
/// and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_end;
/// // Radius equal to the height: F = 0.309016994374947, within 1e-14.
/// let f = cylinder_side_to_end(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.309_016_994_374_947).abs() < 1e-14);
/// ```
pub fn cylinder_side_to_end<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let (x, s, den) = common_parts(r, h);
    finite_value((x * T::from_f64(0.5)) * ((T::ONE + s) / den))
}

/// The view factor from the side of a closed right circular cylinder to itself.
///
/// Radius `r` and height `h` (`x = r / h`). The summation rule says this is
/// `1 - 2` times [`cylinder_side_to_end`]. That difference cancels when the cylinder is
/// flat, so the function uses `delta = 1 / (s + 2 x)` (equal to `s - 2 x`) and
/// `F = ((1 + x) + delta * (1 - x)) / den`. The two lengths share one unit. Both must
/// be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::cylinder_side_to_self;
/// // Radius equal to the height: F = 0.381966011250105, within 1e-14.
/// let f = cylinder_side_to_self(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.381_966_011_250_105).abs() < 1e-14);
/// ```
pub fn cylinder_side_to_self<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let (x, s, den) = common_parts(r, h);
    let delta = T::ONE / (s + T::TWO * x);
    finite_value(((T::ONE + x) + delta * (T::ONE - x)) / den)
}
