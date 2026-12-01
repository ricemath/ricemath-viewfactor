//! A sphere to a coaxial disk, to a rectangle, and concentric spheres.
//!
//! Status: implemented (spec `spec/sphere_views.yaml`). A sphere sees a surface with the
//! fraction of the solid angle that the surface subtends at its center, over `4 pi`. The
//! outer-to-self view factor of concentric spheres is `1 - (r_inner / r_outer)^2` by the
//! summation rule; it is not a function of this module.

use crate::error::{Error, check_positive, finite_value, require};
use crate::float::Float;

/// The view factor from a sphere to a coaxial disk of radius `r`.
///
/// The axis of the disk goes through the center of the sphere. `h` is the distance from
/// the center to the plane of the disk. The radius of the sphere does not count, and the
/// sphere does not cut the plane of the disk.
///
/// With `R = r / h` and `s = sqrt(1 + R^2)`, the catalogue form
/// `(1 - 1 / sqrt(1 + R^2)) / 2` cancels for a small disk. The function evaluates the same
/// value without that cancellation:
///
/// ```text
/// x = r / h
/// s = sqrt(1 + x * x)
/// f = x * x / (s * (1 + s)) * 1/2
/// ```
///
/// For a small disk the result is close to `R^2 / 4`. The two lengths are in one unit;
/// only their ratio counts.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
/// this order, names `"r"` and `"h"`). [`Error::NoValue`] when a ratio of the inputs
/// overflows the float type.
///
/// # Example
///
/// ```
/// // A disk of radius 1 at distance 1: F = 0.14644...
/// let f = ricemath_viewfactor::sphere_views::sphere_to_coaxial_disk(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.146_446_609_406_726_24).abs() < 1e-15);
/// ```
pub fn sphere_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    let x = r / h;
    let s = (T::ONE + x * x).sqrt();
    finite_value(x * x / (s * (T::ONE + s)) * T::from_f64(0.5))
}

/// The view factor from a sphere to a rectangle `a` by `b`.
///
/// The center of the sphere is on the normal through one corner of the rectangle, at the
/// distance `h` from the plane. Four such rectangles around the foot of the normal make
/// the rectangle that has the foot at its center.
///
/// With `X = a / h` and `Y = b / h` the form is
/// `atan(X Y / sqrt(1 + X^2 + Y^2)) / (4 pi)`, evaluated in this order:
///
/// ```text
/// x = a / h
/// y = b / h
/// f = atan((x * y) / sqrt((1 + x * x) + y * y)) / (4 * pi)
/// ```
///
/// The three lengths are in one unit; only their ratios count.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `h` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"` and `"h"`). [`Error::NoValue`] when a ratio of the
/// inputs overflows the float type.
///
/// # Example
///
/// ```
/// // A unit square with the center on the normal through one corner, at distance 1:
/// // F = 1/24.
/// let f = ricemath_viewfactor::sphere_views::sphere_to_rectangle_corner(1.0_f64, 1.0, 1.0)
///     .unwrap();
/// assert!((f - 1.0 / 24.0).abs() < 1e-15);
/// ```
pub fn sphere_to_rectangle_corner<T: Float>(a: T, b: T, h: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_positive("h", h)?;
    let x = a / h;
    let y = b / h;
    let s = ((T::ONE + x * x) + y * y).sqrt();
    finite_value(((x * y) / s).atan() / (T::from_f64(4.0) * T::PI))
}

/// The view factor from an outer sphere of radius `r_outer` to a concentric inner sphere
/// of radius `r_inner`.
///
/// The inner sphere sees the outer sphere with view factor 1, so reciprocity gives
/// `(r_inner / r_outer)^2`. The function evaluates that square in this order:
///
/// ```text
/// t = r_inner / r_outer
/// f = t * t
/// ```
///
/// The two radii are in one unit; only their ratio counts.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r_inner` or `r_outer` is not finite and greater than 0
/// (checked in this order, names `"r_inner"` and `"r_outer"`), or when `r_outer` is not
/// greater than `r_inner` (name `"r_outer"`). [`Error::NoValue`] when a ratio of the
/// inputs overflows the float type.
///
/// # Example
///
/// ```
/// // Radii 1 and 2: F = (1/2)^2 = 0.25.
/// let f = ricemath_viewfactor::sphere_views::concentric_spheres(1.0_f64, 2.0).unwrap();
/// assert!((f - 0.25).abs() < 1e-15);
/// ```
pub fn concentric_spheres<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error> {
    check_positive("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    let t = r_inner / r_outer;
    finite_value(t * t)
}
