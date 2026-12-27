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
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. For
/// surfaces that are infinite in one direction the integral along that direction gives dF =
/// cos(t) dt / 2, t the angle in the cross section. For a closed convex triangle with sides a, b,
/// c the two rules give a F_ab = (a + b - c) / 2. For two strips with free ends, draw the two
/// crossed and the two uncrossed strings; closing each strip with the strings gives triangles,
/// and subtracting their rules leaves w1 F12 = (sum of crossed - sum of uncrossed) / 2. Here
/// `crossed` and `uncrossed` are those two sums and `w1` the width, so F = (crossed - uncrossed)
/// / (2 w1); the code rejects a value outside [0, 1].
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
///
/// # References
/// - Method: `docs/methods/strips_2d.md#crossed_strings`.
/// - Hottel, H. C.; Sarofim, A. F., Radiative Transfer (algorithm); locator missing; not read by
///   the authors.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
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
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. For
/// surfaces that are infinite in one direction the integral along that direction gives dF =
/// cos(t) dt / 2, t the angle in the cross section. For a closed convex triangle with sides a, b,
/// c the two rules give a F_ab = (a + b - c) / 2. For two strips with free ends, draw the two
/// crossed and the two uncrossed strings; closing each strip with the strings gives triangles,
/// and subtracting their rules leaves w1 F12 = (sum of crossed - sum of uncrossed) / 2. Equal
/// strips of width `w` at distance `h` face each other: the crossed strings are the two diagonals
/// sqrt(w^2 + h^2), the uncrossed strings are the two sides h, so F = (2 sqrt(w^2 + h^2) - 2 h) /
/// (2 w) = (sqrt(w^2 + h^2) - h) / w.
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
///
/// # References
/// - Method: `docs/methods/strips_2d.md#parallel_strips`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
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
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. For
/// surfaces that are infinite in one direction the integral along that direction gives dF =
/// cos(t) dt / 2, t the angle in the cross section. For a closed convex triangle with sides a, b,
/// c the two rules give a F_ab = (a + b - c) / 2. For two strips with free ends, draw the two
/// crossed and the two uncrossed strings; closing each strip with the strings gives triangles,
/// and subtracting their rules leaves w1 F12 = (sum of crossed - sum of uncrossed) / 2. Strips of
/// widths `w1`, `w2` that share an edge at the opening `angle`: the crossed strings are the two
/// strip widths `w1` and `w2` themselves (they join the free ends to the shared edge), the
/// uncrossed strings have length 0 (the shared edge) and the third side c = sqrt(w1^2 + w2^2 - 2
/// w1 w2 cos(angle)) (law of cosines). So F = (w1 + w2 - c) / (2 w1).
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
///
/// # References
/// - Method: `docs/methods/strips_2d.md#strips_common_edge`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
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
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. For
/// surfaces that are infinite in one direction the integral along that direction gives dF =
/// cos(t) dt / 2, t the angle in the cross section. For a closed convex triangle with sides a, b,
/// c the two rules give a F_ab = (a + b - c) / 2. For two strips with free ends, draw the two
/// crossed and the two uncrossed strings; closing each strip with the strings gives triangles,
/// and subtracting their rules leaves w1 F12 = (sum of crossed - sum of uncrossed) / 2. Strip 1
/// spans [0, w1], strip 2 spans [s, s + w2] at the distance `h`: the four strings are hypotenuses
/// sqrt(dx^2 + h^2) with dx the difference of the end coordinates. Crossed: sqrt((s + w2)^2 +
/// h^2) (start of 1 to end of 2) and sqrt((s - w1)^2 + h^2) (end of 1 to start of 2). Uncrossed:
/// sqrt(s^2 + h^2) and sqrt((s + w2 - w1)^2 + h^2). Then F = (crossed - uncrossed) / (2 w1).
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
///
/// # References
/// - Method: `docs/methods/strips_2d.md#parallel_strips_offset`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn parallel_strips_offset<T: Float>(w1: T, w2: T, s: T, h: T) -> Result<T, Error> {
    check_positive("w1", w1)?;
    check_positive("w2", w2)?;
    check_finite("s", s)?;
    check_positive("h", h)?;
    let cross = (s + w2).hypot(h) + (s - w1).hypot(h);
    let uncross = s.hypot(h) + ((s + w2) - w1).hypot(h);
    finite_value((cross - uncross) / (T::TWO * w1))
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// There is no seam and no jump; a warning `near_limit` marks the edge of a range.

use crate::uncertain::{D, uncertain_fn};

fn grad_crossed_strings(x: &[f64; 3]) -> [f64; 3] {
    let crossed = D::<3>::var(x[0], 0);
    let uncrossed = D::<3>::var(x[1], 1);
    let w1 = D::<3>::var(x[2], 2);
    let f = (crossed - uncrossed) / (D::c(2.0) * w1);
    f.g
}

fn limits_crossed_strings(x: &[f64; 3]) -> [(f64, f64); 3] {
    let _ = x;
    [(0.0, f64::INFINITY); 3]
}

uncertain_fn! {
    /// [`crossed_strings`] with 3 uncertain inputs (`crossed, uncrossed, w1`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. A result outside [0, 1] is an error, as in the plain call.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::strips_2d::{crossed_strings, crossed_strings_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = crossed_strings_u(m(3.0), m(2.0), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = crossed_strings::<f64>(3.0, 2.0, 1.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    crossed_strings_u, crossed_strings_propagate, 3,
    crossed_strings, grad_crossed_strings, limits_crossed_strings, [crossed, uncrossed, w1]
}

fn grad_parallel_strips(x: &[f64; 2]) -> [f64; 2] {
    let w = D::<2>::var(x[0], 0);
    let h = D::<2>::var(x[1], 1);
    let f = {
        let x = h / w;
        D::c(1.0) / (D::c(1.0).hypot(x) + x)
    };
    f.g
}

fn limits_parallel_strips(x: &[f64; 2]) -> [(f64, f64); 2] {
    let _ = x;
    [(0.0, f64::INFINITY); 2]
}

uncertain_fn! {
    /// [`parallel_strips`] with 2 uncertain inputs (`w, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::strips_2d::{parallel_strips, parallel_strips_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = parallel_strips_u(m(1.0), m(1.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = parallel_strips::<f64>(1.0, 1.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    parallel_strips_u, parallel_strips_propagate, 2,
    parallel_strips, grad_parallel_strips, limits_parallel_strips, [w, h]
}

fn grad_strips_common_edge(x: &[f64; 3]) -> [f64; 3] {
    let w1 = D::<3>::var(x[0], 0);
    let w2 = D::<3>::var(x[1], 1);
    let angle = D::<3>::var(x[2], 2);
    let f = {
        let v = w2 / w1;
        let half = angle * D::c(0.5);
        let (cs, sn) = (half.cos(), half.sin());
        let dv = D::c(1.0) - v;
        let cc = (dv * dv + D::c(4.0) * v * (sn * sn)).sqrt();
        D::c(2.0) * v * (cs * cs) / ((D::c(1.0) + v) + cc)
    };
    f.g
}

fn limits_strips_common_edge(x: &[f64; 3]) -> [(f64, f64); 3] {
    let _ = x;
    [
        (0.0, f64::INFINITY),
        (0.0, f64::INFINITY),
        (0.0, core::f64::consts::PI),
    ]
}

uncertain_fn! {
    /// [`strips_common_edge`] with 3 uncertain inputs (`w1, w2, angle`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::strips_2d::{strips_common_edge, strips_common_edge_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = strips_common_edge_u(m(1.0), m(2.0), m(1.0)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = strips_common_edge::<f64>(1.0, 2.0, 1.0).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    strips_common_edge_u, strips_common_edge_propagate, 3,
    strips_common_edge, grad_strips_common_edge, limits_strips_common_edge, [w1, w2, angle]
}

fn grad_parallel_strips_offset(x: &[f64; 4]) -> [f64; 4] {
    let w1 = D::<4>::var(x[0], 0);
    let w2 = D::<4>::var(x[1], 1);
    let s = D::<4>::var(x[2], 2);
    let h = D::<4>::var(x[3], 3);
    let f = {
        let cross = (s + w2).hypot(h) + (s - w1).hypot(h);
        let uncross = s.hypot(h) + ((s + w2) - w1).hypot(h);
        (cross - uncross) / (D::c(2.0) * w1)
    };
    f.g
}

fn limits_parallel_strips_offset(x: &[f64; 4]) -> [(f64, f64); 4] {
    let _ = x;
    [
        (0.0, f64::INFINITY),
        (0.0, f64::INFINITY),
        (-f64::INFINITY, f64::INFINITY),
        (0.0, f64::INFINITY),
    ]
}

uncertain_fn! {
    /// [`parallel_strips_offset`] with 4 uncertain inputs (`w1, w2, s, h`), one [`Measured`](crate::uncertain::Measured) for each, in the order of the plain call.
    ///
    /// The value has the bits of the plain result. A warning `near_limit` names the input
    /// when it plus or minus 2 standard deviations leaves its range. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::strips_2d::{parallel_strips_offset, parallel_strips_offset_u};
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v: f64| Measured::new(v, 0.001 * v.abs()).unwrap();
    /// let f = parallel_strips_offset_u(m(1.0), m(2.0), m(0.5), m(1.5)).unwrap();
    /// assert!(f.std_dev > 0.0 && f.std_dev.is_finite());
    /// let g = parallel_strips_offset::<f64>(1.0, 2.0, 0.5, 1.5).unwrap();
    /// assert_eq!(f.value.to_bits(), g.to_bits());
    /// ```
    parallel_strips_offset_u, parallel_strips_offset_propagate, 4,
    parallel_strips_offset, grad_parallel_strips_offset, limits_parallel_strips_offset, [w1, w2, s, h]
}
