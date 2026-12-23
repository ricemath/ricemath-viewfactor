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

use crate::error::{Error, check_positive, finite_value, require};
use crate::float::Float;

/// Validate radius then height before forming the shared cylinder terms.
/// `x = r / h`, `s = sqrt(1 + (2 x)^2)` and `den = (1 + 2 x^2) + s`.
fn common_parts<T: Float>(r: T, h: T) -> Result<(T, T, T), Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let x = r / h;
    let tr = T::TWO * x;
    let s = (T::ONE + tr * tr).sqrt();
    let den = (T::ONE + T::TWO * x * x) + s;
    Ok((x, s, den))
}

/// The view factor from one end disk of a closed right circular cylinder to the other.
/// Use it for a can-shaped oven, tank or cavity.
///
/// Radius `r` and height `h` (`R = r / h`). This is the equal coaxial disks,
/// `F = 2 R^2 / ((1 + 2 R^2) + sqrt(1 + 4 R^2))`, evaluated as `2 x^2 / den` with
/// `x = r / h`, `s = sqrt(1 + (2 x)^2)` and `den = (1 + 2 x^2) + s`. The two lengths
/// share one unit; only their ratio counts. Both must be finite and greater than 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for radiation between the two end disks of a closed cylinder; use
/// [`crate::coaxial_disks`] for disks with unequal radii.
/// `r` is the radius and `h` the axial height, both finite and positive in one length unit.
/// Use the radius, not the diameter; zero height is outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cylinder_end_to_end;
/// // Radius equal to the height: F = 0.381966011250105, within 1e-14.
/// let f = cylinder_end_to_end(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.381_966_011_250_105).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Call [`cylinder_end_to_side`] for the rest of the end's view: the two results add up to 1.
/// Use [`coaxial_disks`](crate::coaxial_disks) when the two disks have different radii.
/// Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`cylinder_end_to_side`] gives the rest of an end's view.
/// [`crate::coaxial_disks`] accepts different source and target radii.
pub fn cylinder_end_to_end<T: Float>(r: T, h: T) -> Result<T, Error> {
    let (x, _, den) = common_parts(r, h)?;
    finite_value(T::TWO * x * x / den)
}

/// The view factor from one end disk of a closed right circular cylinder to its side.
/// Use it when you need the share of an end that reaches the wall.
///
/// Radius `r` and height `h`. With the common parts of [`cylinder_end_to_end`],
/// `F = (1 + s) / den`, which is `1` minus end-to-end without a subtraction: a long
/// cylinder (small `r / h`) keeps a result near `1`, and a flat one keeps a small
/// positive result. The two lengths share one unit. Both must be finite and greater
/// than 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for radiation from one end disk to the entire curved side of a closed cylinder.
/// Use [`cylinder_side_to_end`] for the reverse direction.
/// Radius `r` and axial height `h` must be finite and positive in one length unit.
/// Do not mix radius and diameter or include an end disk in the side area.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cylinder_end_to_side;
/// // Radius equal to the height: F = 0.618033988749895, within 1e-14.
/// let f = cylinder_end_to_side(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.618_033_988_749_895).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Add [`cylinder_end_to_end`] to get 1. Use [`cylinder_side_to_end`] for the reverse
/// direction. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`cylinder_end_to_end`] gives the other part of an end's view.
/// [`cylinder_side_to_end`] reverses the direction using reciprocity.
pub fn cylinder_end_to_side<T: Float>(r: T, h: T) -> Result<T, Error> {
    let (_, s, den) = common_parts(r, h)?;
    finite_value((T::ONE + s) / den)
}

/// The view factor from the side of a closed right circular cylinder to one end disk.
/// Use it when you know the end-to-side value and need the reverse direction.
///
/// Radius `r` and height `h` (`R = r / h`). Reciprocity with the end area `pi r^2` and
/// the side area `2 pi r h` gives `F = (R / 2)` times [`cylinder_end_to_side`], evaluated
/// as `(x * 0.5) * ((1 + s) / den)`. The two lengths share one unit. Both must be finite
/// and greater than 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for radiation from the entire curved side to one end disk of a closed cylinder.
/// Use [`cylinder_end_to_side`] for radiation emitted by the end instead.
/// Radius `r` and axial height `h` must be finite and positive in one length unit.
/// The result is for one end, not both; do not supply a diameter as `r`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cylinder_side_to_end;
/// // Radius equal to the height: F = 0.309016994374947, within 1e-14.
/// let f = cylinder_side_to_end(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.309_016_994_374_947).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Start from [`cylinder_end_to_side`]. Use [`cylinder_side_to_self`] for the rest of the
/// side's view, and [`reciprocity`](crate::reciprocity) for the general rule. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`cylinder_end_to_side`] gives the reverse direction.
/// [`cylinder_side_to_self`] gives the side's view of itself.
pub fn cylinder_side_to_end<T: Float>(r: T, h: T) -> Result<T, Error> {
    let (x, s, den) = common_parts(r, h)?;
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for the curved side's view of itself inside a closed cylinder.
/// Use [`cylinder_side_to_end`] for its view of one end disk instead.
/// Radius `r` and axial height `h` must be finite and positive in one length unit.
/// This is an interior view factor; do not use it for the convex exterior side.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0, checked in
/// that order (names `"r"` and `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::cylinder_side_to_self;
/// // Radius equal to the height: F = 0.381966011250105, within 1e-14.
/// let f = cylinder_side_to_self(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.381_966_011_250_105).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Compare it with [`cylinder_side_to_end`], which it uses in the sum.
/// [`summation_remainder`](crate::summation_remainder) does the same sum for any enclosure.
/// Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`cylinder_side_to_end`] gives each of the side's two end contributions.
/// [`crate::summation_remainder`] computes a missing enclosure contribution from known factors.
pub fn cylinder_side_to_self<T: Float>(r: T, h: T) -> Result<T, Error> {
    let (x, s, den) = common_parts(r, h)?;
    let delta = T::ONE / (s + T::TWO * x);
    finite_value(((T::ONE + x) + delta * (T::ONE - x)) / den)
}

/// Finite coaxial cylinders: normalize, form A/B/D, then evaluate F21 and F22.
/// f32 uses f64 intermediates, rounded before reciprocity and the enclosure sum.
/// acos(x/y) is atan2(sqrt(y*y-x*x), x); factored roots avoid lost endpoints.
fn coaxial_parts<T: Float>(r_inner: T, r_outer: T, l: T) -> Result<(T, T, T), Error> {
    check_positive("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    check_positive("l", l)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    finite_value(r_outer / r_inner)?;
    finite_value(l / r_inner)?;
    if T::MANTISSA_DIGITS < 53 {
        let (r, f21, f22) = coaxial_parts(r_inner.to_f64(), r_outer.to_f64(), l.to_f64())?;
        return Ok((T::from_f64(r), T::from_f64(f21), T::from_f64(f22)));
    }
    let r = r_outer / r_inner;
    let l = l / r_inner;
    let gap = (r - T::ONE) * (r + T::ONE);
    let a = l * l + gap;
    let b = l * l - gap;
    let d = ((l * l + (r - T::ONE) * (r - T::ONE)) * (l * l + (r + T::ONE) * (r + T::ONE))).sqrt();
    let w = gap.sqrt();
    let f21 = T::ONE / r
        - ((T::TWO * l * w).atan2(b)
            - (d * (w * d).atan2(b) + b * (T::ONE / r).asin() - T::PI * a * T::HALF)
                / (T::TWO * l))
            / (T::PI * r);
    let h = l / (T::TWO * r);
    let q = (T::ONE + h * h).sqrt();
    let f22 = T::TWO / T::PI
        * (T::PI * T::HALF * (T::ONE + h - q) - (h * r).atan2(w) / r - h * (T::ONE / r).asin()
            + q * h.atan2(q * w));
    Ok((r, f21, f22))
}

/// The view factor from the concave outer side to the convex inner side of equal-length coaxial cylinders.
///
/// Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Supply finite positive radii and common length in one unit, with `r_outer > r_inner`.
/// The enclosure has two annular ends; the inner cylinder blocks outer self-view.
/// # Errors
/// [`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
/// [`Error::NoValue`] if the closed-form result is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_inner;
/// let f = coaxial_cylinders_outer_to_inner(1.0_f64, 2.0, 1.0).unwrap();
/// assert!((0.0..=1.0).contains(&f));
/// ```
/// # See also
/// [`coaxial_cylinders_outer_to_inner`], [`coaxial_cylinders_outer_to_self`].
pub fn coaxial_cylinders_outer_to_inner<T: Float>(
    r_inner: T,
    r_outer: T,
    l: T,
) -> Result<T, Error> {
    let (_, f21, _) = coaxial_parts(r_inner, r_outer, l)?;
    finite_value(f21)
}

/// The view factor from the convex inner side to the concave outer side of equal-length coaxial cylinders.
///
/// Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Supply finite positive radii and common length in one unit, with `r_outer > r_inner`.
/// The enclosure has two annular ends; the inner cylinder blocks outer self-view.
/// # Errors
/// [`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
/// [`Error::NoValue`] if the closed-form result is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_inner_to_outer;
/// let f = coaxial_cylinders_inner_to_outer(1.0_f64, 2.0, 1.0).unwrap();
/// assert!((0.0..=1.0).contains(&f));
/// ```
/// # See also
/// [`coaxial_cylinders_outer_to_inner`], [`coaxial_cylinders_outer_to_self`].
pub fn coaxial_cylinders_inner_to_outer<T: Float>(
    r_inner: T,
    r_outer: T,
    l: T,
) -> Result<T, Error> {
    let (r, f21, _) = coaxial_parts(r_inner, r_outer, l)?;
    finite_value(r * f21)
}

/// The view factor from the concave outer side to itself of equal-length coaxial cylinders.
///
/// Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Supply finite positive radii and common length in one unit, with `r_outer > r_inner`.
/// The enclosure has two annular ends; the inner cylinder blocks outer self-view.
/// # Errors
/// [`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
/// [`Error::NoValue`] if the closed-form result is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_self;
/// let f = coaxial_cylinders_outer_to_self(1.0_f64, 2.0, 1.0).unwrap();
/// assert!((0.0..=1.0).contains(&f));
/// ```
/// # See also
/// [`coaxial_cylinders_outer_to_inner`], [`coaxial_cylinders_outer_to_self`].
pub fn coaxial_cylinders_outer_to_self<T: Float>(r_inner: T, r_outer: T, l: T) -> Result<T, Error> {
    let (_, _, f22) = coaxial_parts(r_inner, r_outer, l)?;
    finite_value(f22)
}

/// The view factor from the concave outer side to one end annulus of equal-length coaxial cylinders.
///
/// Arithmetic: `f32` inputs use `f64` intermediates, rounded to `f32` before reciprocity and the enclosure sum; `f64` inputs use `f64` arithmetic ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer`, `l` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Supply finite positive radii and common length in one unit, with `r_outer > r_inner`.
/// The enclosure has two annular ends; the inner cylinder blocks outer self-view.
/// # Errors
/// [`Error::InvalidInput`] for invalid lengths, checked in argument order, then radii order.
/// [`Error::NoValue`] if the closed-form result is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::cylinder_enclosure::coaxial_cylinders_outer_to_end;
/// let f = coaxial_cylinders_outer_to_end(1.0_f64, 2.0, 1.0).unwrap();
/// assert!((0.0..=1.0).contains(&f));
/// ```
/// # See also
/// [`coaxial_cylinders_outer_to_inner`], [`coaxial_cylinders_outer_to_self`].
pub fn coaxial_cylinders_outer_to_end<T: Float>(r_inner: T, r_outer: T, l: T) -> Result<T, Error> {
    let (_, f21, f22) = coaxial_parts(r_inner, r_outer, l)?;
    finite_value((T::ONE - f21 - f22) * T::HALF)
}
