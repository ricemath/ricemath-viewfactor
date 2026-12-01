//! A differential plane element to a finite surface.
//!
//! The four view factors are a parallel rectangle (the normal through one corner), a
//! perpendicular rectangle, a coaxial disk and a sphere. Status: implemented (spec
//! `spec/element_views.yaml`). Each closed form is evaluated in the operation order the
//! fixture tolerances were measured for: positive terms, with `hypot` in place of a sum of
//! squares, so a small or far target does not cancel.

use crate::error::{Error, check_positive, finite_value, require};
use crate::float::Float;

/// The view factor from a differential plane element to a parallel rectangle `a` by `b`
/// at the distance `c`. The normal of the element goes through one corner of the rectangle.
///
/// With `X = a / c` and `Y = b / c`,
///
/// ```text
/// F = (X / sqrt(1 + X^2) * atan(Y / sqrt(1 + X^2))
///    + Y / sqrt(1 + Y^2) * atan(X / sqrt(1 + Y^2))) / (2 pi)
/// ```
///
/// The square roots are `hypot(1, X)` and `hypot(1, Y)`. The three lengths are in one unit;
/// only their ratios count. `a`, `b` and `c` must each be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::element_views::element_to_parallel_rectangle;
/// // A unit square at distance 1, the normal through one corner: F = 0.13853...
/// let f = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.138_531_605_994_893).abs() < 1e-14);
/// ```
pub fn element_to_parallel_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_positive("c", c)?;
    let x = a / c;
    let y = b / c;
    let sx = T::ONE.hypot(x);
    let sy = T::ONE.hypot(y);
    let term_x = (x / sx) * (y / sx).atan();
    let term_y = (y / sy) * (x / sy).atan();
    finite_value((term_x + term_y) / (T::TWO * T::PI))
}

/// The view factor from a differential plane element to a perpendicular rectangle.
///
/// The element is at the origin with its normal on +z. The rectangle lies in the plane
/// `y = c` with `0 <= x <= a` and `0 <= z <= b`: one edge of length `a` lies in the plane
/// of the element, and its first corner is at the foot of the perpendicular from the
/// element.
///
/// With `X = a / c`, `Y = b / c` and `s = hypot(1, Y)`, the catalogue form
/// `(atan X - atan(X / s) / s) / (2 pi)` cancels when the rectangle is low (`b` small).
/// The same value, as a sum of two positive terms with `u = s - 1 = Y^2 / (1 + s)`, is
///
/// ```text
/// F = (atan(X u / (s + X^2)) + atan(X / s) * (u / s)) / (2 pi)
/// ```
///
/// The three lengths are in one unit; only their ratios count. `a`, `b` and `c` must each
/// be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::element_views::element_to_perpendicular_rectangle;
/// // A unit square in a perpendicular plane, its near edge one unit from the element.
/// let f = element_to_perpendicular_rectangle(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.055_734_197_002_553_5).abs() < 1e-14);
/// ```
pub fn element_to_perpendicular_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_positive("c", c)?;
    let x = a / c;
    let y = b / c;
    let s = T::ONE.hypot(y);
    let u = (y * y) / (T::ONE + s);
    let term_u = ((x * u) / (s + x * x)).atan();
    let term_s = (x / s).atan() * (u / s);
    finite_value((term_u + term_s) / (T::TWO * T::PI))
}

/// The view factor from a differential plane element to a parallel disk of radius `r`
/// whose axis goes through the element, at the distance `h`.
///
/// With `R = r / h`, `F = R^2 / (1 + R^2)`. The two lengths are in one unit; only their
/// ratio counts. `r` and `h` must each be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
/// this order, names `"r"`, `"h"`). [`Error::NoValue`] when a ratio of the inputs overflows
/// the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::element_views::element_to_coaxial_disk;
/// // Equal radius and distance: F = 1/2.
/// let f = element_to_coaxial_disk(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
pub fn element_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let x = r / h;
    let t = x * x;
    finite_value(t / (T::ONE + t))
}

/// The view factor from a differential plane element to a sphere of radius `r` whose
/// center lies on the normal of the element, at the center distance `d`.
///
/// `F = (r / d)^2`. The element must lie outside the sphere (`d > r`). The two lengths are
/// in one unit; only their ratio counts. `r` and `d` must each be finite and greater than 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `d` is not finite and greater than 0 (checked in
/// this order, names `"r"`, `"d"`), or when `d` is not greater than `r` (name `"d"`).
/// [`Error::NoValue`] when a ratio of the inputs overflows the float type.
///
/// # Example
///
/// ```
/// use ricemath_viewfactor::element_views::element_to_sphere;
/// // A sphere of radius 1 whose center is 2 from the element: F = 1/4.
/// let f = element_to_sphere(1.0_f64, 2.0).unwrap();
/// assert!((f - 0.25).abs() < 1e-15);
/// ```
pub fn element_to_sphere<T: Float>(r: T, d: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("d", d)?;
    require(d > r, "d", "must be greater than r")?;
    let t = r / d;
    finite_value(t * t)
}
