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
