//! Infinitely long cylinders: two equal parallel cylinders, concentric cylinders, a plane
//! to a row of tubes, and a strip to a parallel cylinder.
//!
//! Status: implemented (spec `spec/tubes_2d.yaml`). Each closed form is the catalogue form
//! in an order without cancellation (design point C6 in `PLAN.md`): `atan2(1, q)` in place
//! of `asin(1/X)` when two cylinders nearly touch, and `x^2 / (1 + q)` in place of
//! `1 - sqrt(1 - x^2)` for a tube row. The lengths of one call are in one unit; only their
//! ratios count.

use crate::error::{Error, check_finite, check_positive, finite_value, require};
use crate::float::Float;

/// The view factor between two equal, infinitely long parallel cylinders of radius `r`
/// whose axes are the distance `d` apart.
/// Use it for two pipes or wires that run side by side.
///
/// With `X = d / (2 r)` and `q = sqrt((X - 1) (X + 1))`,
///
/// ```text
/// F = (atan2(1, q) - 1 / (X + q)) / pi
/// ```
///
/// This is the catalogue form `(sqrt(X^2 - 1) + asin(1/X) - X) / pi`. `atan2(1, q)` is
/// `asin(1/X)`, and `q` is `sqrt((X - 1) (X + 1))` rather than `sqrt(X^2 - 1)`, so the
/// value stays accurate when the cylinders nearly touch (`X` near 1, where `asin(1/X)`
/// loses about half of its digits). The cylinders touch at `d = 2 r`, where
/// `F = 1/2 - 1/pi`.
///
/// `r` and `d` are checked first, in that order: each must be finite and greater than 0,
/// then `d >= 2 r`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `d` finite and > 0, `d >= 2 r`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Two equal
/// cylinders of radius `r` at the centre distance `d`, X = d / (2 r). Hottel's belts: each
/// crossed string is 2 sqrt((d/2)^2 - r^2) = 2 r sqrt(X^2 - 1) plus arcs, each uncrossed string
/// is d = 2 r X plus arcs; the arcs of the two belts differ by 2 r asin(1/X) for each of the two
/// pairs of strings. Crossed belt minus uncrossed belt = 2 (2 r sqrt(X^2 - 1) - 2 r X) + 2 (2 r
/// asin(1/X)) = 4 r (sqrt(X^2 - 1) + asin(1/X) - X). With A1 = 2 pi r per unit length, F12 =
/// (crossed - uncrossed) / (2 A1) = (sqrt(X^2 - 1) + asin(1/X) - X) / pi.
///
/// # Usage
///
/// Use for two equal, separate, infinitely long parallel cylinders; use
/// [`concentric_cylinders`] for nested cylinders sharing an axis.
/// Radius `r` and axis separation `d` must be finite and positive, in one length
/// unit, with `d >= 2 * r`. The result is dimensionless.
/// Touching cylinders are allowed. Supply the axis separation, not the surface
/// gap, and do not pass a diameter for `r`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `d` is not finite and greater than 0 (names `"r"`
/// and `"d"`), or when `d < 2 r` (name `"d"`: the cylinders would intersect).
/// [`Error::NoValue`] if extreme input magnitudes produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::parallel_cylinders;
///
/// // Touching cylinders of radius 1: F = 1/2 - 1/pi.
/// let f = parallel_cylinders(1.0_f64, 2.0).unwrap();
/// let expect = 0.5 - 1.0 / core::f64::consts::PI;
/// assert!((f - expect).abs() <= 4.0 * f64::EPSILON * expect);
/// ```
///
/// # How it fits
///
/// Use [`concentric_cylinders`] for a pipe inside a pipe. Use [`plane_to_tube_row`] for a wall
/// in front of a row of tubes. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`concentric_cylinders`] handles nested cylinders; [`plane_to_tube_row`]
/// handles a plane facing a row of tubes.
///
/// # References
/// - Method: `docs/methods/tubes_2d.md#parallel_cylinders`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn parallel_cylinders<T: Float>(r: T, d: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_positive("d", d)?;
    require(d >= T::TWO * r, "d", "must be at least 2 r")?;
    let x = d / (T::TWO * r);
    let q = ((x - T::ONE) * (x + T::ONE)).sqrt();
    let f = (T::ONE.atan2(q) - T::ONE / (x + q)) / T::PI;
    finite_value(f)
}

/// The view factor from an outer infinitely long cylinder of radius `r_outer` to a
/// concentric inner cylinder of radius `r_inner`.
/// Use it for a pipe in a pipe.
///
/// ```text
/// F = r_inner / r_outer
/// ```
///
/// The outer cylinder sees the inner one with this factor; the rest of its view is of
/// itself. `r_inner` and `r_outer` are checked first, in that order: each must be finite
/// and greater than 0, then `r_outer > r_inner`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r_inner`, `r_outer` finite and > 0, `r_outer > r_inner`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. The inner
/// cylinder `r_inner` is convex, so it sees only the outer one: F12 = 1. Reciprocity A1 F12 = A2
/// F21 with the areas per unit length 2 pi r_inner and 2 pi r_outer gives F21 = r_inner /
/// r_outer, the result; the outer surface sees itself with 1 - F21.
///
/// # Usage
///
/// Use for radiation from an outer infinitely long cylinder to a concentric
/// inner cylinder; use [`parallel_cylinders`] for separate equal cylinders.
/// Radii `r_inner` and `r_outer` must be finite and positive, in one length unit,
/// with `r_outer > r_inner`. The result is dimensionless.
/// Equal radii are invalid. This is the outer-to-inner factor; do not use it as
/// the inner-to-outer factor.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r_inner` or `r_outer` is not finite and greater than 0
/// (names `"r_inner"` and `"r_outer"`), or when `r_outer <= r_inner` (name `"r_outer"`).
/// [`Error::NoValue`] if extreme input magnitudes produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::concentric_cylinders;
///
/// // The outer radius is twice the inner radius: F = 1/2.
/// let f = concentric_cylinders(1.0_f64, 2.0).unwrap();
/// assert_eq!(f, 0.5);
/// ```
///
/// # How it fits
///
/// [`concentric_spheres`](crate::concentric_spheres) is the same idea for balls, with the ratio
/// squared. Use [`parallel_cylinders`] for two pipes side by side. Background:
/// [cylinder](https://en.wikipedia.org/wiki/Cylinder).
///
/// # See also
///
/// [`parallel_cylinders`] handles separate equal cylinders;
/// [`crate::concentric_spheres`] gives the outer-to-inner factor for spheres.
///
/// # References
/// - Method: `docs/methods/tubes_2d.md#concentric_cylinders`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn concentric_cylinders<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error> {
    check_positive("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    finite_value(r_inner / r_outer)
}

/// The view factor from an infinite plane to one pitch of a parallel row of tubes.
/// Use it for a boiler wall with a row of tubes, or a heat exchanger.
///
/// The tubes have diameter `d` and center-to-center pitch `s`, and the row is parallel to
/// the plane. With `x = d / s` and `q = sqrt((1 - x) (1 + x))`,
///
/// ```text
/// F = x^2 / (1 + q) + x atan2(q, x)
/// ```
///
/// This is the catalogue form `1 - sqrt(1 - x^2) + x atan(sqrt(1/x^2 - 1))`. The square
/// root is `sqrt((1 - x) (1 + x))`, and `x^2 / (1 + q)` is `1 - q`, so the value stays
/// accurate when the tubes nearly touch (`x` near 1). Touching tubes (`s = d`) give `F = 1`.
/// Far apart, `F` tends to `(pi/2) (d/s)`.
///
/// `d` and `s` are checked first, in that order: each must be finite and greater than 0,
/// then `s >= d`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `d`, `s` finite and > 0, `s >= d`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A plane
/// sees one row of tubes of diameter `d` at the pitch `s`, p = d / s. For the direction at the
/// angle t from the normal the blocked fraction of the rays is min(1, p / cos t), since the tubes
/// of the row cover the width d of every pitch s seen in projection. With dF = cos(t) dt / 2 the
/// factor is the integral over t in (-pi/2, pi/2) of (cos t / 2) min(1, p / cos t) dt. For |t| <
/// acos(p) the integrand is p / 2, for larger |t| it is cos(t) / 2. So F = p acos(p) + (1 -
/// sin(acos p)) = p acos(p) + 1 - sqrt(1 - p^2).
///
/// # Usage
///
/// Use for an infinite plane facing a parallel row of infinitely long tubes;
/// use [`strip_to_cylinder`] for a finite-width strip facing one cylinder.
/// Tube diameter `d` and center-to-center pitch `s` must be finite and positive,
/// in one length unit, with `s >= d`. The result is dimensionless.
/// Touching tubes are allowed. Supply a diameter, not a radius, and the pitch,
/// not the surface gap between tubes.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `d` or `s` is not finite and greater than 0 (names `"d"`
/// and `"s"`), or when `s < d` (name `"s"`: the tubes would intersect).
/// [`Error::NoValue`] if extreme input magnitudes produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::plane_to_tube_row;
///
/// // Touching tubes: the row covers the whole half-space above the plane, so F = 1.
/// let f = plane_to_tube_row(1.0_f64, 1.0).unwrap();
/// assert_eq!(f, 1.0);
/// ```
///
/// # How it fits
///
/// Use [`strip_to_cylinder`] for a strip of the wall and one tube. Use [`parallel_cylinders`]
/// for two tubes without a wall. Background: [heat
/// exchanger](https://en.wikipedia.org/wiki/Heat_exchanger).
///
/// # See also
///
/// [`strip_to_cylinder`] handles a strip facing one cylinder;
/// [`parallel_cylinders`] handles two equal cylinders.
///
/// # References
/// - Method: `docs/methods/tubes_2d.md#plane_to_tube_row`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn plane_to_tube_row<T: Float>(d: T, s: T) -> Result<T, Error> {
    check_positive("d", d)?;
    check_positive("s", s)?;
    require(s >= d, "s", "must be at least d")?;
    let x = d / s;
    let q = ((T::ONE - x) * (T::ONE + x)).sqrt();
    let f = x * x / (T::ONE + q) + x * q.atan2(x);
    finite_value(f)
}

/// The view factor from a strip of a plane to an infinitely long cylinder parallel to the
/// strip.
/// Use it to find how much of a wall a pipe sees.
///
/// The strip is `b1 <= x <= b2` on the plane. The cylinder has radius `r` and its axis is
/// at the distance `c` from the plane, above `x = 0`. With `rho = r / c`, `p1 = b1 / c`,
/// `p2 = b2 / c` and `dp = p2 - p1`,
///
/// ```text
/// F = rho * atan2(dp, 1 + p1 p2) / dp
/// ```
///
/// This is the catalogue form `r / (b2 - b1) (atan(b2/c) - atan(b1/c))`. `atan2(dp, 1 + p1 p2)`
/// is that difference of arc tangents, including when `1 + p1 p2` is negative (a wide strip).
/// A strip symmetric about the foot of the perpendicular has the same view factor as either
/// half, because the two halves see the cylinder equally.
///
/// Inputs are checked first, in order: `r` finite and greater than 0; `b1` and `b2` finite;
/// `b2 > b1`; `c` finite and greater than 0; `c > r` (the cylinder must not meet the plane).
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r`, `c` finite and > 0, `c > r`, finite `b1 < b2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. A cylinder
/// of radius `r` sees a strip at the distance `c` from its axis, the strip running from `b1` to
/// `b2` along the strip: by symmetry of the cylinder the strip is seen under the angle between
/// the two lines from the axis to the ends, atan(b2/c) - atan(b1/c); the cylinder circumference
/// gives F21 = (atan(b2/c) - atan(b1/c)) / (2 pi). Reciprocity with A1 = (b2 - b1) per unit
/// length and A2 = 2 pi r gives F12 = r (atan(b2/c) - atan(b1/c)) / (b2 - b1).
///
/// # Usage
///
/// Use for a strip facing one infinitely long cylinder parallel to it; use
/// [`plane_to_tube_row`] for an infinite plane facing a row of tubes.
/// Radius `r` and axis-to-plane distance `c` must be finite and positive, with
/// `c > r`. End coordinates `b1`, `b2` must be finite, with `b2 > b1`; either
/// may be negative. Give all four inputs in one length unit; the result is dimensionless.
/// Measure endpoints from the axis projection and `c` from the axis, not the
/// cylinder surface. A cylinder touching the plane is outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r` or `c` is not finite and greater than 0 (names `"r"` and
/// `"c"`), when `b1` or `b2` is not finite (names `"b1"` and `"b2"`), when `b2 <= b1` (name
/// `"b2"`), or when `c <= r` (name `"c"`). [`Error::NoValue`] if extreme coordinate
/// ratios produce a non-finite result, or the scaled endpoints round to the same value.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::strip_to_cylinder;
///
/// // Strip 0 <= x <= 1, radius 1, axis distance 2: F = atan(1/2).
/// let f = strip_to_cylinder(1.0_f64, 0.0, 1.0, 2.0).unwrap();
/// let expect = 0.5_f64.atan();
/// assert!((f - expect).abs() <= 4.0 * f64::EPSILON * expect);
/// ```
///
/// # How it fits
///
/// Use [`plane_to_tube_row`] for a whole wall and a row of tubes. Use
/// [`parallel_strips_offset`](crate::parallel_strips_offset) when the target is a strip.
/// Background: [arc tangent](https://en.wikipedia.org/wiki/Inverse_trigonometric_functions).
///
/// # See also
///
/// [`plane_to_tube_row`] handles an infinite plane facing a tube row;
/// [`crate::parallel_strips_offset`] handles a strip facing another strip.
///
/// # References
/// - Method: `docs/methods/tubes_2d.md#strip_to_cylinder`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn strip_to_cylinder<T: Float>(r: T, b1: T, b2: T, c: T) -> Result<T, Error> {
    check_positive("r", r)?;
    check_finite("b1", b1)?;
    check_finite("b2", b2)?;
    require(b2 > b1, "b2", "must be greater than b1")?;
    check_positive("c", c)?;
    require(c > r, "c", "must be greater than r")?;
    let rho = r / c;
    let p1 = b1 / c;
    let p2 = b2 / c;
    let dp = p2 - p1;
    let f = rho * dp.atan2(T::ONE + p1 * p2) / dp;
    finite_value(f)
}

/// The view factor from cylinder 1 (radius `r1`) to cylinder 2 (radius `r2`), two
/// infinitely long parallel cylinders whose axes are the distance `d` apart.
///
/// With `s = r1 + r2`, `w = r2 - r1`, `ds = sqrt((d - s) (d + s))`,
/// `dw = sqrt((d - w) (d + w))` and `phi = atan2(w, dw)`, the crossed strings with belts give
///
/// ```text
/// F12 = (L_crossed - L_open) / (4 pi r1)
/// L_crossed = 2 ds + s (pi + 2 atan2(s, ds))
/// L_open = 2 dw + r1 (pi - 2 phi) + r2 (pi + 2 phi)
/// ```
///
/// `atan2(s, ds)` is `asin(s / d)` and `phi` is `asin((r2 - r1) / d)`. The square roots are
/// formed from products of gaps, so the value stays accurate when the cylinders nearly
/// touch (`d` near `s`). Equal radii give [`parallel_cylinders`].
///
/// `r1`, `r2` and `d` are checked first, in that order: each must be finite and greater than
/// 0, then `d >= r1 + r2`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r1`, `r2`, `d` finite and > 0, `d >= r1 + r2`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Radii
/// `r1`, `r2`, centre distance `d`. The crossed (inner tangent) belt has the straight parts 2
/// sqrt(d^2 - (r1 + r2)^2) and wraps each cylinder by pi + 2 asin((r1 + r2)/d); the uncrossed
/// (outer tangent) belt has the straight parts 2 sqrt(d^2 - (r1 - r2)^2) and wraps the larger
/// cylinder by pi + 2 asin(|r1 - r2|/d), the smaller by pi - 2 asin(|r1 - r2|/d). The area of
/// cylinder 1 per unit length is 2 pi r1, so F12 = (crossed - uncrossed) / (4 pi r1); for r1 = r2
/// it reduces to `parallel_cylinders`.
///
/// # Usage
///
/// Use for the view factor between two separate, infinitely long parallel cylinders of
/// unequal radii; use [`parallel_cylinders`] for equal radii.
/// Radii `r1` and `r2` and axis separation `d` must be finite and positive, in one length
/// unit, with `d >= r1 + r2`. The result is dimensionless.
/// Touching cylinders are allowed. Pass the axis separation, not the surface gap.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r1`, `r2` or `d` is not finite and greater than 0 (names
/// `"r1"`, `"r2"` and `"d"`), or when `d < r1 + r2` (name `"d"`: the cylinders would
/// intersect). [`Error::NoValue`] if extreme input magnitudes produce a non-finite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::tubes_2d::{parallel_cylinders, parallel_cylinders_unequal};
///
/// // Equal radii: r1 = r2 = 1 and d = 4 give parallel_cylinders(1, 4).
/// let f = parallel_cylinders_unequal(1.0_f64, 1.0, 4.0).unwrap();
/// assert!((f - parallel_cylinders(1.0_f64, 4.0).unwrap()).abs() <= 1e-15);
/// ```
///
/// # See also
///
/// [`parallel_cylinders`] handles equal radii; [`concentric_cylinders`] handles nested
/// cylinders sharing an axis.
///
/// # References
/// - Method: `docs/methods/tubes_2d.md#parallel_cylinders_unequal`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn parallel_cylinders_unequal<T: Float>(r1: T, r2: T, d: T) -> Result<T, Error> {
    check_positive("r1", r1)?;
    check_positive("r2", r2)?;
    check_positive("d", d)?;
    let s = r1 + r2;
    require(d >= s, "d", "must be at least r1 + r2")?;
    let w = r2 - r1;
    let ds = ((d - s) * (d + s)).sqrt();
    let dw = ((d - w) * (d + w)).sqrt();
    let phi = w.atan2(dw);
    let l_crossed = T::TWO * ds + s * (T::PI + T::TWO * s.atan2(ds));
    let l_open = T::TWO * dw + r1 * (T::PI - T::TWO * phi) + r2 * (T::PI + T::TWO * phi);
    finite_value((l_crossed - l_open) / (T::TWO * T::TWO * T::PI * r1))
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// There is no seam and no jump; a warning `near_limit` marks the edge of a range.

use crate::uncertain::{D, uncertain_fn};

fn grad_parallel_cylinders(x: &[f64; 2]) -> [f64; 2] {
    let r = D::<2>::var(x[0], 0);
    let d = D::<2>::var(x[1], 1);
    let f = {
        let x = d / (D::c(2.0) * r);
        let q = ((x - D::c(1.0)) * (x + D::c(1.0))).sqrt();
        (D::c(1.0).atan2(q) - D::c(1.0) / (x + q)) / D::c(core::f64::consts::PI)
    };
    f.g
}

fn limits_parallel_cylinders(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, x[1] / 2.0), (2.0 * x[0], f64::INFINITY)]
}

uncertain_fn! {
    /// [`parallel_cylinders`] with 2 uncertain inputs (`r, d`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. The slope is infinite at `d = 2 r`: there the full gradient is unavailable; a nominal point inside the range near that edge gives the normal result with `near_limit`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::tubes_2d::{parallel_cylinders, parallel_cylinders_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = parallel_cylinders_u(m(1.0), m(3.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = parallel_cylinders::<f64>(1.0, 3.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    parallel_cylinders_u, parallel_cylinders_propagate, 2,
    parallel_cylinders, grad_parallel_cylinders, limits_parallel_cylinders, [r, d]
}

fn grad_concentric_cylinders(x: &[f64; 2]) -> [f64; 2] {
    let r_inner = D::<2>::var(x[0], 0);
    let r_outer = D::<2>::var(x[1], 1);
    let f = r_inner / r_outer;
    f.g
}

fn limits_concentric_cylinders(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, x[1]), (x[0], f64::INFINITY)]
}

uncertain_fn! {
    /// [`concentric_cylinders`] with 2 uncertain inputs (`r_inner, r_outer`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::tubes_2d::{concentric_cylinders, concentric_cylinders_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = concentric_cylinders_u(m(1.0), m(2.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = concentric_cylinders::<f64>(1.0, 2.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    concentric_cylinders_u, concentric_cylinders_propagate, 2,
    concentric_cylinders, grad_concentric_cylinders, limits_concentric_cylinders, [r_inner, r_outer]
}

fn grad_plane_to_tube_row(x: &[f64; 2]) -> [f64; 2] {
    let d = D::<2>::var(x[0], 0);
    let s = D::<2>::var(x[1], 1);
    let f = {
        let x = d / s;
        let q = ((D::c(1.0) - x) * (D::c(1.0) + x)).sqrt();
        x * x / (D::c(1.0) + q) + x * q.atan2(x)
    };
    f.g
}

fn limits_plane_to_tube_row(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, x[1]), (x[0], f64::INFINITY)]
}

uncertain_fn! {
    /// [`plane_to_tube_row`] with 2 uncertain inputs (`d, s`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. The slope is infinite at `s = d`: there the full gradient is unavailable; a nominal point inside the range near that edge gives the normal result with `near_limit`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::tubes_2d::{plane_to_tube_row, plane_to_tube_row_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = plane_to_tube_row_u(m(1.0), m(2.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = plane_to_tube_row::<f64>(1.0, 2.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    plane_to_tube_row_u, plane_to_tube_row_propagate, 2,
    plane_to_tube_row, grad_plane_to_tube_row, limits_plane_to_tube_row, [d, s]
}

fn grad_strip_to_cylinder(x: &[f64; 4]) -> [f64; 4] {
    let r = D::<4>::var(x[0], 0);
    let b1 = D::<4>::var(x[1], 1);
    let b2 = D::<4>::var(x[2], 2);
    let c = D::<4>::var(x[3], 3);
    let f = {
        let (rho, p1, p2) = (r / c, b1 / c, b2 / c);
        let dp = p2 - p1;
        rho * dp.atan2(D::c(1.0) + p1 * p2) / dp
    };
    f.g
}

fn limits_strip_to_cylinder(x: &[f64; 4]) -> [(f64, f64); 4] {
    let _ = x;
    [
        (0.0, x[3]),
        (-f64::INFINITY, x[2]),
        (x[1], f64::INFINITY),
        (x[0], f64::INFINITY),
    ]
}

uncertain_fn! {
    /// [`strip_to_cylinder`] with 4 uncertain inputs (`r, b1, b2, c`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::tubes_2d::{strip_to_cylinder, strip_to_cylinder_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = strip_to_cylinder_u(m(1.0), m(-1.0), m(2.0), m(3.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = strip_to_cylinder::<f64>(1.0, -1.0, 2.0, 3.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    strip_to_cylinder_u, strip_to_cylinder_propagate, 4,
    strip_to_cylinder, grad_strip_to_cylinder, limits_strip_to_cylinder, [r, b1, b2, c]
}

fn grad_parallel_cylinders_unequal(x: &[f64; 3]) -> [f64; 3] {
    let r1 = D::<3>::var(x[0], 0);
    let r2 = D::<3>::var(x[1], 1);
    let d = D::<3>::var(x[2], 2);
    let f = {
        let s = r1 + r2;
        let w = r2 - r1;
        let ds = ((d - s) * (d + s)).sqrt();
        let dw = ((d - w) * (d + w)).sqrt();
        let phi = w.atan2(dw);
        let pi = D::c(core::f64::consts::PI);
        let l_crossed = D::c(2.0) * ds + s * (pi + D::c(2.0) * s.atan2(ds));
        let l_open = D::c(2.0) * dw + r1 * (pi - D::c(2.0) * phi) + r2 * (pi + D::c(2.0) * phi);
        (l_crossed - l_open) / (D::c(4.0) * pi * r1)
    };
    f.g
}

fn limits_parallel_cylinders_unequal(x: &[f64; 3]) -> [(f64, f64); 3] {
    let _ = x;
    [
        (0.0, x[2] - x[1]),
        (0.0, x[2] - x[0]),
        (x[0] + x[1], f64::INFINITY),
    ]
}

uncertain_fn! {
    /// [`parallel_cylinders_unequal`] with 3 uncertain inputs (`r1, r2, d`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. The slope is infinite at `d = r1 + r2`: there the full gradient is unavailable; a nominal point inside the range near that edge gives the normal result with `near_limit`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::tubes_2d::{parallel_cylinders_unequal, parallel_cylinders_unequal_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = parallel_cylinders_unequal_u(m(1.0), m(2.0), m(4.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = parallel_cylinders_unequal::<f64>(1.0, 2.0, 4.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    parallel_cylinders_unequal_u, parallel_cylinders_unequal_propagate, 3,
    parallel_cylinders_unequal, grad_parallel_cylinders_unequal, limits_parallel_cylinders_unequal, [r1, r2, d]
}
