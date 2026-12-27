//! A differential plane element to a finite surface.
//!
//! Parallel/perpendicular corner and offset rectangles, a coaxial disk and a sphere.
//! Offset forms extend the positive-term corner methods by signed superposition.

use crate::error::{
    Error, check_finite, check_non_negative, check_positive, finite_value, require,
};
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: Stokes' theorem changes the area integral of the kernel into a contour
/// integral. For a small element with the normal n and a polygon whose corner vectors from the
/// element are p_i, F = (1 / (2 pi)) sum over edges of a_i n.(p_i x p_(i+1)) / |p_i x p_(i+1)|,
/// a_i the angle between p_i and p_(i+1). Rectangle a by b above a corner at distance `c`, x =
/// a/c, y = b/c: the two edges that pass the normal line contribute zero (n.(p x p') = 0), the
/// other two give a_i = atan(y / sqrt(1 + x^2)) with the weight x / sqrt(1 + x^2), and the same
/// with x and y exchanged. So F = ((x / sqrt(1 + x^2)) atan(y / sqrt(1 + x^2)) + (y / sqrt(1 +
/// y^2)) atan(x / sqrt(1 + y^2))) / (2 pi).
///
/// # Usage
///
/// Use for a differential source with its normal through a corner of a parallel target.
/// Use [`crate::parallel_rectangles`] when the source is a finite rectangle.
/// Target side lengths `a`, `b` and perpendicular plane distance `c` must be finite,
/// positive lengths in one unit. The normal meets a corner, not the center;
/// zero side lengths or zero separation are outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::element_to_parallel_rectangle;
/// // A unit square at distance 1, the normal through one corner: F = 0.13853...
/// let f = element_to_parallel_rectangle(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.138_531_605_994_893).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`parallel_rectangles`](crate::parallel_rectangles) when the source is a whole
/// rectangle. Use [`element_to_perpendicular_rectangle`] for a target at a right angle.
/// Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`element_to_perpendicular_rectangle`] rotates the target plane.
/// [`crate::parallel_rectangles`] averages over a finite source rectangle.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_parallel_rectangle`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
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
/// Use it for a small spot on a floor and a wall.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: Stokes' theorem changes the area integral of the kernel into a contour
/// integral. For a small element with the normal n and a polygon whose corner vectors from the
/// element are p_i, F = (1 / (2 pi)) sum over edges of a_i n.(p_i x p_(i+1)) / |p_i x p_(i+1)|,
/// a_i the angle between p_i and p_(i+1). Rectangle in a plane perpendicular to the element, with
/// a corner at the foot of the normal at distance `c`, x = a/c, y = b/c: the contour sum reduces
/// to F = (atan(x) - atan(x / sqrt(1 + y^2)) / sqrt(1 + y^2)) / (2 pi). The code writes the
/// difference of the two terms without cancellation.
///
/// # Usage
///
/// Use for a differential source facing a rectangle in a perpendicular plane.
/// Use [`element_to_parallel_rectangle`] for a parallel target plane.
/// With the element normal along +z, target `0 <= x <= a`, `0 <= z <= b` lies at `y = c`.
/// Width `a`, height `b`, and offset `c` must be finite, positive lengths in one unit.
/// Do not treat `c` as a distance along the element normal; zero height is excluded.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
/// in this order, names `"a"`, `"b"`, `"c"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::element_to_perpendicular_rectangle;
/// // A unit square in a perpendicular plane, its near edge one unit from the element.
/// let f = element_to_perpendicular_rectangle(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.055_734_197_002_553_5).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`element_to_parallel_rectangle`] for a target that is parallel to the patch. Use
/// [`perpendicular_rectangles`](crate::perpendicular_rectangles) when the source is a rectangle
/// that shares an edge with the target. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`element_to_parallel_rectangle`] uses a parallel target plane.
/// [`crate::perpendicular_rectangles`] uses a finite source sharing an edge with the target.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_perpendicular_rectangle`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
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
/// Use it for a small sensor under a round lamp or window.
///
/// With `R = r / h`, `F = R^2 / (1 + R^2)`. The two lengths are in one unit; only their
/// ratio counts. `r` and `h` must each be finite and greater than 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A small
/// element on the axis at the height `h` below a disk of radius `r`, normal to the axis: cos(b) =
/// h / s for both ends of the ray, s^2 = h^2 + x^2. F = integral from 0 to r of 2 h^2 x / (h^2 +
/// x^2)^2 dx = r^2 / (r^2 + h^2), the square of the sine of the half angle of the disk.
///
/// # Usage
///
/// Use for a differential source on a disk's axis, with its normal toward the disk.
/// Use [`crate::coaxial_disks`] for a finite source disk.
/// Disk radius `r` and normal distance `h` to its plane must be finite and positive
/// in one length unit. Use a radius, not a diameter; `h = 0` is outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `h` is not finite and greater than 0 (checked in
/// this order, names `"r"`, `"h"`). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::element_to_coaxial_disk;
/// // Equal radius and distance: F = 1/2.
/// let f = element_to_coaxial_disk(1.0_f64, 1.0).unwrap();
/// assert!((f - 0.5).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`coaxial_disks`](crate::coaxial_disks) when the source is a whole disk. Use
/// [`sphere_to_coaxial_disk`](crate::sphere_to_coaxial_disk) when the source is a ball.
/// Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`crate::coaxial_disks`] averages over a finite source disk.
/// [`crate::sphere_to_coaxial_disk`] uses a spherical source.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_coaxial_disk`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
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
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `d` finite and > 0, `d > r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A sphere
/// of radius `r` at the distance `d`, element normal to its centre: the visible cap has the half
/// angle asin(r / d); the rays are the same as the rays to the tangent disk at that angle, so F =
/// sin^2(asin(r / d)) = (r / d)^2.
///
/// # Usage
///
/// Use for a differential source whose normal points at a sphere's center.
/// Use [`element_to_coaxial_disk`] for a planar circular target.
/// Radius `r` and center distance `d` must be finite, positive lengths in one unit,
/// with `d > r`. Measure `d` to the center, not the nearest surface;
/// a source touching or inside the sphere is outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `d` is not finite and greater than 0 (checked in
/// this order, names `"r"`, `"d"`), or when `d` is not greater than `r` (name `"d"`).
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::element_to_sphere;
/// // A sphere of radius 1 whose center is 2 from the element: F = 1/4.
/// let f = element_to_sphere(1.0_f64, 2.0).unwrap();
/// assert!((f - 0.25).abs() < 1e-15);
/// ```
///
/// # How it fits
///
/// Use [`element_to_coaxial_disk`] for a flat round target. Use
/// [`concentric_spheres`](crate::concentric_spheres) for a ball inside a ball. Background:
/// [sphere](https://en.wikipedia.org/wiki/Sphere).
///
/// # See also
///
/// [`element_to_coaxial_disk`] uses a disk target along the normal.
/// [`crate::concentric_spheres`] uses an enclosing spherical source.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_sphere`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn element_to_sphere<T: Float>(r: T, d: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("d", d)?;
    require(d > r, "d", "must be greater than r")?;
    let t = r / d;
    finite_value(t * t)
}

fn signed_corner<T: Float>(a: T, b: T, c: T, perpendicular: bool) -> Result<T, Error> {
    if a == T::ZERO || b == T::ZERO {
        return Ok(T::ZERO);
    }
    let value = if perpendicular {
        element_to_perpendicular_rectangle(a.abs(), b, c)?
    } else {
        element_to_parallel_rectangle(a.abs(), b.abs(), c)?
    };
    Ok(value * (a / a.abs()) * (b / b.abs()))
}

/// View factor from the origin, normal +z, to a rectangle in the plane `z = c`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `x0 < x1`, `y0 < y1` (any sign), `c > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: Stokes' theorem changes the area integral of the kernel into a contour
/// integral. For a small element with the normal n and a polygon whose corner vectors from the
/// element are p_i, F = (1 / (2 pi)) sum over edges of a_i n.(p_i x p_(i+1)) / |p_i x p_(i+1)|,
/// a_i the angle between p_i and p_(i+1). The integral is additive over area. A rectangle [x0,
/// x1] x [y0, y1] at the height `c` is the signed sum of four corner rectangles: F = F(x1, y1) -
/// F(x0, y1) - F(x1, y0) + F(x0, y0), each corner term the closed form of
/// `element_to_parallel_rectangle` with a = |x|, b = |y| and the sign of its coordinates (a
/// corner term is odd in its sign).
///
/// # Usage
/// Give the rectangle bounds `x0..x1`, `y0..y1` (any sign) and the height `c` above the element.
/// Sum: `C(x1,y1,c)-C(x0,y1,c)-C(x1,y0,c)+C(x0,y0,c)`, with C the parallel corner form odd in x/y.
/// Lengths share one unit; signed corners keep the stable corner order but can cancel.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, `x0>=x1`, `y0>=y1`, or `c<=0`, in argument order.
/// [`Error::NoValue`] for nonfinite intermediate arithmetic or a nonfinite result.
/// # Examples
/// ```
/// use ricemath_viewfactor::element_views::element_to_parallel_rectangle_offset;
/// let f = element_to_parallel_rectangle_offset(-1.0_f64, 1.0, -1.0, 1.0, 1.0).unwrap();
/// assert!(f > 0.5 && f < 1.0);
/// ```
/// # See also
/// [`element_to_perpendicular_rectangle_offset`] for a rectangle facing the element sideways.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_parallel_rectangle_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn element_to_parallel_rectangle_offset<T: Float>(
    x0: T,
    x1: T,
    y0: T,
    y1: T,
    c: T,
) -> Result<T, Error> {
    check_finite("x0", x0)?;
    check_finite("x1", x1)?;
    require(x0 < x1, "x1", "must be greater than x0")?;
    check_finite("y0", y0)?;
    check_finite("y1", y1)?;
    require(y0 < y1, "y1", "must be greater than y0")?;
    check_positive("c", c)?;
    let corner = |a, b| signed_corner(a, b, c, false);
    finite_value(corner(x1, y1)? - corner(x0, y1)? - corner(x1, y0)? + corner(x0, y0)?)
}

/// View factor from the origin, normal +z, to a rectangle facing it in `x = d > 0`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `d > 0`, `y0 < y1` (any sign), `0 <= z0 < z1`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: Stokes' theorem changes the area integral of the kernel into a contour
/// integral. For a small element with the normal n and a polygon whose corner vectors from the
/// element are p_i, F = (1 / (2 pi)) sum over edges of a_i n.(p_i x p_(i+1)) / |p_i x p_(i+1)|,
/// a_i the angle between p_i and p_(i+1). The integral is additive over area: the rectangle [y0,
/// y1] x [z0, z1] at the distance `d` is the signed sum of four corner rectangles, F = F(y1, z1)
/// - F(y0, z1) - F(y1, z0) + F(y0, z0), each term the closed form of
/// `element_to_perpendicular_rectangle` (with the sign of its coordinates).
///
/// # Usage
/// Give the distance `d` to the plane, then the bounds `y0..y1` (any sign) and `z0..z1` (`z0>=0`).
/// Sum: `C(y1,z1,d)-C(y0,z1,d)-C(y1,z0,d)+C(y0,z0,d)`, with C the perpendicular corner form odd in y.
/// Lengths share one unit; signed corners keep the stable corner order but can cancel.
/// # Errors
/// [`Error::InvalidInput`] for nonfinite inputs, `d<=0`, `y0>=y1`, `z0<0` or `z0>=z1`, in argument order.
/// Ordering errors name `y1` or `z1`. [`Error::NoValue`] for nonfinite arithmetic.
/// # Examples
/// ```
/// use ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_offset;
/// let f = element_to_perpendicular_rectangle_offset(1.0_f64, -1.0, 1.0, 0.0, 1.0).unwrap();
/// assert!(f > 0.0 && f < 0.5);
/// ```
/// # See also
/// [`element_to_parallel_rectangle_offset`] for a rectangle parallel to the element.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_perpendicular_rectangle_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn element_to_perpendicular_rectangle_offset<T: Float>(
    d: T,
    y0: T,
    y1: T,
    z0: T,
    z1: T,
) -> Result<T, Error> {
    check_positive("d", d)?;
    check_finite("y0", y0)?;
    check_finite("y1", y1)?;
    require(y0 < y1, "y1", "must be greater than y0")?;
    check_non_negative("z0", z0)?;
    check_finite("z1", z1)?;
    require(z0 < z1, "z1", "must be greater than z0")?;
    let corner = |a, b| signed_corner(a, b, d, true);
    finite_value(corner(y1, z1)? - corner(y0, z1)? - corner(y1, z0)? + corner(y0, z0)?)
}

fn offset_parts<T: Float>(r: T, h: T, e: T) -> (T, T, T) {
    let q = h * h + e * e;
    let a = if h > e {
        e * e + (h - r) * (h + r)
    } else {
        h * h + (e - r) * (e + r)
    };
    let s = h.hypot(r - e) * h.hypot(r + e);
    (q, a, s)
}

/// View factor to a parallel disk of radius `r`, height `h`, and axis offset `e`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `r > 0`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Element at
/// the distance `e` from the axis of a disk of radius `r` at the height `h`. The contour integral
/// around the circle gives F = (1 - a / S) / 2 with a = h^2 + e^2 - r^2 and S = sqrt((h^2 + e^2 +
/// r^2)^2 - 4 e^2 r^2) = sqrt(h^2 + (r - e)^2) sqrt(h^2 + (r + e)^2). Check: e = 0 gives a = h^2
/// - r^2, S = h^2 + r^2, F = r^2 / (r^2 + h^2), the coaxial result. Because S^2 - a^2 = 4 r^2
/// h^2, the code uses the form 2 r^2 h^2 / (S (S + a)), which has no cancellation when a / S is
/// near 1.
///
/// # Usage
/// All lengths use one unit; `r,h > 0`, `e >= 0`, and all inputs are finite.
/// Divide lengths by their maximum before squaring. Evaluate `a=q-r²`,
/// `q=h²+e²`, as `e²+(h-r)*(h+r)` when `h>e`, otherwise
/// `h²+(e-r)*(e+r)`, and set
/// `s=hypot(h,r-e)*hypot(h,r+e)`. For `a>=0`, use
/// `2*r²*h²/(s*(s+a))`; otherwise use `(1-a/s)/2`.
/// # Errors
/// Invalid inputs give [`Error::InvalidInput`] in argument order; nonfinite
/// arithmetic gives [`Error::NoValue`]. Results are not clamped.
/// # Examples
/// ```
/// use ricemath_viewfactor::element_views::element_to_parallel_disk_offset;
/// let f = element_to_parallel_disk_offset(1.0_f64, 1.0, 0.0)?;
/// assert!((f - 0.5).abs() < 1e-14);
/// # Ok::<(), ricemath_viewfactor::Error>(())
/// ```
/// # See also
/// [`element_to_coaxial_disk`], [`element_to_parallel_annulus_offset`].
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_parallel_disk_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn element_to_parallel_disk_offset<T: Float>(r: T, h: T, e: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("h", h)?;
    check_finite("e", e)?;
    require(e >= T::ZERO, "e", "must be at least 0")?;
    let scale = if r > h { r } else { h };
    let scale = if e > scale { e } else { scale };
    let (r, h, e) = (r / scale, h / scale, e / scale);
    let (_, a, s) = offset_parts(r, h, e);
    finite_value(if a >= T::ZERO {
        T::TWO * r * r * h * h / (s * (s + a))
    } else {
        (T::ONE - a / s) * T::HALF
    })
}

/// View factor to a parallel annulus with radii `r_inner < r_outer` and offset `e`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `0 < r_inner < r_outer`, `h > 0`, `e >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. The factor
/// is additive over the receiver: annulus = outer disk (`r_outer`) less inner disk (`r_inner`),
/// each the result of `element_to_parallel_disk_offset` at the distance `e` and the height `h`.
/// The code writes both in the form 2 r^2 h^2 / (S (S + a)) and subtracts.
///
/// # Usage
/// Radii and height are finite and positive, offset finite and nonnegative.
/// Normalize by `max(r_outer,h,e)`. For `u=ri²`, `v=ro²`, `q=h²+e²`,
/// `ai=q-u`, `ao=q-v`, compute these differences and roots `si,so`
/// with the disk method, preserving accuracy at each rim.
/// If `ai>=0>=ao`, use `d/(2*(si+so))*(1-ai/si*ao/so+4*h²*q/si/so)`.
/// All terms in the parentheses are nonnegative. Otherwise use
/// `2*h²*(d/si)*((ai*q+u*ao)/(ai*so+ao*si))/so`,
/// where `d=((r_outer-r_inner)/scale)*(ro+ri)` preserves the radius gap.
/// This is the rationalized disk difference; its sums have terms of one sign.
/// # Errors
/// [`Error::InvalidInput`] checks arguments in order, including the outer radius
/// ordering before height. Nonfinite arithmetic gives [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_viewfactor::element_views::element_to_parallel_annulus_offset;
/// let f = element_to_parallel_annulus_offset(0.5_f64, 1.0, 1.0, 0.0)?;
/// assert!((f - 0.3).abs() < 1e-14);
/// # Ok::<(), ricemath_viewfactor::Error>(())
/// ```
/// # See also
/// [`element_to_parallel_disk_offset`] for the inner and outer disks.
///
/// # References
/// - Method: `docs/methods/element_views.md#element_to_parallel_annulus_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn element_to_parallel_annulus_offset<T: Float>(
    r_inner: T,
    r_outer: T,
    h: T,
    e: T,
) -> Result<T, Error> {
    check_positive("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    check_positive("h", h)?;
    check_finite("e", e)?;
    require(e >= T::ZERO, "e", "must be at least 0")?;
    let scale = if r_outer > h { r_outer } else { h };
    let scale = if e > scale { e } else { scale };
    let (ri, ro, h, e) = (r_inner / scale, r_outer / scale, h / scale, e / scale);
    let (q, ai, si) = offset_parts(ri, h, e);
    let (_, ao, so) = offset_parts(ro, h, e);
    let d = ((r_outer - r_inner) / scale) * (ro + ri);
    finite_value(if ai >= T::ZERO && ao <= T::ZERO {
        T::HALF
            * (d / (si + so))
            * (T::ONE - (ai / si) * (ao / so) + T::TWO * T::TWO * h * h * (q / si) / so)
    } else {
        T::TWO * h * h * (d / si) * ((ai * q + ri * ri * ao) / (ai * so + ao * si)) / so
    })
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// The derivatives use the closed forms of the plain functions with a value-with-derivatives
// type. A branch of the plain code that only chooses a numerically stable form of one
// analytic function (`h > e`, `a >= 0`, the ties of the scale) changes no derivative, so it
// is not a seam. The corners `x = 0` or `y = 0` of the offset forms are continuous (the
// corner function is odd and smooth), so they are not seams either.

use crate::uncertain::{D, uncertain_fn};

fn all_positive<const N: usize>(_x: &[f64; N]) -> [(f64, f64); N] {
    [(0.0, f64::INFINITY); N]
}

fn rect_parallel_d<const N: usize>(a: D<N>, b: D<N>, c: D<N>) -> D<N> {
    let one = D::c(1.0);
    let (x, y) = (a / c, b / c);
    let sx = (one + x * x).sqrt();
    let sy = (one + y * y).sqrt();
    let term_x = (x / sx) * (y / sx).atan();
    let term_y = (y / sy) * (x / sy).atan();
    (term_x + term_y) / D::c(2.0 * core::f64::consts::PI)
}

fn rect_perpendicular_d<const N: usize>(a: D<N>, b: D<N>, c: D<N>) -> D<N> {
    let one = D::c(1.0);
    let (x, y) = (a / c, b / c);
    let s = (one + y * y).sqrt();
    let u = (y * y) / (one + s);
    let term_u = ((x * u) / (s + x * x)).atan();
    let term_s = (x / s).atan() * (u / s);
    (term_u + term_s) / D::c(2.0 * core::f64::consts::PI)
}

/// The signed corner function with derivatives; at `a = 0` or `b = 0` the one-sided
/// derivative of the odd, smooth corner function.
fn signed_corner_d<const N: usize>(a: D<N>, b: D<N>, c: D<N>, perpendicular: bool) -> D<N> {
    let sa = if a.v < 0.0 { -1.0 } else { 1.0 };
    let sb = if b.v < 0.0 { -1.0 } else { 1.0 };
    let fa = D::c(sa) * a;
    if perpendicular {
        rect_perpendicular_d(fa, b, c) * D::c(sa)
    } else {
        rect_parallel_d(fa, D::c(sb) * b, c) * D::c(sa * sb)
    }
}

fn grad_parallel_rectangle(x: &[f64; 3]) -> [f64; 3] {
    rect_parallel_d(D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2)).g
}

fn grad_perpendicular_rectangle(x: &[f64; 3]) -> [f64; 3] {
    rect_perpendicular_d(D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2)).g
}

fn grad_coaxial_disk(x: &[f64; 2]) -> [f64; 2] {
    let q = D::<2>::var(x[0], 0) / D::var(x[1], 1);
    let t = q * q;
    (t / (D::c(1.0) + t)).g
}

fn grad_sphere(x: &[f64; 2]) -> [f64; 2] {
    let q = D::<2>::var(x[0], 0) / D::var(x[1], 1);
    (q * q).g
}

fn sphere_limits(x: &[f64; 2]) -> [(f64, f64); 2] {
    [(0.0, x[1]), (x[0], f64::INFINITY)]
}

fn grad_parallel_rectangle_offset(x: &[f64; 5]) -> [f64; 5] {
    let [a0, a1, a2, a3, a4] = *x;
    let (x0, x1, y0, y1, c) = (
        D::<5>::var(a0, 0),
        D::var(a1, 1),
        D::var(a2, 2),
        D::var(a3, 3),
        D::var(a4, 4),
    );
    let k = |a, b| signed_corner_d(a, b, c, false);
    (k(x1, y1) - k(x0, y1) - k(x1, y0) + k(x0, y0)).g
}

fn parallel_rectangle_offset_limits(x: &[f64; 5]) -> [(f64, f64); 5] {
    let n = f64::NEG_INFINITY;
    let p = f64::INFINITY;
    [(n, x[1]), (x[0], p), (n, x[3]), (x[2], p), (0.0, p)]
}

fn grad_perpendicular_rectangle_offset(x: &[f64; 5]) -> [f64; 5] {
    let [a0, a1, a2, a3, a4] = *x;
    let (d, y0, y1, z0, z1) = (
        D::<5>::var(a0, 0),
        D::var(a1, 1),
        D::var(a2, 2),
        D::var(a3, 3),
        D::var(a4, 4),
    );
    let k = |a, b| signed_corner_d(a, b, d, true);
    (k(y1, z1) - k(y0, z1) - k(y1, z0) + k(y0, z0)).g
}

fn perpendicular_rectangle_offset_limits(x: &[f64; 5]) -> [(f64, f64); 5] {
    let n = f64::NEG_INFINITY;
    let p = f64::INFINITY;
    [(0.0, p), (n, x[2]), (x[1], p), (0.0, x[4]), (x[3], p)]
}

/// The disk-offset factor with derivatives (the analytic function; no scaling).
fn disk_offset_d<const N: usize>(r: D<N>, h: D<N>, e: D<N>) -> D<N> {
    let q = h * h + e * e;
    let a = q - r * r;
    let dm = r - e;
    let sp = r + e;
    let s = (h * h + dm * dm).sqrt() * (h * h + sp * sp).sqrt();
    if a.v >= 0.0 {
        (D::c(2.0) * r * r * h * h) / (s * (s + a))
    } else {
        (D::c(1.0) - a / s) * D::c(0.5)
    }
}

fn grad_parallel_disk_offset(x: &[f64; 3]) -> [f64; 3] {
    disk_offset_d(D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2)).g
}

fn grad_parallel_annulus_offset(x: &[f64; 4]) -> [f64; 4] {
    let (ri, ro) = (D::var(x[0], 0), D::var(x[1], 1));
    let (h, e) = (D::var(x[2], 2), D::var(x[3], 3));
    (disk_offset_d(ro, h, e) - disk_offset_d(ri, h, e)).g
}

fn annulus_limits(x: &[f64; 4]) -> [(f64, f64); 4] {
    let p = f64::INFINITY;
    [(0.0, x[1]), (x[0], p), (0.0, p), (0.0, p)]
}

uncertain_fn! {
    /// [`element_to_parallel_rectangle`] with uncertain `a`, `b`, `c`.
    ///
    /// A warning `near_limit` names the first length that, plus or minus 2 standard deviations,
    /// reaches 0. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_parallel_rectangle_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_parallel_rectangle_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    element_to_parallel_rectangle_u, element_to_parallel_rectangle_propagate, 3,
    element_to_parallel_rectangle, grad_parallel_rectangle, all_positive, [a, b, c]
}

uncertain_fn! {
    /// [`element_to_perpendicular_rectangle`] with uncertain `a`, `b`, `c`. Limits as for
    /// [`element_to_parallel_rectangle_u`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_perpendicular_rectangle_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    element_to_perpendicular_rectangle_u, element_to_perpendicular_rectangle_propagate, 3,
    element_to_perpendicular_rectangle, grad_perpendicular_rectangle, all_positive, [a, b, c]
}

uncertain_fn! {
    /// [`element_to_coaxial_disk`] with uncertain `r` and `h`. `F = r^2 / (r^2 + h^2)`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_coaxial_disk_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_coaxial_disk_u(m(1.0_f64), m(1.0)).unwrap();
    /// assert!((f.value - 0.5).abs() < 1e-15);
    /// // dF/dr = 1/2 and dF/dh = -1/2 at r = h = 1
    /// assert!((f.std_dev - 0.01 * 0.5 * 2.0_f64.sqrt()).abs() < 1e-12);
    /// ```
    element_to_coaxial_disk_u, element_to_coaxial_disk_propagate, 2,
    element_to_coaxial_disk, grad_coaxial_disk, all_positive, [r, h]
}

uncertain_fn! {
    /// [`element_to_sphere`] with uncertain `r` and `d`. A warning `near_limit` names `d`
    /// when `d` minus 2 standard deviations reaches `r`, and `r` when `r` plus 2 standard
    /// deviations reaches `d`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_sphere_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let r = Measured::new(1.0_f64, 0.01).unwrap();
    /// let f = element_to_sphere_u(r, Measured::exact(2.0)).unwrap();
    /// assert!((f.value - 0.25).abs() < 1e-15);
    /// assert!((f.std_dev - 0.01 * 0.5).abs() < 1e-12);
    /// ```
    element_to_sphere_u, element_to_sphere_propagate, 2,
    element_to_sphere, grad_sphere, sphere_limits, [r, d]
}

uncertain_fn! {
    /// [`element_to_parallel_rectangle_offset`] with uncertain `x0`, `x1`, `y0`, `y1`, `c`.
    ///
    /// The corner at `x = 0` or `y = 0` is continuous with continuous slope, so it is no
    /// seam. A warning `near_limit` names a bound that reaches its partner or `c` that
    /// reaches 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_parallel_rectangle_offset_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_parallel_rectangle_offset_u(m(-1.0_f64), m(1.0), m(-1.0), m(1.0), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    element_to_parallel_rectangle_offset_u, element_to_parallel_rectangle_offset_propagate, 5,
    element_to_parallel_rectangle_offset, grad_parallel_rectangle_offset,
    parallel_rectangle_offset_limits, [x0, x1, y0, y1, c]
}

uncertain_fn! {
    /// [`element_to_perpendicular_rectangle_offset`] with uncertain `d`, `y0`, `y1`, `z0`, `z1`.
    ///
    /// `z0 = 0` is a domain boundary: the slope there is the one-sided slope, with the
    /// warning `near_limit`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_perpendicular_rectangle_offset_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_perpendicular_rectangle_offset_u(m(1.0_f64), m(-1.0), m(1.0), m(0.5), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    element_to_perpendicular_rectangle_offset_u, element_to_perpendicular_rectangle_offset_propagate, 5,
    element_to_perpendicular_rectangle_offset, grad_perpendicular_rectangle_offset,
    perpendicular_rectangle_offset_limits, [d, y0, y1, z0, z1]
}

uncertain_fn! {
    /// [`element_to_parallel_disk_offset`] with uncertain `r`, `h`, `e`.
    ///
    /// The branches `h > e` and `a >= 0` of the plain code are algebraic forms of one
    /// function, so they are no seams. A warning `near_limit` names an input that reaches 0
    /// (`e` is allowed to be 0).
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_parallel_disk_offset_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_parallel_disk_offset_u(m(1.0_f64), m(1.0), m(0.5)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    element_to_parallel_disk_offset_u, element_to_parallel_disk_offset_propagate, 3,
    element_to_parallel_disk_offset, grad_parallel_disk_offset, all_positive, [r, h, e]
}

uncertain_fn! {
    /// [`element_to_parallel_annulus_offset`] with uncertain `r_inner`, `r_outer`, `h`, `e`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::element_views::element_to_parallel_annulus_offset_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = element_to_parallel_annulus_offset_u(m(0.5_f64), m(1.0), m(1.0), m(0.0)).unwrap();
    /// assert!((f.value - 0.3).abs() < 1e-14);
    /// ```
    element_to_parallel_annulus_offset_u, element_to_parallel_annulus_offset_propagate, 4,
    element_to_parallel_annulus_offset, grad_parallel_annulus_offset, annulus_limits,
    [r_inner, r_outer, h, e]
}

#[cfg(test)]
mod mutation_tests {
    use super::offset_parts;

    #[test]
    fn radius_at_height_preserves_small_offset_square() {
        // With r=h, q-r² is exactly e²; subtracting rounded squares loses it.
        let e = 1.0_f64 / 134_217_728.0;
        let (_, difference, _) = offset_parts(1.0, 1.0, e);
        assert_eq!(
            difference.to_bits(),
            (1.0_f64 / 18_014_398_509_481_984.0).to_bits()
        );
    }
}
