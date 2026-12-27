//! Two rectangles: equal and directly opposed in parallel planes, or with a common edge in
//! perpendicular planes.
//!
//! Status: implemented in the seed (spec `spec/rectangle_pairs.yaml`). The two closed forms
//! are those of the view-factor catalogues. Each is evaluated in a form without cancellation
//! (design point C7 in `PLAN.md`): the textbook form loses all digits when one rectangle is
//! small compared to the distance (parallel) or to the common edge (perpendicular).

use crate::error::{Error, check_positive, finite_value};
use crate::float::Float;

/// Below this value of `x`, [`d_term`] sums its series.
const SERIES_LIMIT: f64 = 0.25;
/// The number of series terms of [`d_term`] (`0.25^48 < 2^-96`).
const SERIES_TERMS: u32 = 24;

/// `s atan(x / s) - atan(x)` with `s = sqrt(1 + q)`, `p = x^2`, without cancellation.
///
/// For `x < 1/4`: the series `sum_k (-1)^(k+1) x^(2k+1) / (2k+1) (1 - (1 + q)^-k)`, `k` from 1
/// to 24, with `1 - (1 + q)^-k = -exp_m1(-k ln_1p(q))`. Else: with `u = s - 1 = q / (1 + s)`
/// and `w = x / (s + p)`, `u (atan(x / s) - w atan(u w) / (u w))`.
fn d_term<T: Float>(x: T, p: T, q: T) -> T {
    if x < T::from_f64(SERIES_LIMIT) {
        let lq = q.ln_1p();
        let mut pw = x * p;
        let mut sign = T::ONE;
        let mut total = T::ZERO;
        for k in 1..=SERIES_TERMS {
            let e = -(-T::from_f64(f64::from(k)) * lq).exp_m1();
            total = total + sign * (pw / T::from_f64(f64::from(2 * k + 1))) * e;
            pw = pw * p;
            sign = -sign;
        }
        total
    } else {
        let s = (T::ONE + q).sqrt();
        let u = q / (T::ONE + s);
        let w = x / (s + p);
        let z = u * w;
        let at = if z > T::ZERO { z.atan() / z } else { T::ONE };
        u * ((x / s).atan() - w * at)
    }
}

/// The view factor between two equal, parallel rectangles `a` by `b` that are directly
/// opposed (each corner on the normal through a corner of the other) at the distance `c`.
/// Use it for two walls, panels or plates of the same size that face each other.
///
/// With `X = a / c` and `Y = b / c`, the catalogue form is
///
/// ```text
/// F = 2 / (pi X Y) [ln sqrt((1 + X^2)(1 + Y^2) / (1 + X^2 + Y^2))
///     + X sqrt(1 + Y^2) atan(X / sqrt(1 + Y^2)) + Y sqrt(1 + X^2) atan(Y / sqrt(1 + X^2))
///     - X atan X - Y atan Y]
/// ```
///
/// The function sums it as three positive terms: the logarithm as
/// `ln_1p(X^2 Y^2 / (1 + X^2 + Y^2)) / 2`, and `X d(X)`, `Y d(Y)` with
/// `d(X) = sqrt(1 + Y^2) atan(X / sqrt(1 + Y^2)) - atan X` in a form without cancellation
/// (a series for `X < 1/4`). The result is accurate also for rectangles far apart, where
/// `F` is close to `X Y / pi`.
///
/// The three lengths are in one unit; only their ratios count.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `a`, `b`, `c` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: A1 F12 = double integral of z^2 / (pi q^2) dA1 dA2, q = x^2 + y^2 + z^2
/// with x, y the coordinate differences; take the unit z. Let g(x, y) = x hy atan(x/hy) + y hx
/// atan(y/hx) - ln(1 + x^2 + y^2) / 2, hx = sqrt(1 + x^2), hy = sqrt(1 + y^2). Then g_x = hy
/// atan(x/hy) + (x y / hx) atan(y/hx) (the rational terms cancel), g_xx = 1/hx^2 + y atan(y/hx) /
/// hx^3, and g_xxyy = 1/(hx^2 q) + (q - 2 y^2) / (hx^2 q^2) = 2 / q^2 with q - y^2 = hx^2. So
/// g_xxyy is the kernel, up to the factor 1/(2 pi). Integration over the four coordinates, where
/// the kernel depends only on differences, gives the 16-term sum of g with the signs
/// (-1)^(i+j+k+m), and F12 = sum / (2 pi A1) in units of z. For two equal opposite rectangles `a`
/// by `b` at the distance `c` (X = a/c, Y = b/c) the 16 terms combine to 4 (g(X, Y) - g(X, 0) -
/// g(0, Y) + g(0, 0)), with g(0, 0) = 0, so F = 4 (g(X, Y) - g(X, 0) - g(0, Y)) / (2 pi X Y). The
/// series for small X in the code is the Taylor series of this expression.
///
/// # Usage
///
/// Use for equal, directly opposed, facing rectangles in parallel planes.
/// Use [`crate::parallel_rectangles_offset`] for unequal rectangles or lateral displacement.
/// Side lengths `a`, `b` and plane separation `c` must be finite and positive
/// in one length unit. Zero separation is outside the domain; do not use this form
/// when corresponding corners are shifted sideways.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `a`, `b` or `c` is not finite and greater than 0 (checked
/// in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::parallel_rectangles;
/// // Two unit squares at the distance 1: F = 0.19982...
/// let f = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.199_824_895_698_387).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`parallel_rectangles_offset`](crate::parallel_rectangles_offset) for different sizes or
/// a sideways shift. Use [`perpendicular_rectangles`] when the rectangles share an edge. Use
/// [`element_to_parallel_rectangle`](crate::element_to_parallel_rectangle) when the source is a
/// small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`crate::parallel_rectangles_offset`] accepts arbitrary parallel rectangle positions.
/// [`perpendicular_rectangles`] handles a common edge in perpendicular planes.
/// [`crate::element_to_parallel_rectangle`] uses a differential source with its normal through a corner.
///
/// # References
/// - Method: `docs/methods/rectangle_pairs.md#parallel_rectangles`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn parallel_rectangles<T: Float>(a: T, b: T, c: T) -> Result<T, Error> {
    check_positive("a", a)?;
    check_positive("b", b)?;
    check_positive("c", c)?;
    let x = a / c;
    let y = b / c;
    let p = x * x;
    let q = y * y;
    let t1 = T::HALF * ((p / ((T::ONE + p) + q)) * q).ln_1p();
    let t2 = x * d_term(x, p, q);
    let t3 = y * d_term(y, q, p);
    finite_value(((t1 + t2) + t3) / (x * y) * (T::TWO / T::PI))
}

/// `ln(u^2 (1 + u^2 + v^2) / ((1 + u^2) r^2))` with `r = hypot(u, v)`, `r2 = u^2 + v^2`.
///
/// The argument of the logarithm is `1 + x` with `x = -v^2 / ((1 + u^2) r2)`: `ln_1p(x)` for
/// `x >= -1/2`, else `2 ln(u / r) + ln_1p(v^2 / (1 + u^2))`.
fn log_part<T: Float>(u: T, v: T, r: T, r2: T) -> T {
    let x = -(v * v) / ((T::ONE + u * u) * r2);
    if x >= -T::HALF {
        x.ln_1p()
    } else {
        T::TWO * (u / r).ln() + (v * v / (T::ONE + u * u)).ln_1p()
    }
}

/// The view factor from rectangle 1 (`w` by `l`) to rectangle 2 (`h` by `l`): two
/// rectangles in perpendicular planes with the common edge `l`.
/// Use it for a floor and a wall, or two sides of a box.
///
/// With `W = w / l`, `H = h / l` and `R = sqrt(W^2 + H^2)`, the catalogue form is
/// `F = 1 / (pi W) [W atan(1/W) + H atan(1/H) - R atan(1/R) + 1/4 ln(A B^(W^2) C^(H^2))]`,
/// `A = (1 + W^2)(1 + H^2) / (1 + W^2 + H^2)`, `B = W^2 (1 + W^2 + H^2) / ((1 + W^2) R^2)`,
/// `C = H^2 (1 + W^2 + H^2) / ((1 + H^2) R^2)`. The function evaluates the atan part `J` as
/// written when the smaller of `W`, `H` is at least 1, else as
/// `pi M m / (M + m + R) - m atan m + (R - M) atan R + M atan((R - M) / (1 + R M))` with
/// `M`, `m` the larger and the smaller of `W`, `H` and `R - M = m^2 / (M + R)`; and the
/// logarithms as `ln_1p` forms (`ln B = ln_1p(-H^2 / ((1 + W^2) R^2))`). For a long common
/// edge (`W`, `H` small) the result tends to the 2D value `(w + h - sqrt(w^2 + h^2)) / (2 w)`.
///
/// The three lengths are in one unit; only their ratios count. `F21` follows by
/// [`reciprocity`](crate::reciprocity) with the areas `w l` and `h l`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `w`, `h`, `l` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: rectangle 1 in the plane z = 0 at the distance x from the common line,
/// rectangle 2 in the plane x = 0 at the height z, d the difference of the positions along the
/// line. The kernel is x z / (pi q^2), q = x^2 + z^2 + d^2. Let r^2 = x^2 + z^2 and H = (d^2 -
/// r^2) ln(q) / 4 + r d atan(d/r). Then H_d = d ln(q) / 2 + d / 2 + r atan(d/r), H_dd = ln(q) / 2
/// + 3 / 2 and H_ddxz = -2 x z / q^2, which is -2 times the kernel numerator form. The integral
/// over the two ends along the line changes the sign, so the 16-term signed sum of H over the
/// corners divided by 2 pi A1 is F12. With the common edge x0 = z0 = 0, equal ends along the line
/// (length `l`), and the widths `w` (in the plane z = 0) and `h`, the sum reduces to the closed
/// form of the code with A1 = w l.
///
/// # Usage
///
/// Use for rectangles in perpendicular planes sharing their full edge of length `l`.
/// Use [`parallel_rectangles`] for equal, opposed rectangles in parallel planes.
/// Source width `w`, target height `h`, and common edge `l` must be finite,
/// positive lengths in one unit. Swapping `w` and `h` reverses the direction;
/// do not confuse either width with the common edge.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `w`, `h` or `l` is not finite and greater than 0 (checked
/// in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::perpendicular_rectangles;
/// // Two unit squares with a common edge: F = 0.20004...
/// let f = perpendicular_rectangles(1.0_f64, 1.0, 1.0).unwrap();
/// assert!((f - 0.200_043_776_075_403).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`parallel_rectangles`] for rectangles in parallel planes. Use
/// [`reciprocity`](crate::reciprocity) with the areas w l and h l to get the other direction.
/// Use [`element_to_perpendicular_rectangle`](crate::element_to_perpendicular_rectangle) for a
/// small patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`parallel_rectangles`] uses parallel, directly opposed planes.
/// [`crate::reciprocity`] reverses direction using the areas `w * l` and `h * l`.
/// [`crate::element_to_perpendicular_rectangle`] uses a differential source.
///
/// # References
/// - Method: `docs/methods/rectangle_pairs.md#perpendicular_rectangles`.
/// - Siegel, R.; Howell, J. R., Thermal Radiation Heat Transfer (formula); locator missing; not
///   read by the authors.
/// - Howell, J. R., A Catalog of Radiation Heat Transfer Configuration Factors (online catalogue)
///   (formula); locator missing; not read by the authors.
pub fn perpendicular_rectangles<T: Float>(w: T, h: T, l: T) -> Result<T, Error> {
    check_positive("w", w)?;
    check_positive("h", h)?;
    check_positive("l", l)?;
    let x = w / l;
    let y = h / l;
    let xx = x * x;
    let yy = y * y;
    let r = x.hypot(y);
    let r2 = xx + yy;
    let (big, small) = if x >= y { (x, y) } else { (y, x) };
    let j = if small >= T::ONE {
        (x * (T::ONE / x).atan() + y * (T::ONE / y).atan()) - r * (T::ONE / r).atan()
    } else {
        let dr = small * small / (big + r);
        ((T::PI * big * small / ((big + small) + r) - small * small.atan()) + dr * r.atan())
            + big * (dr / (T::ONE + r * big)).atan()
    };
    let lsum = (((xx / ((T::ONE + xx) + yy)) * yy).ln_1p() + xx * log_part(x, y, r, r2))
        + yy * log_part(y, x, r, r2);
    finite_value((j + T::from_f64(0.25) * lsum) / (T::PI * x))
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// The derivatives use the catalogue closed forms with a value-with-derivatives type; the
// stable forms of the plain code (series, the choice by the smaller of `W` and `H`) are
// algebraic forms of the same function, so they are no seams.

use crate::uncertain::{D, uncertain_fn};

fn all_positive<const N: usize>(_x: &[f64; N]) -> [(f64, f64); N] {
    [(0.0, f64::INFINITY); N]
}

fn grad_parallel_rectangles(x: &[f64; 3]) -> [f64; 3] {
    let one = D::<3>::c(1.0);
    let (a, b, c) = (D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2));
    let (x, y) = (a / c, b / c);
    let (p, q) = (x * x, y * y);
    let sx = (one + p).sqrt();
    let sy = (one + q).sqrt();
    let log = D::c(0.5) * (((one + p) * (one + q)) / (one + p + q)).ln();
    let t2 = x * (sy * (x / sy).atan() - x.atan());
    let t3 = y * (sx * (y / sx).atan() - y.atan());
    ((log + t2 + t3) / (x * y) * D::c(2.0 / core::f64::consts::PI)).g
}

fn grad_perpendicular_rectangles(x: &[f64; 3]) -> [f64; 3] {
    let one = D::<3>::c(1.0);
    let (w, h, l) = (D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2));
    let (x, y) = (w / l, h / l);
    let (xx, yy) = (x * x, y * y);
    let r2 = xx + yy;
    let r = r2.sqrt();
    let j = (x * (one / x).atan() + y * (one / y).atan()) - r * (one / r).atan();
    let s = one + xx + yy;
    let ln_a = (((one + xx) * (one + yy)) / s).ln();
    let ln_b = ((xx * s) / ((one + xx) * r2)).ln();
    let ln_c = ((yy * s) / ((one + yy) * r2)).ln();
    let lsum = ln_a + xx * ln_b + yy * ln_c;
    ((j + D::c(0.25) * lsum) / (D::c(core::f64::consts::PI) * x)).g
}

uncertain_fn! {
    /// [`parallel_rectangles`] with uncertain `a`, `b`, `c`.
    ///
    /// A warning `near_limit` names the first length that, plus or minus 2 standard deviations,
    /// reaches 0. There is no seam and no jump.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::rectangle_pairs::parallel_rectangles_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = parallel_rectangles_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!((f.value - 0.199_824_895_698_387).abs() < 1e-14);
    /// assert!(f.std_dev > 0.0);
    /// ```
    parallel_rectangles_u, parallel_rectangles_propagate, 3,
    parallel_rectangles, grad_parallel_rectangles, all_positive, [a, b, c]
}

uncertain_fn! {
    /// [`perpendicular_rectangles`] with uncertain `w`, `h`, `l`. Limits as for
    /// [`parallel_rectangles_u`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::rectangle_pairs::perpendicular_rectangles_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = perpendicular_rectangles_u(m(1.0_f64), m(1.0), m(1.0)).unwrap();
    /// assert!((f.value - 0.200_043_776_075_403).abs() < 1e-14);
    /// assert!(f.std_dev > 0.0);
    /// ```
    perpendicular_rectangles_u, perpendicular_rectangles_propagate, 3,
    perpendicular_rectangles, grad_perpendicular_rectangles, all_positive, [w, h, l]
}

#[cfg(test)]
mod tests {
    use super::d_term;
    use crate::Float;

    #[test]
    fn series_limit_uses_closed_form_for_overflowed_square() {
        // A finite side ratio may have an infinite square. At the threshold,
        // the specified closed form propagates it rather than using the series.
        assert!(Float::is_nan(d_term(0.25_f64, 0.0625, f64::INFINITY)));
        assert!(Float::is_nan(d_term(0.25_f32, 0.0625, f32::INFINITY)));
    }
}
