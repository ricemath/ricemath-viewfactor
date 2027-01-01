//! The view-factor relations: reciprocity and the summation rule of an enclosure.
//!
//! Status: implemented in the seed (spec `spec/relations.yaml`). Every catalogue function of
//! the crate gives one view factor `F12`; these two relations give the others: the
//! reciprocity rule `A1 F12 = A2 F21` gives `F21`, and the summation rule (the view factors
//! from one surface of a closed enclosure sum to 1) gives the last unknown view factor of a
//! surface.

use crate::error::{
    Error, check_fraction, check_non_negative, check_positive, finite_value, require,
};
use crate::float::Float;

/// The view factor `F21` from `F12` by reciprocity: `F21 = F12 A1 / A2`.
///
/// `f12` is the view factor from surface 1 to surface 2, `a1` and `a2` are the areas of the
/// surfaces (in one unit; for a 2D configuration, the lengths of the cross sections).
///
/// Method: `f12 = 0` gives 0; else `r = f12 * (a1 / a2)`. A result greater than 1 by at
/// most `2 eps` (rounding) gives exactly 1.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `f12` finite in `[0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless view factor.
///
/// # Usage
///
/// Use a known dimensionless `f12` to obtain the reverse view factor `f21`.
/// Use [`summation_remainder`] to find a missing factor from an enclosure sum instead.
/// `f12` must be finite in `[0, 1]`; areas `a1`, `a2` must be finite and positive
/// in the same squared length unit (cross-section lengths in one unit for 2D).
/// Keep the source and target areas in order; incompatible areas and `f12` can give
/// an impossible reverse factor even though each input is individually valid.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `f12` is not finite or not in `[0, 1]` (name `"f12"`),
/// or an area is not finite and greater than 0 (`"a1"`, `"a2"`), checked in this order.
/// [`Error::NoValue`] when the computed result exceeds `1 + 2 eps`, including
/// overflow: the inputs do not belong to one pair of surfaces.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::reciprocity;
/// // A small sphere (area 1) inside a large one (area 4): F12 = 1 gives F21 = 1/4.
/// assert_eq!(reciprocity(1.0_f64, 1.0, 4.0), Ok(0.25));
/// ```
///
/// # How it fits
///
/// Call it after any function that gives F12 to get the other direction. Use
/// [`summation_remainder`] when you need the last share of an enclosure instead. Background:
/// [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`summation_remainder`] fills a missing contribution from one surface.
/// [`crate::concentric_spheres`] gives a reverse factor directly from two radii.
///
/// # References
/// - Method: `docs/methods/relations.md#reciprocity`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn reciprocity<T: Float>(f12: T, a1: T, a2: T) -> Result<T, Error> {
    check_fraction("f12", f12)?;
    check_positive("a1", a1)?;
    check_positive("a2", a2)?;
    if f12 <= T::ZERO {
        // Also when a1 / a2 overflows: 0 times infinity would be NaN.
        return Ok(T::ZERO);
    }
    let r = f12 * (a1 / a2);
    if r <= T::ONE {
        Ok(r)
    } else if r <= T::ONE + T::TWO * T::EPSILON {
        Ok(T::ONE)
    } else {
        Err(Error::NoValue {
            reason: "the reciprocity result is greater than 1",
        })
    }
}

/// The last view factor of a surface of an enclosure by the summation rule:
/// `1 - (sum of the known view factors)`.
///
/// `known` holds the other view factors from the same surface (to every other surface of the
/// enclosure, and to itself when it is concave). An empty slice gives 1.
///
/// Method: the sum `s` of the items in the order of the slice, `r = 1 - s`. A negative `r`
/// of at most `n eps` (`n` the number of items; rounding of the sum) gives exactly 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: each item finite in `[0, 1]` (dimensionless view factors). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use to find the last unknown view factor from one surface of a closed enclosure.
/// Use [`reciprocity`] when a factor in the reverse direction is known instead.
/// Each `known` item is dimensionless, finite, and in `[0, 1]`; an empty slice gives `1`.
/// Include all other destinations, including the source itself if concave.
/// Do not combine factors emitted by different surfaces or count a destination twice.
///
/// # Errors
///
/// [`Error::InvalidInput`] (name `"known"`) when an item is not finite or not in `[0, 1]`.
/// [`Error::NoValue`] when the computed sum exceeds `1 + n eps`,
/// where `n` is the slice length (smaller rounding excesses give exactly 0).
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::summation_remainder;
/// assert_eq!(summation_remainder(&[0.5_f64, 0.25]), Ok(0.25));
/// assert_eq!(summation_remainder::<f32>(&[]), Ok(1.0));
/// ```
///
/// # How it fits
///
/// Use it after you have found all but one view factor of a surface. Use [`reciprocity`] when
/// you know the reverse direction instead. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`reciprocity`] obtains a factor from its reverse direction and the areas.
/// [`crate::cylinder_side_to_self`] directly computes one concave surface's self-view.
///
/// # References
/// - Method: `docs/methods/relations.md#summation_remainder`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn summation_remainder<T: Float>(known: &[T]) -> Result<T, Error> {
    let mut sum = T::ZERO;
    let mut tol = T::ZERO;
    for &f in known {
        check_fraction("known", f)?;
        sum = sum + f;
        tol = tol + T::EPSILON;
    }
    let r = T::ONE - sum;
    if r >= T::ZERO {
        Ok(r)
    } else if r >= -tol {
        Ok(T::ZERO)
    } else {
        Err(Error::NoValue {
            reason: "the known view factors sum to more than 1",
        })
    }
}

/// Gray diffuse two-surface enclosure exchange factor, normalized to area `a1`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.
///
/// Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
/// irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
/// (e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
/// Two surfaces `e1`, `e2`, `a1`, `a2`, `f12`: the three resistances are in series, Q = (Eb1 -
/// Eb2) / ((1 - e1) / (e1 a1) + 1 / (a1 f12) + (1 - e2) / (e2 a2)). The code returns F with Q =
/// sigma a1 F (T1^4 - T2^4), so F = 1 / ((1 - e1) / e1 + 1 / f12 + (1 - e2) / e2 (a1 / a2)).
///
/// # Usage
/// Call it with the emissivities, the areas and the view factor `f12` of the two surfaces.
/// Multiply the result by `sigma*a1*(T1^4-T2^4)` to get the heat transfer.
/// For `q = sigma*a1*F*(T1^4-T2^4)`, return `1/((1-e1)/e1+1/f12+(1-e2)/e2*(a1/a2))`.
/// # Errors
/// [`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
/// Returns [`Error::NoValue`] if `F21 = f12 * (a1/a2) > 1` or arithmetic is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::relations::two_surface_exchange;
/// assert_eq!(two_surface_exchange(1.0_f64, 1.0, 1.0, 2.0, 0.5), Ok(0.5));
/// ```
/// # See also
/// [`reradiating_exchange`] adds an adiabatic third surface; [`shielded_plates_exchange`] for plates.
///
/// # References
/// - Method: `docs/methods/relations.md#two_surface_exchange`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn two_surface_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error> {
    let ratio = exchange_inputs(e1, e2, a1, a2, f12)?;
    finite_value(T::ONE / ((T::ONE - e1) / e1 + T::ONE / f12 + (T::ONE - e2) / e2 * ratio))
}

/// Exchange between two gray diffuse surfaces with a third, adiabatic surface.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `e1`, `e2`, `f12` in `(0, 1]` (dimensionless); `a1`, `a2` finite and > 0 in one area unit. The result is a dimensionless exchange factor.
///
/// Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
/// irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
/// (e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12). A
/// third surface that reradiates has no net flow, so J3 floats. For two flat or convex surfaces
/// the direct path a1 f12 is in parallel with the two paths in series, 1 / (1 / (a1 (1 - f12)) +
/// 1 / (a2 - a1 f12)), since F13 = 1 - f12 and a2 F23 = a2 - a1 f12. The sum of these two
/// conductances replaces 1 / (a1 f12) in the series of `two_surface_exchange` with `e1`, `e2`,
/// `a1`, `a2`.
///
/// # Usage
/// Same arguments as [`two_surface_exchange`]; `f12` is the direct view factor between the two
/// surfaces, and the third surface re-radiates all it receives.
/// Space conductance: `G = A1*F12 + 1/(1/(A1*(1-F12)) + 1/(A2*(1-F21)))`.
/// Normalize G by a1; missing paths contribute zero. Heat transfer is sigma*a1*F*(T1^4-T2^4).
/// # Errors
/// [`Error::InvalidInput`]: e1, e2, f12 outside (0,1] or areas not positive finite; argument order.
/// Returns [`Error::NoValue`] if `F21 > 1` or arithmetic is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::relations::reradiating_exchange;
/// assert_eq!(reradiating_exchange(1.0_f64, 1.0, 1.0, 1.0, 0.5), Ok(0.75));
/// ```
/// # See also
/// [`two_surface_exchange`] for an enclosure of two surfaces only.
///
/// # References
/// - Method: `docs/methods/relations.md#reradiating_exchange`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn reradiating_exchange<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error> {
    let ratio = exchange_inputs(e1, e2, a1, a2, f12)?;
    let left = T::ONE - f12;
    let right = T::ONE - f12 * ratio;
    let space = if left > T::ZERO && right > T::ZERO {
        f12 + left * right / (left * ratio + right)
    } else {
        f12
    };
    finite_value(T::ONE / ((T::ONE - e1) / e1 + T::ONE / space + (T::ONE - e2) / e2 * ratio))
}

/// Exchange factor for infinite parallel gray plates with `shields` identical shields.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `e1`, `e2`, `e_shield` in `(0, 1]` (dimensionless); `shields` is a count. The result is a dimensionless exchange factor.
///
/// Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
/// irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
/// (e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
/// Parallel plates of equal area with F = 1: the series of `e1`, `e2` is 1/e1 + 1/e2 - 1 per
/// area. Each adiabatic shield of emissivity `e_shield` adds two surface resistances (1 -
/// `e_s`)/`e_s` each and one space resistance 1, in total 2 (1 - `e_s`) / `e_s` + 1 = 2 / `e_s` - 1.
/// With `shields` shields F = 1 / (1/e1 + 1/e2 - 1 + shields (2 / `e_shield` - 1)).
///
/// # Usage
/// Pass the emissivities of the two plates, the emissivity of the shields and the shield count.
/// Zero shields gives the plain two-plate result.
/// Return `1/(1/e1 + 1/e2 - 1 + shields*(2/e_shield - 1))` for adiabatic shields.
/// # Errors
/// [`Error::InvalidInput`]: emissivities outside (0,1], in argument order, even with zero shields.
/// Returns [`Error::NoValue`] if arithmetic is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::relations::shielded_plates_exchange;
/// assert_eq!(shielded_plates_exchange(1.0_f32, 1.0, 1.0, 1), Ok(0.5));
/// ```
/// # See also
/// [`two_surface_exchange`] for finite surfaces with a known view factor.
///
/// # References
/// - Method: `docs/methods/relations.md#shielded_plates_exchange`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn shielded_plates_exchange<T: Float>(
    e1: T,
    e2: T,
    e_shield: T,
    shields: u32,
) -> Result<T, Error> {
    check_emissivity("e1", e1)?;
    check_emissivity("e2", e2)?;
    check_emissivity("e_shield", e_shield)?;
    let extra = if shields == 0 {
        T::ZERO
    } else {
        T::from_f64(f64::from(shields)) * (T::TWO / e_shield - T::ONE)
    };
    finite_value(T::ONE / (T::ONE / e1 + T::ONE / e2 - T::ONE + extra))
}

fn check_emissivity<T: Float>(name: &'static str, e: T) -> Result<(), Error> {
    check_positive(name, e)?;
    require(e <= T::ONE, name, "must be at most 1")
}

fn exchange_inputs<T: Float>(e1: T, e2: T, a1: T, a2: T, f12: T) -> Result<T, Error> {
    check_emissivity("e1", e1)?;
    check_emissivity("e2", e2)?;
    check_positive("a1", a1)?;
    check_positive("a2", a2)?;
    check_emissivity("f12", f12)?;
    let ratio = finite_value(a1 / a2)?;
    if f12 * ratio > T::ONE {
        return Err(Error::NoValue {
            reason: "the reciprocity result is greater than 1",
        });
    }
    Ok(ratio)
}

/// Net outward heat flows of an n-surface gray diffuse enclosure.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `n >= 1`; `f` finite in `[0, 1]` (dimensionless), `area` finite and > 0 (area unit A), `emissivity` in `(0, 1]`, `eb` finite and >= 0 (power per area, unit E). Each `q` is a heat flow in units of E times A.
///
/// Derivation: Start: a gray diffuse surface has the radiosity J = e Eb + (1 - e) G, G the
/// irradiation, and the net flow Q = A (J - G) = (Eb - J) e A / (1 - e), a resistance (1 - e) /
/// (e A) between Eb and J. Between surfaces Q12 = A1 F12 (J1 - J2), a resistance 1 / (A1 F12).
/// For an enclosure of `n` surfaces, balance of the radiosity: `J_i` = `e_i` `Eb_i` + (1 - `e_i`)
/// `sum_j` `F_ij` `J_j`, that is `J_i` - (1 - `e_i`) `sum_j` `F_ij` `J_j` = `e_i` `Eb_i`, a
/// linear system. Its matrix has the diagonal 1 - (1 - `e_i`) `F_ii` and the off-diagonal sum of
/// absolute values (1 - `e_i`)(1 - `F_ii`) at most, so for `e_i` > 0 the diagonal dominates and
/// the system has one solution. The net flow is `Q_i` = `A_i` (`J_i` - `sum_j` `F_ij` `J_j`) =
/// `A_i` `sum_j` `F_ij` (`J_i` - `J_j`), since the rows of F sum to 1.
///
/// # Usage
/// Supply row-major `f` (n by n, finite in `[0,1]`), positive areas, emissivities in (0,1], and finite
/// nonnegative black-body emissive powers `eb`. Reciprocity is the caller's responsibility.
/// Rows must sum to 1 within 2^-10; no normalization. Work needs n*(n+1), q exactly n.
/// Solve `J_i-(1-e_i)*sum(F_ij*J_j)=e_i*eb_i` by partial-pivot Gaussian elimination
/// (first maximum, ascending rows), then back substitution.
/// Back substitution precedes `q_i=A_i*(J_i-sum(F_ij*J_j))`, also for black surfaces.
/// # Errors
/// [`Error::InvalidInput`] names `n` (>=1), `f`, `area`, `emissivity`, `eb`, `work`,
/// `q`, checked in that order. Slice sizes must match; sizes must fit usize.
/// [`Error::NoValue`] indicates a zero pivot or nonfinite arithmetic or heat flow.
/// # Examples
/// ```
/// use ricemath_viewfactor::relations::gray_enclosure_heat_flows;
/// gray_enclosure_heat_flows(1, &[1.0_f64], &[1.0], &[1.0], &[10.0],
///     &mut [0.0; 2], &mut [0.0])?;
/// # Ok::<(), ricemath_viewfactor::Error>(())
/// ```
/// # See also
/// [`two_surface_exchange`] gives the closed two-surface exchange factor.
///
/// # References
/// - Method: `docs/methods/relations.md#gray_enclosure_heat_flows`.
/// - No published source is named: the method is a definition or is derived in the method page.
pub fn gray_enclosure_heat_flows<T: Float>(
    n: usize,
    f: &[T],
    area: &[T],
    emissivity: &[T],
    eb: &[T],
    work: &mut [T],
    q: &mut [T],
) -> Result<(), Error> {
    require(n >= 1, "n", "must be at least 1")?;
    let square = n.checked_mul(n);
    require(square == Some(f.len()), "f", "needs n*n entries")?;
    for row in f.chunks_exact(n) {
        let mut sum = T::ZERO;
        for &value in row {
            check_fraction("f", value)?;
            sum = sum + value;
        }
        let near_one = (sum - T::ONE).abs() <= T::from_f64(1.0 / 1024.0);
        require(near_one, "f", "row must sum to 1")?;
    }
    require(area.len() == n, "area", "must have n entries")?;
    for &value in area {
        check_positive("area", value)?;
    }
    require(emissivity.len() == n, "emissivity", "must have n entries")?;
    for &value in emissivity {
        check_emissivity("emissivity", value)?;
    }
    require(eb.len() == n, "eb", "must have n entries")?;
    for &value in eb {
        check_non_negative("eb", value)?;
    }
    // The validated n*n size also guarantees n+1 fits usize.
    let width = n + 1;
    let fits = n.checked_mul(width).is_some_and(|s| work.len() >= s);
    require(fits, "work", "needs n*(n+1) entries")?;
    require(q.len() == n, "q", "must have n entries")?;
    for (i, ((row, &e), &power)) in f.chunks_exact(n).zip(emissivity).zip(eb).enumerate() {
        for (j, &factor) in row.iter().enumerate() {
            *cell(work, i * width + j)? =
                (if i == j { T::ONE } else { T::ZERO }) - (T::ONE - e) * factor;
        }
        *cell(work, i * width + n)? = e * power;
    }
    solve_radiosity(n, width, work)?;
    for (i, ((row, &a), output)) in f.chunks_exact(n).zip(area).zip(q).enumerate() {
        let mut irradiation = T::ZERO;
        for (j, &factor) in row.iter().enumerate() {
            irradiation = irradiation + factor * *cell(work, j * width + n)?;
        }
        *output = finite_value(a * (*cell(work, i * width + n)? - irradiation))?;
    }
    Ok(())
}
fn solve_radiosity<T: Float>(n: usize, width: usize, work: &mut [T]) -> Result<(), Error> {
    for k in 0..n {
        let mut pivot = k;
        for i in k + 1..n {
            if cell(work, i * width + k)?.abs() > cell(work, pivot * width + k)?.abs() {
                pivot = i;
            }
        }
        for j in 0..width {
            work.swap(k * width + j, pivot * width + j);
        }
        let diagonal = *cell(work, k * width + k)?;
        if diagonal == T::ZERO {
            return Err(Error::NoValue {
                reason: "zero pivot",
            });
        }
        for i in k + 1..n {
            let multiplier = *cell(work, i * width + k)? / diagonal;
            *cell(work, i * width + k)? = T::ZERO;
            for j in k + 1..width {
                let value = *cell(work, i * width + j)? - multiplier * *cell(work, k * width + j)?;
                *cell(work, i * width + j)? = value;
            }
        }
    }
    for i in (0..n).rev() {
        let mut rhs = *cell(work, i * width + n)?;
        for j in i + 1..n {
            rhs = rhs - *cell(work, i * width + j)? * *cell(work, j * width + n)?;
        }
        let diagonal = *cell(work, i * width + i)?;
        *cell(work, i * width + n)? = finite_value(rhs / diagonal)?;
    }
    Ok(())
}
fn cell<T>(values: &mut [T], index: usize) -> Result<&mut T, Error> {
    values.get_mut(index).ok_or(Error::NoValue {
        reason: "matrix index outside workspace",
    })
}

// Forms with an uncertainty (`_u`, `_propagate`): exact derivatives, see `crate::uncertain`.
// The ranges of the exchange forms include the rule `f12 a1 / a2 <= 1` that the plain call
// enforces: it is a domain boundary (an error in the plain call), reported as `near_limit`.
// In `reradiating_exchange` the plain code uses `space = f12` at the edge of that domain; the
// derivative here is that of the analytic form inside the domain, which is the limit from the
// side where the plain call is defined.

use crate::uncertain::{
    D, Measured, Propagated, Uncertain, UncertainError, assemble, uncertain_fn,
};

fn reciprocity_limits(x: &[f64; 3]) -> [(f64, f64); 3] {
    let p = f64::INFINITY;
    [
        (0.0, (x[2] / x[1]).min(1.0)),
        (0.0, if x[0] > 0.0 { x[2] / x[0] } else { p }),
        (x[1] * x[0], p),
    ]
}

fn grad_reciprocity(x: &[f64; 3]) -> [f64; 3] {
    let (f12, a1, a2) = (D::<3>::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2));
    (f12 * (a1 / a2)).g
}

/// Ranges of `e1, e2, a1, a2, f12`.
fn exchange_limits(x: &[f64; 5]) -> [(f64, f64); 5] {
    let p = f64::INFINITY;
    [
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, x[3] / x[4]),
        (x[2] * x[4], p),
        (0.0, (x[3] / x[2]).min(1.0)),
    ]
}

fn grad_two_surface(x: &[f64; 5]) -> [f64; 5] {
    let one = D::<5>::c(1.0);
    let (e1, e2) = (D::var(x[0], 0), D::var(x[1], 1));
    let (a1, a2, f12) = (D::var(x[2], 2), D::var(x[3], 3), D::var(x[4], 4));
    (one / ((one - e1) / e1 + one / f12 + (one - e2) / e2 * (a1 / a2))).g
}

fn grad_reradiating(x: &[f64; 5]) -> [f64; 5] {
    let one = D::<5>::c(1.0);
    let (e1, e2) = (D::var(x[0], 0), D::var(x[1], 1));
    let (a1, a2, f12) = (D::var(x[2], 2), D::var(x[3], 3), D::var(x[4], 4));
    let ratio = a1 / a2;
    let left = one - f12;
    let right = one - f12 * ratio;
    let den = left * ratio + right;
    let space = if den.v > 0.0 {
        f12 + left * right / den
    } else {
        f12
    };
    (one / ((one - e1) / e1 + one / space + (one - e2) / e2 * ratio)).g
}

uncertain_fn! {
    /// [`reciprocity`] with uncertain `f12`, `a1`, `a2`. A warning `near_limit` names an input
    /// when it, plus or minus 2 standard deviations, leaves the range in which the result is
    /// in `[0, 1]`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::relations::reciprocity_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = reciprocity_u(m(0.5_f64), m(1.0), m(4.0)).unwrap();
    /// assert!((f.value - 0.125).abs() < 1e-15);
    /// ```
    reciprocity_u, reciprocity_propagate, 3,
    reciprocity, grad_reciprocity, reciprocity_limits, [f12, a1, a2]
}

uncertain_fn! {
    /// [`two_surface_exchange`] with uncertain `e1`, `e2`, `a1`, `a2`, `f12`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::relations::two_surface_exchange_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = two_surface_exchange_u(m(0.8_f64), m(0.7), m(1.0), m(2.0), m(0.5)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    two_surface_exchange_u, two_surface_exchange_propagate, 5,
    two_surface_exchange, grad_two_surface, exchange_limits, [e1, e2, a1, a2, f12]
}

uncertain_fn! {
    /// [`reradiating_exchange`] with uncertain `e1`, `e2`, `a1`, `a2`, `f12`.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::relations::reradiating_exchange_u;
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let m = |v| Measured::new(v, 0.01).unwrap();
    /// let f = reradiating_exchange_u(m(0.8_f64), m(0.7), m(1.0), m(2.0), m(0.5)).unwrap();
    /// assert!(f.std_dev > 0.0);
    /// ```
    reradiating_exchange_u, reradiating_exchange_propagate, 5,
    reradiating_exchange, grad_reradiating, exchange_limits, [e1, e2, a1, a2, f12]
}

fn grad_shielded(x: &[f64; 3], shields: u32) -> [f64; 3] {
    let one = D::<3>::c(1.0);
    let (e1, e2, es) = (D::var(x[0], 0), D::var(x[1], 1), D::var(x[2], 2));
    let extra = D::c(f64::from(shields)) * (D::c(2.0) / es - one);
    (one / (one / e1 + one / e2 - one + extra)).g
}

/// [`shielded_plates_exchange`] with uncertain `e1`, `e2`, `e_shield`; the shield count stays
/// an integer. A warning `near_limit` names an emissivity that, plus or minus 2 standard
/// deviations, leaves `(0, 1]`.
///
/// # Errors
///
/// [`UncertainError`]: a nominal value that the plain call refuses, or a bad standard deviation.
///
/// # Usage
///
/// Give each emissivity as a measured number; the shield count stays an integer.
///
/// # See also
///
/// [`shielded_plates_exchange`] is the plain call.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::relations::shielded_plates_exchange_u;
/// use ricemath_viewfactor::uncertain::Measured;
/// let m = |v| Measured::new(v, 0.01).unwrap();
/// let f = shielded_plates_exchange_u(m(0.8_f32), m(0.8), m(0.1), 2).unwrap();
/// assert!(f.std_dev > 0.0);
/// ```
///
/// # References
/// - Same method as `shielded_plates_exchange`; see its entry in `docs/bibliography/functions.toml`.
pub fn shielded_plates_exchange_u<T: Float>(
    e1: Measured<T>,
    e2: Measured<T>,
    e_shield: Measured<T>,
    shields: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let a = [e1, e2, e_shield];
    Ok(shielded_plates_exchange_propagate(
        a.map(|m| m.value()),
        a.map(|m| m.std_dev()),
        None,
        shields,
    )?
    .output)
}

/// The lower-level form of [`shielded_plates_exchange_u`]: arrays of values and standard
/// deviations of `e1, e2, e_shield`, an optional correlation matrix, the shield count, and the
/// full gradient (also for an exact input).
///
/// # Errors
///
/// [`UncertainError::Plain`] for a nominal value that the plain call refuses;
/// [`UncertainError::BadStdDev`]; [`UncertainError::BadCorrelation`].
///
/// # Usage
///
/// Use it for the gradient or a correlation matrix; `None` means no correlation.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::relations::shielded_plates_exchange_propagate;
/// let p = shielded_plates_exchange_propagate([1.0_f64, 1.0, 1.0], [0.0; 3], None, 1).unwrap();
/// assert_eq!(p.output.value, 0.5);
/// ```
///
/// # See also
///
/// [`shielded_plates_exchange_u`] takes measured numbers.
///
/// # References
/// - Same method as `shielded_plates_exchange`; see its entry in `docs/bibliography/functions.toml`.
pub fn shielded_plates_exchange_propagate<T: Float>(
    x: [T; 3],
    u: [T; 3],
    corr: Option<&[[T; 3]; 3]>,
    shields: u32,
) -> Result<Propagated<T, 3>, UncertainError> {
    let v = shielded_plates_exchange(x[0], x[1], x[2], shields)?;
    let xf = x.map(Float::to_f64);
    assemble(
        v,
        grad_shielded(&xf, shields),
        x,
        u,
        corr,
        ["e1", "e2", "e_shield"],
        [(0.0, 1.0); 3],
    )
}

#[rustfmt::skip]
#[path = "generated/relations.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutation_tests {
    use super::solve_radiosity;
    use crate::Error;

    #[test]
    fn pivoting_reaches_later_rows_and_columns() -> Result<(), Error> {
        // Three independent equations: y=2, 2z=6, 4x=4.
        let mut work = [
            0.0_f64, 1.0, 0.0, 2.0, 0.0, 0.0, 2.0, 6.0, 4.0, 0.0, 0.0, 4.0,
        ];
        solve_radiosity(3, 4, &mut work)?;
        assert_eq!(
            work,
            [4.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 2.0, 3.0]
        );
        Ok(())
    }

    #[test]
    fn largest_pivot_wins_over_later_smaller_candidate() -> Result<(), Error> {
        // Substitution of (1,2,3) satisfies all three integer equations.
        let mut work = [
            1.0_f64, 1.0, 1.0, 6.0, 4.0, 2.0, 1.0, 11.0, 2.0, 8.0, 2.0, 24.0,
        ];
        solve_radiosity(3, 4, &mut work)?;
        // The first pivot must be 4, rather than the later candidate 2.
        assert_eq!(work.first().copied(), Some(4.0));
        for (row, expected) in work.chunks_exact(4).zip([1.0, 2.0, 3.0]) {
            let solved = row.last().copied().ok_or(Error::NoValue {
                reason: "missing solution",
            })?;
            assert!(libm::fabs(solved - expected) <= 8.0 * f64::EPSILON);
        }
        Ok(())
    }

    #[test]
    fn equal_magnitude_pivots_keep_first_row() -> Result<(), Error> {
        // x=1 and -x+y=1 have solution (1,2); equal pivot magnitudes
        // must retain the first equation, as required by the solver order.
        let mut work = [1.0_f64, 0.0, 1.0, -1.0, 1.0, 1.0];
        solve_radiosity(2, 3, &mut work)?;
        assert_eq!(work, [1.0, 0.0, 1.0, 0.0, 1.0, 2.0]);
        Ok(())
    }
}
