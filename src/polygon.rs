//! The view factor between two flat polygons in any position, by contour integration.
//!
//! The specification is in spec/polygon.yaml and the tests are in tests/polygon.rs.
//!
//! # Method
//!
//! Stokes' theorem turns the double area integral of the view factor into a double line
//! integral over the edges of the two polygons. With both polygons counterclockwise as seen from
//! their own front side, and the fronts facing each other,
//!
//! ```text
//! F_ab = 1 / (2 pi A_a) sum_i sum_j  int_i int_j  ln(r) (e_i . e_j) ds dt
//! ```
//!
//! where `r` is the distance of the two points, `e_i` and `e_j` are the unit directions of the
//! edges and `A_a` is the area of `a`. For two parallel squares that face each other the edges
//! run in opposite directions, so `e_i . e_j` is `-1` for the near pairs.
//!
//! For one edge of `b` (start `q`, direction `e`, length `L`) and a fixed point `p`, let
//! `u = (p - q) . e` and `d = |(p - q) x e|`. The inner integral has the closed form
//!
//! ```text
//! int_0^L ln r dt = (G(L - u) - G(-u)) / 2,   G(x) = x ln(x^2 + d^2) - 2 x + 2 d atan2(x, d)
//! ```
//!
//! `d` comes from the cross product, and `atan2` keeps the form stable when `p` is on the line
//! of the edge (`d = 0`: `G(x) = 2 x ln|x| - 2 x`, and `G(0) = 0`). The outer integral along each
//! edge of `a` uses 8-point Gauss-Legendre rules with adaptive bisection. Two edges that meet or
//! lie on one line have an integrable logarithmic singularity in the outer integrand; the
//! bisection divides towards the common point. For one and the same edge of length `L` the double
//! integral of `ln|s - t|` is `L^2 (ln L - 3/2)`.
//!
//! # What the function checks
//!
//! Each polygon has at least 3 corners, finite coordinates, an area above 0 and is flat within
//! `flat_tol` times its largest corner distance. Parts of a polygon behind the plane of the
//! other polygon cannot see it, so a polygon that crosses the plane of the other is cut at the
//! plane first (it must be convex; a non-convex polygon that crosses gives an error). When one
//! polygon is wholly behind the plane of the other (or in it), the result is 0.
//!
//! **Nothing between the two polygons is taken into account.** The result is the view factor of
//! the two surfaces in a transparent medium, without shading by a third surface.
//!
//! Units: give all lengths in one unit; the result does not depend on the unit. Corner points are
//! in order; the front side is the side from which the corners run counterclockwise.
//!
//! Accuracy: the error estimate is the sum of the differences between the coarse and the fine
//! rule of the accepted intervals, divided by `2 pi A_a`. The tolerance `rel_tol` is an absolute
//! tolerance on `F_ab` (a view factor is at most 1). For two polygons far apart compared with
//! their size the sum of the logarithm terms cancels, so the result then has an absolute error of
//! about `eps (distance / size)^2` times `ln` of the same ratio, not a relative one.
//!
//! No uncertainty variants (`_u`, `_propagate`) exist: the inputs are `3 (n_a + n_b)` coordinates
//! and the function has no closed-form derivative in them, so a first-order rule would need a
//! numerical difference quotient, and that is the caller's choice. The function is generic over
//! [`Float`], so `f32` inputs use the same code as `f64`.

use core::f64::consts::PI;

use crate::error::{Error, check_finite, require};
use crate::float::Float;

/// A point or a vector in space.
type V<T> = [T; 3];

/// The nodes of the 8-point Gauss-Legendre rule on `[-1, 1]` (the positive half).
const GL_X: [f64; 4] = [
    0.183_434_642_495_649_78,
    0.525_532_409_916_329,
    0.796_666_477_413_626_7,
    0.960_289_856_497_536_2,
];
/// The weights of the nodes of [`GL_X`].
const GL_W: [f64; 4] = [
    0.362_683_783_378_361_66,
    0.313_706_645_877_886_9,
    0.222_381_034_453_374_5,
    0.101_228_536_290_377_06,
];
/// The number of equal parts of each edge before the adaptive bisection.
const START_PARTS: u32 = 4;
/// The largest value of `max_depth`.
const MAX_DEPTH_LIMIT: u32 = 48;

/// The settings of [`polygon_view_factor`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolygonOptions<T: Float> {
    /// The flatness tolerance of a polygon: the largest distance of a corner from the plane,
    /// as a fraction of the largest distance between two corners. Greater than 0.
    pub flat_tol: T,
    /// The target absolute error of `F_ab`. Greater than 0. The rule cannot go below a few
    /// units of the machine epsilon: below that the intervals stop at the rounding floor.
    pub rel_tol: T,
    /// The largest depth of the bisection of an interval, 1 to 48.
    pub max_depth: u32,
    /// The largest number of accepted intervals for each edge of `a`. At least 1.
    pub max_leaves: u32,
}

impl<T: Float> Default for PolygonOptions<T> {
    /// The default settings for the float type: `flat_tol` 1e-8 and `rel_tol` 1e-10 for `f64`
    /// (1e-4 and 1e-5 for `f32`), `max_depth` 40 and `max_leaves` 2048.
    fn default() -> Self {
        let single = T::MANTISSA_DIGITS <= 24;
        Self {
            flat_tol: T::from_f64(if single { 1e-4 } else { 1e-8 }),
            rel_tol: T::from_f64(if single { 1e-5 } else { 1e-10 }),
            max_depth: 40,
            max_leaves: 2048,
        }
    }
}

/// The result of [`polygon_view_factor`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolygonResult<T: Float> {
    /// The view factor from `a` to `b`.
    pub f_ab: T,
    /// The view factor from `b` to `a`, `f_ab * area_a / area_b`.
    pub f_ba: T,
    /// The area of `a` (the whole polygon, also when it was cut), in the square of the length unit.
    pub area_a: T,
    /// The area of `b` (the whole polygon), in the square of the length unit.
    pub area_b: T,
    /// The estimate of the absolute error of `f_ab` from the adaptive quadrature.
    pub error_estimate: T,
}

/// The length of the work memory that [`polygon_view_factor`] needs for polygons with `n_a` and
/// `n_b` corners: `n_a + n_b + 2` points.
///
/// # Usage
///
/// Use it to size the `work` argument of [`polygon_view_factor`].
///
/// # See also
///
/// [`polygon_view_factor`] uses the work memory.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::polygon::polygon_work_len;
/// assert_eq!(polygon_work_len(4, 3), 9);
/// ```
///
/// # References
/// - Method: `docs/methods/polygon.md#polygon_work_len`.
/// - No published source is named: the method is a definition or is derived in the method page.
#[must_use]
pub const fn polygon_work_len(n_a: usize, n_b: usize) -> usize {
    n_a.saturating_add(n_b).saturating_add(2)
}

fn sub<T: Float>(a: V<T>, b: V<T>) -> V<T> {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot<T: Float>(a: V<T>, b: V<T>) -> T {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross<T: Float>(a: V<T>, b: V<T>) -> V<T> {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm<T: Float>(a: V<T>) -> T {
    dot(a, a).sqrt()
}

/// `a + s b`.
fn axpy<T: Float>(a: V<T>, s: T, b: V<T>) -> V<T> {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}

/// The corner `i` modulo the number of corners.
fn vtx<T: Float>(p: &[V<T>], i: usize) -> V<T> {
    p.get(i % p.len().max(1)).copied().unwrap_or([T::ZERO; 3])
}

/// The plane and the size of a flat polygon.
struct Plane<T: Float> {
    /// The unit normal to the front.
    n: V<T>,
    /// A point of the plane (the first corner).
    o: V<T>,
    /// The area.
    area: T,
    /// The largest distance of a corner from the first corner.
    size: T,
}

/// Checks a polygon and gives its plane (Newell's normal).
fn analyse<T: Float>(name: &'static str, p: &[V<T>], flat_tol: T) -> Result<Plane<T>, Error> {
    require(p.len() >= 3, name, "must have at least 3 corners")?;
    let o = vtx(p, 0);
    let mut nv = [T::ZERO; 3];
    let mut size = T::ZERO;
    for (i, q) in p.iter().enumerate() {
        for c in q {
            check_finite(name, *c)?;
        }
        let d = norm(sub(*q, o));
        if d > size {
            size = d;
        }
        let c = cross(sub(*q, o), sub(vtx(p, i + 1), o));
        nv = [nv[0] + c[0], nv[1] + c[1], nv[2] + c[2]];
    }
    let twice_area = norm(nv);
    require(
        twice_area.is_finite() && twice_area > T::ZERO,
        name,
        "must have an area greater than 0",
    )?;
    let n = [nv[0] / twice_area, nv[1] / twice_area, nv[2] / twice_area];
    let flat = p
        .iter()
        .all(|q| dot(n, sub(*q, o)).abs() <= flat_tol * size);
    require(flat, name, "must be flat within flat_tol")?;
    Ok(Plane {
        n,
        o,
        area: twice_area * T::HALF,
        size,
    })
}

/// True when the polygon is convex (turns the same way at every corner).
fn is_convex<T: Float>(p: &[V<T>], pl: &Plane<T>, tol: T) -> bool {
    (0..p.len()).all(|i| {
        let e1 = sub(vtx(p, i + 1), vtx(p, i));
        let e2 = sub(vtx(p, i + 2), vtx(p, i + 1));
        dot(cross(e1, e2), pl.n) >= -tol * norm(e1) * norm(e2)
    })
}

/// The signed distance of `q` from the plane, positive in front.
fn dist<T: Float>(pl: &Plane<T>, q: V<T>) -> T {
    dot(pl.n, sub(q, pl.o))
}

/// The smallest and the largest signed distance of the corners of `p` from the plane.
fn dist_range<T: Float>(pl: &Plane<T>, p: &[V<T>]) -> (T, T) {
    let mut lo = T::MAX;
    let mut hi = -T::MAX;
    for q in p {
        let d = dist(pl, *q);
        if d < lo {
            lo = d;
        }
        if d > hi {
            hi = d;
        }
    }
    (lo, hi)
}

/// Writes the part of the convex polygon `src` in front of the plane (corner distance at least
/// `-eps`) to `out`, minus `origin`, in the same order. Gives the number of points written; `out`
/// has room for `src.len() + 1` points.
fn clip<T: Float>(src: &[V<T>], out: &mut [V<T>], pl: &Plane<T>, eps: T, origin: V<T>) -> usize {
    let mut k = 0;
    let mut push = |v: V<T>| {
        if let Some(slot) = out.get_mut(k) {
            *slot = sub(v, origin);
            k += 1;
        }
    };
    for i in 0..src.len() {
        let c = vtx(src, i);
        let nx = vtx(src, i + 1);
        let dc = dist(pl, c);
        let dn = dist(pl, nx);
        let in_c = dc >= -eps;
        let in_n = dn >= -eps;
        if in_c {
            push(c);
        }
        if in_c != in_n {
            let mut t = dc / (dc - dn);
            if t < T::ZERO {
                t = T::ZERO;
            }
            if t > T::ONE {
                t = T::ONE;
            }
            push(axpy(c, t, sub(nx, c)));
        }
    }
    k
}

/// `integral of ln(r) dt` along an edge (start `q`, unit direction `e`, length `len`) seen from `p`.
fn edge_log<T: Float>(p: V<T>, q: V<T>, e: V<T>, len: T) -> T {
    let w = sub(p, q);
    let u = dot(w, e);
    let d = norm(cross(w, e));
    (g_term(len - u, d) - g_term(-u, d)) * T::HALF
}

/// The antiderivative of `ln(x^2 + d^2)`: `x ln(x^2 + d^2) - 2 x + 2 d atan2(x, d)`, with `d >= 0`.
fn g_term<T: Float>(x: T, d: T) -> T {
    let s = x * x + d * d;
    if s > T::ZERO {
        x * s.ln() - T::TWO * x + T::TWO * d * x.atan2(d)
    } else {
        T::ZERO
    }
}

/// The 8-point rule on `[lo, hi]`: the integral and the integral of the absolute value.
fn gl8<T: Float, F: Fn(T) -> T>(f: &F, lo: T, hi: T) -> (T, T) {
    let mid = (lo + hi) * T::HALF;
    let hw = (hi - lo) * T::HALF;
    let mut sum = T::ZERO;
    let mut abs_sum = T::ZERO;
    for (x, w) in GL_X.iter().zip(GL_W.iter()) {
        let dx = hw * T::from_f64(*x);
        let w = T::from_f64(*w);
        let (fp, fm) = (f(mid + dx), f(mid - dx));
        sum = sum + w * (fp + fm);
        abs_sum = abs_sum + w * (fp.abs() + fm.abs());
    }
    (hw * sum, hw.abs() * abs_sum)
}

/// The settings of one adaptive integral.
struct Ctx<T: Float> {
    /// The tolerance for each unit of length.
    tol_per_len: T,
    /// The rounding floor factor.
    floor: T,
    /// The largest depth.
    max_depth: u32,
    /// The largest number of accepted intervals.
    max_leaves: u32,
}

/// The running sums of one adaptive integral.
struct Acc<T: Float> {
    /// The integral.
    total: T,
    /// The sum of the differences of the rules of the accepted intervals.
    err: T,
    /// The number of accepted intervals.
    leaves: u32,
}

/// Bisects `[lo, hi]` until the coarse rule `whole` and the fine rule agree.
fn refine<T: Float, F: Fn(T) -> T>(
    f: &F,
    lo: T,
    hi: T,
    whole: T,
    depth: u32,
    ctx: &Ctx<T>,
    acc: &mut Acc<T>,
) {
    let mid = (lo + hi) * T::HALF;
    let (li, la) = gl8(f, lo, mid);
    let (ri, ra) = gl8(f, mid, hi);
    let fine = li + ri;
    let diff = (fine - whole).abs();
    let tol = ctx.tol_per_len * (hi - lo);
    let floor = ctx.floor * (la + ra);
    let bound = if tol > floor { tol } else { floor };
    if diff <= bound || depth >= ctx.max_depth || acc.leaves >= ctx.max_leaves {
        acc.total = acc.total + fine;
        acc.err = acc.err + diff;
        acc.leaves += 1;
    } else {
        refine(f, lo, mid, li, depth + 1, ctx, acc);
        refine(f, mid, hi, ri, depth + 1, ctx, acc);
    }
}

/// The double contour sum `S` of the polygons `pa` and `pb` (relative to one origin) and the
/// sum of the error estimates, both with the factor `2 pi A_a` still in them.
fn contour<T: Float>(pa: &[V<T>], pb: &[V<T>], tol_total: T, o: &PolygonOptions<T>) -> (T, T) {
    let mut perimeter = T::ZERO;
    for i in 0..pa.len() {
        perimeter = perimeter + norm(sub(vtx(pa, i + 1), vtx(pa, i)));
    }
    let ctx = Ctx {
        tol_per_len: tol_total / perimeter,
        floor: T::from_f64(32.0) * T::EPSILON,
        max_depth: o.max_depth,
        max_leaves: o.max_leaves,
    };
    let mut total = T::ZERO;
    let mut err = T::ZERO;
    for i in 0..pa.len() {
        let q0 = vtx(pa, i);
        let dv = sub(vtx(pa, i + 1), q0);
        let len = norm(dv);
        if len <= T::ZERO {
            continue;
        }
        let e = [dv[0] / len, dv[1] / len, dv[2] / len];
        let f = |s: T| -> T {
            let p = axpy(q0, s, e);
            let mut sum = T::ZERO;
            for j in 0..pb.len() {
                let r0 = vtx(pb, j);
                let rv = sub(vtx(pb, j + 1), r0);
                let rl = norm(rv);
                if rl > T::ZERO {
                    let ej = [rv[0] / rl, rv[1] / rl, rv[2] / rl];
                    sum = sum + dot(e, ej) * edge_log(p, r0, ej, rl);
                }
            }
            sum
        };
        let mut acc = Acc {
            total: T::ZERO,
            err: T::ZERO,
            leaves: 0,
        };
        let step = len / T::from_f64(f64::from(START_PARTS));
        for k in 0..START_PARTS {
            let lo = step * T::from_f64(f64::from(k));
            let hi = if k + 1 == START_PARTS {
                len
            } else {
                step * T::from_f64(f64::from(k + 1))
            };
            let (whole, _) = gl8(&f, lo, hi);
            refine(&f, lo, hi, whole, 0, &ctx, &mut acc);
        }
        total = total + acc.total;
        err = err + acc.err;
    }
    (total, err)
}

/// The result for polygons that cannot see each other.
fn zero_result<T: Float>(area_a: T, area_b: T) -> PolygonResult<T> {
    PolygonResult {
        f_ab: T::ZERO,
        f_ba: T::ZERO,
        area_a,
        area_b,
        error_estimate: T::ZERO,
    }
}

/// The view factor between two flat polygons `a` and `b` in any position.
///
/// `a` and `b` are lists of corner points `[x, y, z]` in order; the front side of a polygon is
/// the side from which its corners run counterclockwise. `work` is the work memory (no
/// allocation happens here): at least [`polygon_work_len`]`(a.len(), b.len())` points. `options`
/// are the tolerances, see [`PolygonOptions`].
///
/// The result has `F_ab`, `F_ba = F_ab A_a / A_b`, both areas and the error estimate. A polygon
/// that crosses the plane of the other is cut at the plane first (convex polygons only). Polygons
/// that face away from each other, or lie in one plane, give 0. Nothing between the two polygons
/// is taken into account. Lengths in one unit; areas in its square; angles do not occur.
///
/// Derivation: Start: for diffuse surfaces dF(1->2) = cos(b1) cos(b2) dA2 / (pi r^2); the kernel
/// is symmetric, so A1 F12 = A2 F21, and over a closed enclosure the factors sum to 1. Stokes'
/// theorem applied twice gives A1 F12 = (1 / (2 pi)) double contour integral of ln(r) dr1.dr2
/// over the edges of both polygons. For two edges the inner integral along one edge is
/// elementary; the outer integral is done by quadrature in the code. Edges on a common line are a
/// special case, taken as the limit. Parts of a polygon below the horizon of the other are
/// clipped away first, so that only visible parts contribute.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"a"` or `"b"` for fewer than 3 corners, a coordinate
/// that is not finite, an area that is not above 0, a polygon that is not flat, or a non-convex
/// polygon that crosses the plane of the other; `"work"` for a work memory that is too short;
/// `"options"` for `flat_tol` or `rel_tol` that is not finite and above 0, a `max_depth` outside
/// 1 to 48, or `max_leaves` of 0. [`Error::NoValue`] when the sum is not finite.
///
/// # Usage
///
/// Use it for two walls, panels or plates in any position that no closed form of the crate
/// covers.
///
/// # See also
///
/// [`crate::rectangle_pairs::parallel_rectangles`] and
/// [`crate::rectangle_pairs::perpendicular_rectangles`] are closed forms for fixed shapes;
/// [`crate::reciprocity`] gives the other direction.
///
/// # Examples
///
/// Two unit squares at the distance 1 that face each other (the closed form of the crate,
/// `parallel_rectangles`, gives the same value):
///
/// ```
/// use ricemath_viewfactor::parallel_rectangles;
/// use ricemath_viewfactor::polygon::{PolygonOptions, polygon_view_factor, polygon_work_len};
///
/// let a = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]];
/// // b faces down: its corners run clockwise seen from above.
/// let b = [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0], [1.0, 1.0, 1.0], [1.0, 0.0, 1.0]];
/// let mut work = [[0.0; 3]; 10];
/// assert!(work.len() >= polygon_work_len(4, 4));
/// let r = polygon_view_factor(&a, &b, &mut work, &PolygonOptions::<f64>::default()).unwrap();
/// assert!((r.f_ab - parallel_rectangles(1.0, 1.0, 1.0).unwrap()).abs() < 1e-8);
/// ```
///
/// # References
/// - Method: `docs/methods/polygon.md#polygon_view_factor`.
/// - unknown, Contour-integral form of the view factor between two flat polygons (the request text
///   for this function; no publication is named) (algorithm); locator missing; not read by the
///   authors.
/// - Note: The spec says read: via and names the request text for this function; that text is not a
///   publication, so it is a work here with read none.
pub fn polygon_view_factor<T: Float>(
    a: &[[T; 3]],
    b: &[[T; 3]],
    work: &mut [[T; 3]],
    options: &PolygonOptions<T>,
) -> Result<PolygonResult<T>, Error> {
    check_options(options)?;
    let pa = analyse("a", a, options.flat_tol)?;
    let pb = analyse("b", b, options.flat_tol)?;
    require(
        work.len() >= polygon_work_len(a.len(), b.len()),
        "work",
        "must hold at least a.len() + b.len() + 2 points",
    )?;
    let eps = options.flat_tol * if pa.size > pb.size { pa.size } else { pb.size };
    let (b_lo, b_hi) = dist_range(&pa, b);
    let (a_lo, a_hi) = dist_range(&pb, a);
    if b_hi <= eps || a_hi <= eps {
        return Ok(zero_result(pa.area, pb.area));
    }
    let tol = options.flat_tol;
    if b_lo < -eps {
        require(
            is_convex(b, &pb, tol),
            "b",
            "crosses the plane of a and is not convex",
        )?;
    }
    if a_lo < -eps {
        require(
            is_convex(a, &pa, tol),
            "a",
            "crosses the plane of b and is not convex",
        )?;
    }
    let origin = pa.o;
    let (wa, wb) = work
        .split_at_mut_checked(a.len() + 1)
        .ok_or(Error::InvalidInput {
            name: "work",
            reason: "must hold at least a.len() + b.len() + 2 points",
        })?;
    let ka = clip(a, wa, &pb, eps, origin);
    let kb = clip(b, wb, &pa, eps, origin);
    let (Some(ca), Some(cb)) = (wa.get(..ka), wb.get(..kb)) else {
        return Ok(zero_result(pa.area, pb.area));
    };
    if ka < 3 || kb < 3 {
        return Ok(zero_result(pa.area, pb.area));
    }
    let two_pi_a = T::from_f64(2.0 * PI) * pa.area;
    let (sum, err) = contour(ca, cb, options.rel_tol * two_pi_a, options);
    let f_ab = sum / two_pi_a;
    let f_ba = f_ab * pa.area / pb.area;
    if !(f_ab.is_finite() && f_ba.is_finite()) {
        return Err(Error::NoValue {
            reason: "the contour sum is not finite",
        });
    }
    Ok(PolygonResult {
        f_ab,
        f_ba,
        area_a: pa.area,
        area_b: pb.area,
        error_estimate: err / two_pi_a,
    })
}

/// Checks the options.
fn check_options<T: Float>(o: &PolygonOptions<T>) -> Result<(), Error> {
    check_finite("options", o.flat_tol)?;
    check_finite("options", o.rel_tol)?;
    require(
        o.flat_tol > T::ZERO,
        "options",
        "flat_tol must be greater than 0",
    )?;
    require(
        o.rel_tol > T::ZERO,
        "options",
        "rel_tol must be greater than 0",
    )?;
    require(
        (1..=MAX_DEPTH_LIMIT).contains(&o.max_depth),
        "options",
        "max_depth must be 1 to 48",
    )?;
    require(
        o.max_leaves >= 1,
        "options",
        "max_leaves must be at least 1",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_edge_double_integral() {
        // int_0^L int_0^L ln|s - t| dt ds = L^2 (ln L - 3/2), by the closed inner form.
        let len = 2.0_f64;
        let e = [1.0, 0.0, 0.0];
        let f = |s: f64| edge_log([s, 0.0, 0.0], [0.0, 0.0, 0.0], e, len);
        let ctx = Ctx {
            tol_per_len: 1e-13,
            floor: 32.0 * f64::EPSILON,
            max_depth: 48,
            max_leaves: 4096,
        };
        let mut acc = Acc {
            total: 0.0,
            err: 0.0,
            leaves: 0,
        };
        let (w, _) = gl8(&f, 0.0, len);
        refine(&f, 0.0, len, w, 0, &ctx, &mut acc);
        let want = len * len * (len.ln() - 1.5);
        assert!((acc.total - want).abs() < 1e-10, "{} vs {want}", acc.total);
    }

    #[test]
    fn unit_squares_at_distance_one() {
        let a = [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ];
        let b = [
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
        ];
        let mut w = [[0.0; 3]; 10];
        let r = polygon_view_factor(&a, &b, &mut w, &PolygonOptions::default());
        let want = crate::rectangle_pairs::parallel_rectangles(1.0_f64, 1.0, 1.0);
        assert!(r.is_ok_and(|r| want.is_ok_and(|w| (r.f_ab - w).abs() < 1e-8)));
    }
}
