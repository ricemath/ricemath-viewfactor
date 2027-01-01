//! Two parallel rectangles in any position, with edges parallel to the axes.
//!
//! The view factor is the corner-function sum of the catalogues. Every length is divided
//! by the plane distance first. The 16 terms cancel when the rectangles are small or far
//! apart; the fixture scale is the size of those terms.

use crate::error::{Error, check_finite, check_positive, finite_value, require};
use crate::float::Float;

/// An axis-parallel rectangle given by the corners `(x0, y0)` and `(x1, y1)`.
///
/// Units: all four coordinates and the other lengths of a call use one length unit.
/// Domain: finite coordinates with `x0 < x1` and `y0 < y1`. Construction stores values
/// without checking; a consuming view-factor function returns [`Error::InvalidInput`]
/// under `r1` or `r2` for invalid bounds and [`Error::NoValue`] for arithmetic failure.
/// API-contract basis: the Cartesian bounds used by `spec/offset_rectangles.yaml`
/// and `spec/perp_offset.yaml`; this data type introduces no empirical formula.
///
/// ```
/// use ricemath_viewfactor::{Rect, parallel_rectangles_offset};
/// let square = Rect { x0: 0.0_f64, x1: 1.0, y0: 0.0, y1: 1.0 };
/// let factor = parallel_rectangles_offset(square, square, 1.0).unwrap();
/// assert!((0.0..=1.0).contains(&factor));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect<T> {
    /// The finite first x coordinate in the call's length unit (`x0 < x1`).
    pub x0: T,
    /// The finite second x coordinate in the call's length unit (`x0 < x1`).
    pub x1: T,
    /// The finite first y coordinate in the call's length unit (`y0 < y1`).
    pub y0: T,
    /// The finite second y coordinate in the call's length unit (`y0 < y1`).
    pub y1: T,
}

/// Finite coordinates, then `x0 < x1` and `y0 < y1`, all reported under `name`.
fn check_rect<T: Float>(name: &'static str, r: Rect<T>) -> Result<(), Error> {
    check_finite(name, r.x0)?;
    check_finite(name, r.x1)?;
    check_finite(name, r.y0)?;
    check_finite(name, r.y1)?;
    require(
        r.x0 < r.x1 && r.y0 < r.y1,
        name,
        "x0 must be less than x1 and y0 less than y1",
    )
}

/// Corner term `g(x, y)` at plane distance 1: `hy = hypot(y, 1)`, `hx = hypot(x, 1)`.
fn corner<T: Float>(x: T, y: T) -> T {
    let hy = y.hypot(T::ONE);
    let hx = x.hypot(T::ONE);
    (x * hy * (x / hy).atan() + y * hx * (y / hx).atan())
        - T::from_f64(0.5) * (x * x + y * y).ln_1p()
}

/// The view factor from rectangle `r1` to rectangle `r2`.
/// Use it for any two parallel rectangles.
///
/// The two rectangles lie in parallel planes a distance `z` apart, and every edge is
/// parallel to the x or the y axis. `r1` is in the plane `z = 0` and `r2` is in the
/// plane at distance `z`. With corners `(x_i, y_j)` of `r1` and `(u_k, v_m)` of `r2`,
/// the catalogue sum is
///
/// ```text
/// A1 F12 = 1 / (2 pi) sum (-1)^(i+j+k+m) G(u_k - x_i, v_m - y_j)
/// G(x, y) = x sqrt(y^2 + z^2) atan(x / sqrt(y^2 + z^2))
///         + y sqrt(x^2 + z^2) atan(y / sqrt(x^2 + z^2))
///         - z^2 / 2 ln(x^2 + y^2 + z^2)
/// ```
///
/// The function divides every length by `z` and sums the 16 terms of
/// `g(x, y) = x hy atan(x / hy) + y hx atan(y / hx) - 1/2 ln(1 + x^2 + y^2)`,
/// with `hy = hypot(y, 1)` and `hx = hypot(x, 1)`. A term is added when `i + j + k + m`
/// is even and subtracted when it is odd. The sum cancels when the rectangles are small
/// or far apart. Equal rectangles directly opposed give the value of
/// [`parallel_rectangles`](crate::parallel_rectangles).
///
/// Coordinates and `z` are in one unit; only their ratios count.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `z` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: A1 F12 = double integral of z^2 / (pi q^2) dA1 dA2, q = x^2 + y^2 + z^2
/// with x, y the coordinate differences; take the unit z. Let g(x, y) = x hy atan(x/hy) + y hx
/// atan(y/hx) - ln(1 + x^2 + y^2) / 2, hx = sqrt(1 + x^2), hy = sqrt(1 + y^2). Then `g_x` = hy
/// atan(x/hy) + (x y / hx) atan(y/hx) (the rational terms cancel), `g_xx` = 1/hx^2 + y atan(y/hx)
/// / hx^3, and `g_xxyy` = 1/(hx^2 q) + (q - 2 y^2) / (hx^2 q^2) = 2 / q^2 with q - y^2 = hx^2. So
/// `g_xxyy` is the kernel, up to the factor 1/(2 pi). Integration over the four coordinates,
/// where the kernel depends only on differences, gives the 16-term sum of g with the signs
/// (-1)^(i+j+k+m), and F12 = sum / (2 pi A1) in units of z. For `r1` and `r2` at the height `z`
/// the four x ends and four y ends (differences x1 - x2 and y1 - y2) are the corners of the sum,
/// so F12 = sum / (2 pi A1) with A1 the area of `r1`, the lengths scaled by `z`.
///
/// # Usage
///
/// Use for facing parallel rectangles with parallel edges, including unequal or shifted ones.
/// Prefer [`crate::parallel_rectangles`] for equal, directly opposed rectangles.
/// Each [`Rect`] has finite coordinates with `x0 < x1` and `y0 < y1`;
/// plane separation `z` must be finite and positive. All coordinates and `z` share one unit.
/// Coordinates may be negative, but reversed bounds are invalid. Small or distant targets
/// cause cancellation in the corner sum; prefer `f64` when this loss matters.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"r1"` when a coordinate of `r1` is not finite,
/// or when `x0 >= x1` or `y0 >= y1` (the four coordinates are checked, then the two
/// inequalities). The same checks use the name `"r2"`. The name `"z"` when `z` is not
/// finite and greater than 0. The checks run in the order `r1`, `r2`, `z`.
/// [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::{parallel_rectangles_offset, Rect};
/// let r = Rect {
///     x0: 0.0_f64,
///     x1: 1.0,
///     y0: 0.0,
///     y1: 1.0,
/// };
/// let f = parallel_rectangles_offset(r, r, 1.0).unwrap();
/// // Two unit squares at distance 1: F = 0.19982..., within 1e-12.
/// assert!((f - 0.199_824_895_698_387).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// Use [`parallel_rectangles`](crate::parallel_rectangles) for equal rectangles that face each
/// other straight on. Use [`perpendicular_rectangles`](crate::perpendicular_rectangles) when
/// the planes meet at a right angle. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`crate::parallel_rectangles`] uses a form without cancellation for equal opposed rectangles.
/// [`crate::perpendicular_rectangles`] handles rectangles sharing an edge in perpendicular planes.
///
/// # References
/// - Method: `docs/methods/offset_rectangles.md#parallel_rectangles_offset`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn parallel_rectangles_offset<T: Float>(r1: Rect<T>, r2: Rect<T>, z: T) -> Result<T, Error> {
    check_rect("r1", r1)?;
    check_rect("r2", r2)?;
    check_positive("z", z)?;
    // Operation order of the stub. The fixture tolerances were measured for this sum.
    let mut total = T::ZERO;
    for (i, xi) in [r1.x0, r1.x1].into_iter().enumerate() {
        for (j, yj) in [r1.y0, r1.y1].into_iter().enumerate() {
            for (k, uk) in [r2.x0, r2.x1].into_iter().enumerate() {
                for (m, vm) in [r2.y0, r2.y1].into_iter().enumerate() {
                    let g = corner((uk - xi) / z, (vm - yj) / z);
                    total = if (i + j + k + m) % 2 == 0 {
                        total + g
                    } else {
                        total - g
                    };
                }
            }
        }
    }
    let area = ((r1.x1 - r1.x0) / z) * ((r1.y1 - r1.y0) / z);
    finite_value(total / ((T::TWO * T::PI) * area))
}

/// Perpendicular corner primitive; the polynomial in `d` cancels in the sum.
fn perpendicular_corner<T: Float>(x: T, z: T, d: T) -> T {
    let r = x.hypot(z);
    let q = r * r + d * d;
    if q == T::ZERO {
        return T::ZERO;
    }
    let angle = if r == T::ZERO {
        T::ZERO
    } else {
        r * d * (d / r).atan()
    };
    T::from_f64(0.25) * (d * d - r * r) * q.ln() + angle
}

/// View factor between perpendicular rectangles with parallel edges.
///
/// `r1` lies in z = 0; `r2` lies in x = 0, with its x fields denoting z.
/// Divide lengths by the largest extent, then evaluate the 16 terms in i/j/k/m order:
/// `A1 F12 = sum (-1)^(i+j+k+m) H(x_i,z_k,v_m-y_j)/(2 pi)`
/// `H = (d^2-r^2)/4 ln(r^2+d^2) + r d atan(d/r), r = hypot(x,z)`
/// `H(0,0,d) = d^2/2 ln(abs(d)); H(0,0,0) = 0; H(x,z,0) = -r^2/2 ln(r).`
/// Nonnegative x lower bounds; arbitrary y intervals. One unit; no clamping.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite [`Rect`] bounds with `x0 < x1`, `y0 < y1`, and `x0 >= 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// Derivation: Start: rectangle 1 in the plane z = 0 at the distance x from the common line,
/// rectangle 2 in the plane x = 0 at the height z, d the difference of the positions along the
/// line. The kernel is x z / (pi q^2), q = x^2 + z^2 + d^2. Let r^2 = x^2 + z^2 and H = (d^2 -
/// r^2) ln(q) / 4 + r d atan(d/r). Then `H_d` = d ln(q) / 2 + d / 2 + r atan(d/r), `H_dd` = ln(q)
/// / 2 + 3 / 2 and `H_ddxz` = -2 x z / q^2, which is -2 times the kernel numerator form. The
/// integral over the two ends along the line changes the sign, so the 16-term signed sum of H
/// over the corners divided by 2 pi A1 is F12. For `r1` and `r2` the corners are the end
/// coordinates of the two rectangles (x, z from the distances to the common line, d from the
/// differences along it), and A1 is the area of `r1`.
///
/// # Usage
/// Pass the two [`Rect`] values: `r1` in the plane z = 0 and `r2` in the plane x = 0.
///
/// # Errors
/// [`Error::InvalidInput`] names `"r1"` or `"r2"` for nonfinite coordinates,
/// unordered bounds or negative x0. Check rectangles in argument order, then signs.
/// [`Error::NoValue`] indicates nonfinite arithmetic, including area underflow.
///
/// # Examples
/// ```
/// use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset};
/// let r = Rect { x0: 0.0_f64, x1: 1.0, y0: 0.0, y1: 1.0 };
/// let f = perpendicular_rectangles_offset(r, r).unwrap();
/// assert!((f - ricemath_viewfactor::perpendicular_rectangles(1.0, 1.0, 1.0).unwrap()).abs() < 1e-14);
/// ```
///
/// # See also
/// [`crate::perpendicular_rectangles`] for rectangles that share an edge and need no offset.
///
/// # References
/// - Method: `docs/methods/offset_rectangles.md#perpendicular_rectangles_offset`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn perpendicular_rectangles_offset<T: Float>(r1: Rect<T>, r2: Rect<T>) -> Result<T, Error> {
    check_rect("r1", r1)?;
    check_rect("r2", r2)?;
    require(r1.x0 >= T::ZERO, "r1", "x0 must be at least 0")?;
    require(r2.x0 >= T::ZERO, "r2", "x0 must be at least 0")?;
    let mut scale = if r1.x1 > r2.x1 { r1.x1 } else { r2.x1 };
    for extent in [
        r1.y1 - r1.y0,
        r2.y1 - r2.y0,
        (r2.y1 - r1.y0).abs(),
        (r2.y0 - r1.y1).abs(),
    ] {
        if extent > scale {
            scale = extent;
        }
    }
    let mut total = T::ZERO;
    for (i, x) in [r1.x0, r1.x1].into_iter().enumerate() {
        for (j, y) in [r1.y0, r1.y1].into_iter().enumerate() {
            for (k, z) in [r2.x0, r2.x1].into_iter().enumerate() {
                for (m, v) in [r2.y0, r2.y1].into_iter().enumerate() {
                    let h = perpendicular_corner(x / scale, z / scale, (v - y) / scale);
                    total = if (i + j + k + m) % 2 == 0 {
                        total + h
                    } else {
                        total - h
                    };
                }
            }
        }
    }
    let area = ((r1.x1 - r1.x0) / scale) * ((r1.y1 - r1.y0) / scale);
    finite_value(total / ((T::TWO * T::PI) * area))
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// The corner function `g` is smooth everywhere, so there is no seam and no jump.

use crate::uncertain::{D, Measured, Propagated, Uncertain, UncertainError, assemble};

fn corner_d(x: D<9>, y: D<9>) -> D<9> {
    let one = D::c(1.0);
    let hy = (y * y + one).sqrt();
    let hx = (x * x + one).sqrt();
    (x * hy * (x / hy).atan() + y * hx * (y / hx).atan()) - D::c(0.5) * (one + x * x + y * y).ln()
}

fn grad_parallel_rectangles_offset(x: &[f64; 9]) -> [f64; 9] {
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8] = *x;
    let v = |i: usize, value: f64| D::<9>::var(value, i);
    let z = v(8, a8);
    let mut total = D::c(0.0);
    let (r1x, r1y) = ([v(0, a0), v(1, a1)], [v(2, a2), v(3, a3)]);
    let (r2x, r2y) = ([v(4, a4), v(5, a5)], [v(6, a6), v(7, a7)]);
    for (i, xi) in r1x.into_iter().enumerate() {
        for (j, yj) in r1y.into_iter().enumerate() {
            for (k, uk) in r2x.into_iter().enumerate() {
                for (m, vm) in r2y.into_iter().enumerate() {
                    let g = corner_d((uk - xi) / z, (vm - yj) / z);
                    total = if (i + j + k + m) % 2 == 0 {
                        total + g
                    } else {
                        total - g
                    };
                }
            }
        }
    }
    let area = ((r1x[1] - r1x[0]) / z) * ((r1y[1] - r1y[0]) / z);
    (total / (D::c(2.0 * core::f64::consts::PI) * area)).g
}

fn rect_limits(x: &[f64; 9]) -> [(f64, f64); 9] {
    let n = f64::NEG_INFINITY;
    let p = f64::INFINITY;
    [
        (n, x[1]),
        (x[0], p),
        (n, x[3]),
        (x[2], p),
        (n, x[5]),
        (x[4], p),
        (n, x[7]),
        (x[6], p),
        (0.0, p),
    ]
}

/// [`parallel_rectangles_offset`] with uncertain coordinates and `z`.
///
/// The coordinates of each [`Rect`] are [`Measured`] numbers. The `_propagate` form takes the
/// nine inputs in the order `r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1, z`. A
/// warning `near_limit` names a bound that, plus or minus 2 standard deviations, reaches its
/// partner (`x0` with `x1`, `y0` with `y1`) or `z` that reaches 0. There is no seam and no jump.
///
/// # Errors
///
/// [`UncertainError`]: a nominal value that the plain call refuses, or a bad standard deviation.
///
/// # Usage
///
/// Give each coordinate of both rectangles and the plane distance as a measured number.
///
/// # See also
///
/// [`parallel_rectangles_offset`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::offset_rectangles::{Rect, parallel_rectangles_offset_u};
/// use ricemath_viewfactor::uncertain::Measured;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = Rect { x0: m(0.0_f64), x1: m(1.0), y0: m(0.0), y1: m(1.0) };
/// let f = parallel_rectangles_offset_u(r, r, m(1.0)).unwrap();
/// assert!((f.value - 0.199_824_895_698_387).abs() < 1e-12);
/// assert!(f.std_dev > 0.0);
/// ```
///
/// # References
/// - Same method as `parallel_rectangles_offset`; see its entry in `docs/bibliography/functions.toml`.
pub fn parallel_rectangles_offset_u<T: Float>(
    r1: Rect<Measured<T>>,
    r2: Rect<Measured<T>>,
    z: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let a = [r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1, z];
    Ok(
        parallel_rectangles_offset_propagate(a.map(|m| m.value()), a.map(|m| m.std_dev()), None)?
            .output,
    )
}

/// The lower-level form of [`parallel_rectangles_offset_u`]: arrays of values and standard
/// deviations in the order `r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1, z`, an
/// optional correlation matrix, and the full gradient (also for an exact input).
///
/// # Errors
///
/// [`UncertainError::Plain`] for a nominal value that the plain call refuses;
/// [`UncertainError::BadStdDev`]; [`UncertainError::BadCorrelation`].
///
/// # Usage
///
/// Use it for a gradient or a correlation matrix; `None` means no correlation.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::offset_rectangles::parallel_rectangles_offset_propagate;
/// let x = [0.0_f64, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 1.0];
/// let p = parallel_rectangles_offset_propagate(x, [0.0; 9], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`parallel_rectangles_offset_u`] takes measured numbers.
///
/// # References
/// - Same method as `parallel_rectangles_offset`; see its entry in `docs/bibliography/functions.toml`.
pub fn parallel_rectangles_offset_propagate<T: Float>(
    x: [T; 9],
    u: [T; 9],
    corr: Option<&[[T; 9]; 9]>,
) -> Result<Propagated<T, 9>, UncertainError> {
    let [a0, a1, a2, a3, a4, a5, a6, a7, z] = x;
    let r1 = Rect {
        x0: a0,
        x1: a1,
        y0: a2,
        y1: a3,
    };
    let r2 = Rect {
        x0: a4,
        x1: a5,
        y0: a6,
        y1: a7,
    };
    let v = parallel_rectangles_offset(r1, r2, z)?;
    let xf = x.map(Float::to_f64);
    assemble(
        v,
        grad_parallel_rectangles_offset(&xf),
        x,
        u,
        corr,
        [
            "r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1", "z",
        ],
        rect_limits(&xf),
    )
}

/// Partial derivatives `(dH/dr, dH/dd)` of the perpendicular corner primitive. At `q = 0` both
/// are 0 (the limit). At `r = 0` and `d != 0`, `dH/dr = |d| pi/2`.
fn perpendicular_corner_partials(r: f64, d: f64) -> (f64, f64) {
    let q = r * r + d * d;
    if q == 0.0 {
        return (0.0, 0.0);
    }
    let lq = q.ln();
    let at = if r == 0.0 {
        core::f64::consts::FRAC_PI_2.copysign(d) * if d == 0.0 { 0.0 } else { 1.0 }
    } else {
        (d / r).atan()
    };
    let hr = -0.5 * r * lq + 0.5 * (d * d - r * r) * r / q + d * at - r * d * d / q;
    let hd = 0.5 * d * lq + 0.5 * (d * d - r * r) * d / q + r * at + r * r * d / q;
    (hr, hd)
}

/// Gradient of the view factor with respect to
/// `r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1`. For a corner with `x = z = 0` the
/// one-sided partial in `x` (or in `z`) holds the other one at 0, so `dr/dx = dr/dz = 1` there.
fn grad_perpendicular_rectangles_offset(x: &[f64; 8], value: f64) -> [f64; 8] {
    let mut scale = x[1].max(x[5]);
    for e in [
        x[3] - x[2],
        x[7] - x[6],
        (x[7] - x[2]).abs(),
        (x[6] - x[3]).abs(),
    ] {
        scale = scale.max(e);
    }
    let s = x.map(|v| v / scale);
    let area = (s[1] - s[0]) * (s[3] - s[2]);
    let mut g = [0.0_f64; 8];
    for (i, xi) in [s[0], s[1]].into_iter().enumerate() {
        for (j, yj) in [s[2], s[3]].into_iter().enumerate() {
            for (k, zk) in [s[4], s[5]].into_iter().enumerate() {
                for (m, vm) in [s[6], s[7]].into_iter().enumerate() {
                    let sign = if (i + j + k + m) % 2 == 0 { 1.0 } else { -1.0 };
                    let r = xi.hypot(zk);
                    let d = vm - yj;
                    let (hr, hd) = perpendicular_corner_partials(r, d);
                    let (rx, rz) = if r == 0.0 {
                        (1.0, 1.0)
                    } else {
                        (xi / r, zk / r)
                    };
                    for (idx, add) in [
                        (i, sign * hr * rx),
                        (2 + j, -sign * hd),
                        (4 + k, sign * hr * rz),
                        (6 + m, sign * hd),
                    ] {
                        if let Some(slot) = g.get_mut(idx) {
                            *slot += add;
                        }
                    }
                }
            }
        }
    }
    let norm = 2.0 * core::f64::consts::PI * area;
    for p in &mut g {
        *p /= norm;
    }
    // The area depends on r1 only: F = S / (2 pi A).
    g[0] += value / (s[1] - s[0]);
    g[1] -= value / (s[1] - s[0]);
    g[2] += value / (s[3] - s[2]);
    g[3] -= value / (s[3] - s[2]);
    g.map(|v| v / scale)
}

fn perpendicular_rect_limits(x: &[f64; 8]) -> [(f64, f64); 8] {
    let n = f64::NEG_INFINITY;
    let p = f64::INFINITY;
    [
        (0.0, x[1]),
        (x[0], p),
        (n, x[3]),
        (x[2], p),
        (0.0, x[5]),
        (x[4], p),
        (n, x[7]),
        (x[6], p),
    ]
}

/// [`perpendicular_rectangles_offset`] with uncertain coordinates.
///
/// The coordinates of each [`Rect`] are [`Measured`] numbers. The `_propagate` form takes the
/// eight inputs in the order `r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1`. A
/// warning `near_limit` names a bound that, plus or minus 2 standard deviations, reaches its
/// partner (`x0` with `x1`, `y0` with `y1`) or an `x0` that reaches 0. The corner function is
/// smooth in the interior, so there is no seam and no jump. At a corner with `r1.x = r2.x = 0`
/// (domain boundary `x0 = 0`) the derivative is the one-sided one, the other coordinate fixed.
///
/// # Errors
///
/// [`UncertainError`]: a nominal value that the plain call refuses, or a bad standard deviation.
///
/// # Usage
///
/// Give each coordinate of both rectangles as a measured number.
///
/// # See also
///
/// [`perpendicular_rectangles_offset`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::offset_rectangles::{Rect, perpendicular_rectangles_offset_u};
/// use ricemath_viewfactor::uncertain::Measured;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let r = Rect { x0: m(0.5_f64), x1: m(1.5), y0: m(0.0), y1: m(1.0) };
/// let f = perpendicular_rectangles_offset_u(r, r).unwrap();
/// assert!(f.std_dev > 0.0);
/// ```
///
/// # References
/// - Same method as `perpendicular_rectangles_offset`; see its entry in `docs/bibliography/functions.toml`.
pub fn perpendicular_rectangles_offset_u<T: Float>(
    r1: Rect<Measured<T>>,
    r2: Rect<Measured<T>>,
) -> Result<Uncertain<T>, UncertainError> {
    let a = [r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1];
    Ok(perpendicular_rectangles_offset_propagate(
        a.map(|m| m.value()),
        a.map(|m| m.std_dev()),
        None,
    )?
    .output)
}

/// The lower-level form of [`perpendicular_rectangles_offset_u`]: arrays of values and standard
/// deviations in the order `r1.x0, r1.x1, r1.y0, r1.y1, r2.x0, r2.x1, r2.y0, r2.y1`, an
/// optional correlation matrix, and the full gradient (also for an exact input).
///
/// # Errors
///
/// [`UncertainError::Plain`] for a nominal value that the plain call refuses;
/// [`UncertainError::BadStdDev`]; [`UncertainError::BadCorrelation`].
///
/// # Usage
///
/// Use it for a gradient or a correlation matrix; `None` means no correlation.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::offset_rectangles::perpendicular_rectangles_offset_propagate;
/// let x = [0.5_f64, 1.5, 0.0, 1.0, 0.5, 1.5, 0.0, 1.0];
/// let p = perpendicular_rectangles_offset_propagate(x, [0.0; 8], None).unwrap();
/// assert_eq!(p.output.std_dev, 0.0);
/// ```
///
/// # See also
///
/// [`perpendicular_rectangles_offset_u`] takes measured numbers.
///
/// # References
/// - Same method as `perpendicular_rectangles_offset`; see its entry in `docs/bibliography/functions.toml`.
pub fn perpendicular_rectangles_offset_propagate<T: Float>(
    x: [T; 8],
    u: [T; 8],
    corr: Option<&[[T; 8]; 8]>,
) -> Result<Propagated<T, 8>, UncertainError> {
    let [a0, a1, a2, a3, a4, a5, a6, a7] = x;
    let r1 = Rect {
        x0: a0,
        x1: a1,
        y0: a2,
        y1: a3,
    };
    let r2 = Rect {
        x0: a4,
        x1: a5,
        y0: a6,
        y1: a7,
    };
    let v = perpendicular_rectangles_offset(r1, r2)?;
    let xf = x.map(Float::to_f64);
    assemble(
        v,
        grad_perpendicular_rectangles_offset(&xf, v.to_f64()),
        x,
        u,
        corr,
        [
            "r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1",
        ],
        perpendicular_rect_limits(&xf),
    )
}

#[rustfmt::skip]
#[path = "generated/offset_rectangles.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod perpendicular_uncertainty_tests {
    use super::*;

    #[test]
    fn gradient_matches_central_difference() {
        let x = [0.3_f64, 1.4, -0.2, 0.9, 0.2, 1.1, 0.1, 1.3];
        let p = perpendicular_rectangles_offset_propagate(x, [0.01; 8], None).unwrap();
        for i in 0..8 {
            let h = 1e-6;
            let (mut a, mut b) = (x, x);
            a[i] += h;
            b[i] -= h;
            let f = |y: [f64; 8]| {
                perpendicular_rectangles_offset(
                    Rect {
                        x0: y[0],
                        x1: y[1],
                        y0: y[2],
                        y1: y[3],
                    },
                    Rect {
                        x0: y[4],
                        x1: y[5],
                        y0: y[6],
                        y1: y[7],
                    },
                )
                .unwrap()
            };
            let fd = (f(a) - f(b)) / (2.0 * h);
            assert!(
                (p.gradient[i] - fd).abs() < 1e-7,
                "{i}: {} {fd}",
                p.gradient[i]
            );
        }
    }
}
