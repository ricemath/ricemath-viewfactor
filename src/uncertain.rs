//! Numbers with an uncertainty: the types of the `_u` and `_propagate` functions.
//!
//! The plain functions of the crate do not use this module. A `_u` function takes one
//! [`Measured`] for each real input, in the order of the plain function, and gives an
//! [`Uncertain`] result whose `value` has the same bits as the plain result. The `_propagate`
//! form takes arrays and an optional correlation matrix and gives the gradient too.
//!
//! The output variance is the sum over `i` and `j` of `g[i] g[j] u[i] u[j] r[i][j]` with `g`
//! the partial derivatives, `u` the standard deviations and `r` the correlation matrix
//! (identity when none is given). The derivatives are exact (forward mode, private to the
//! crate); `f32` forms calculate the derivatives in `f64` and round once at the end.
//!
//! The types [`Measured`], [`Uncertain`], [`Warning`], [`WarningKind`], [`Unavailable`] and
//! [`Field`] are shared by the ricemath libraries: they are those of `ricemath_core::measured`.
//!
//! A warning `near_limit` says that the nominal value of an input plus or minus two standard
//! deviations leaves the range of that input. The result is complete in that case.

use core::cmp::Ordering;
use core::fmt;
use core::ops::{Add, Div, Mul, Sub};

use crate::error::Error;
use crate::float::Float;

pub use num_core::Fraction;
pub use num_core::measured::{Field, Measured, Unavailable, Uncertain, Warning, WarningKind};

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation is negative, infinite or NaN. `input` is empty when unknown.
    BadStdDev {
        /// The name of the input.
        input: &'static str,
    },
    /// The correlation matrix is not symmetric, has a diagonal other than 1, or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call refused the nominal values.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl From<num_core::measured::UncertainError> for UncertainError {
    fn from(e: num_core::measured::UncertainError) -> Self {
        use num_core::measured::UncertainError as Shared;
        match e {
            Shared::BadStdDev { input } => Self::BadStdDev { input },
            Shared::BadCorrelation { reason } => Self::BadCorrelation { reason },
            Shared::Unavailable(u) => Self::Unavailable(u),
            // The shared enum is non-exhaustive; a later variant is a bad standard deviation
            // with no known input.
            _ => Self::BadStdDev { input: "" },
        }
    }
}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The value, the standard deviation and the warning.
    pub output: Uncertain<T>,
    /// The partial derivative for each input, also for an exact input.
    pub gradient: [T; N],
}

/// Checks the correlation matrix: symmetric, unit diagonal, positive semidefinite.
fn check_corr<T: Float, const N: usize>(r: &[[T; N]; N]) -> Result<[[f64; N]; N], UncertainError> {
    let mut a = [[0.0_f64; N]; N];
    for (row, input) in a.iter_mut().zip(r) {
        for (entry, value) in row.iter_mut().zip(input) {
            *entry = value.to_f64();
            if !entry.is_finite() {
                return Err(UncertainError::BadCorrelation {
                    reason: "has an entry that is not finite",
                });
            }
        }
    }
    for (i, row) in a.iter().enumerate() {
        if row
            .get(i)
            .is_none_or(|entry| entry.partial_cmp(&1.0) != Some(Ordering::Equal))
        {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for (entry, other) in row.iter().zip(&a).take(i) {
            if other
                .get(i)
                .is_none_or(|other| entry.partial_cmp(other) != Some(Ordering::Equal))
            {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    check_positive_semidefinite(&a)?;
    Ok(a)
}

fn check_positive_semidefinite<const N: usize>(a: &[[f64; N]; N]) -> Result<(), UncertainError> {
    // Cholesky with a tolerance: a zero pivot needs a zero column.
    let bad = UncertainError::BadCorrelation {
        reason: "is not positive semidefinite",
    };
    let mut l = [[0.0_f64; N]; N];
    for (j, row) in a.iter().enumerate() {
        let lj = *l.get(j).ok_or(bad)?;
        let mut d = *row.get(j).ok_or(bad)?;
        for &entry in lj.iter().take(j) {
            d -= entry * entry;
        }
        if d < -1e-9 {
            return Err(bad);
        }
        let pivot = if d <= 1e-12 { 0.0 } else { libm::sqrt(d) };
        for (ai, li) in a.iter().zip(&mut l).skip(j + 1) {
            let mut s = *ai.get(j).ok_or(bad)?;
            for (&left, &right) in li.iter().zip(&lj).take(j) {
                s -= left * right;
            }
            if pivot == 0.0 {
                if s.abs() > 1e-9 {
                    return Err(bad);
                }
            } else {
                *li.get_mut(j).ok_or(bad)? = s / pivot;
            }
        }
        *l.get_mut(j).and_then(|row| row.get_mut(j)).ok_or(bad)? = pivot;
    }
    Ok(())
}

/// The combined standard deviation `sqrt(sum g_i g_j u_i u_j r_ij)` in `f64`.
///
/// A term with a zero deviation or a zero correlation adds nothing and is skipped, so an
/// infinite slope times zero does not make a NaN. When the plain sum is not finite, the sum is
/// taken again from the scaled terms `g_i u_i / m` with `m` the largest `|g_i u_i|`, and the
/// result is `m * sqrt(sum)`. When `m` is not finite, the result is NaN, which the caller
/// reports as an error.
fn combined_std<const N: usize>(g: &[f64; N], u: &[f64; N], r: &[[f64; N]; N]) -> f64 {
    let mut var = 0.0_f64;
    for ((&gi, &ui), row) in g.iter().zip(u).zip(r) {
        for ((&gj, &uj), &rij) in g.iter().zip(u).zip(row) {
            if ui == 0.0 || uj == 0.0 || rij == 0.0 {
                continue;
            }
            var += gi * gj * ui * uj * rij;
        }
    }
    if var.is_finite() {
        return libm::sqrt(var.max(0.0));
    }
    let mut m = 0.0_f64;
    for (&gi, &ui) in g.iter().zip(u) {
        let p = gi * ui;
        let a = if p < 0.0 { -p } else { p };
        if a > m {
            m = a;
        }
    }
    if !m.is_finite() || m == 0.0 {
        return f64::NAN;
    }
    let mut scaled = 0.0_f64;
    for ((&gi, &ui), row) in g.iter().zip(u).zip(r) {
        for ((&gj, &uj), &rij) in g.iter().zip(u).zip(row) {
            if ui == 0.0 || uj == 0.0 || rij == 0.0 {
                continue;
            }
            scaled += (gi * ui / m) * (gj * uj / m) * rij;
        }
    }
    m * libm::sqrt(scaled.max(0.0))
}

/// Builds the result from the plain value `v`, the gradient `g` (in `f64`), the inputs and
/// the open range `(lo, hi)` of each input.
pub(crate) fn assemble<T: Float, const N: usize>(
    v: T,
    g: [f64; N],
    x: [T; N],
    u: [T; N],
    corr: Option<&[[T; N]; N]>,
    names: [&'static str; N],
    limits: [(f64, f64); N],
) -> Result<Propagated<T, N>, UncertainError> {
    let mut uf = [0.0_f64; N];
    for ((dest, value), name) in uf.iter_mut().zip(u).zip(names) {
        if !value.is_finite() || value < T::ZERO {
            return Err(UncertainError::BadStdDev { input: name });
        }
        *dest = value.to_f64();
    }
    let r = match corr {
        Some(m) => check_corr(m)?,
        None => core::array::from_fn(|i| core::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })),
    };
    if g.iter().any(|d| !d.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the slope of the output is not finite at this point",
        }));
    }
    let std = combined_std(&g, &uf, &r);
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = None;
    for (((value, &std_dev), (lo, hi)), name) in x.iter().zip(&uf).zip(limits).zip(names) {
        let xi = value.to_f64();
        if std_dev > 0.0 && (xi - 2.0 * std_dev <= lo || xi + 2.0 * std_dev >= hi) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
            break;
        }
    }
    Ok(Propagated {
        output: Uncertain {
            value: v,
            std_dev: T::from_f64(std),
            warning,
        },
        gradient: g.map(T::from_f64),
    })
}

/// A value with its derivatives for `N` inputs (forward mode, `f64`).
#[derive(Clone, Copy)]
pub(crate) struct D<const N: usize> {
    pub(crate) v: f64,
    pub(crate) g: [f64; N],
}

impl<const N: usize> D<N> {
    /// Input number `i` with value `v`.
    pub(crate) fn var(v: f64, i: usize) -> Self {
        let g = core::array::from_fn(|k| if k == i { 1.0 } else { 0.0 });
        Self { v, g }
    }

    /// A constant.
    pub(crate) fn c(v: f64) -> Self {
        Self { v, g: [0.0; N] }
    }

    fn chain(self, v: f64, dv: f64) -> Self {
        Self {
            v,
            g: self.g.map(|d| d * dv),
        }
    }

    pub(crate) fn sqrt(self) -> Self {
        let s = libm::sqrt(self.v);
        self.chain(s, 0.5 / s)
    }

    pub(crate) fn asin(self) -> Self {
        self.chain(libm::asin(self.v), 1.0 / libm::sqrt(1.0 - self.v * self.v))
    }

    pub(crate) fn atan(self) -> Self {
        self.chain(libm::atan(self.v), 1.0 / (1.0 + self.v * self.v))
    }

    pub(crate) fn ln(self) -> Self {
        self.chain(libm::log(self.v), 1.0 / self.v)
    }

    pub(crate) fn sin(self) -> Self {
        self.chain(libm::sin(self.v), libm::cos(self.v))
    }

    pub(crate) fn cos(self) -> Self {
        self.chain(libm::cos(self.v), -libm::sin(self.v))
    }

    /// `sqrt(self^2 + o^2)`.
    pub(crate) fn hypot(self, o: Self) -> Self {
        (self * self + o * o).sqrt()
    }

    /// `atan2(self, x)`.
    pub(crate) fn atan2(self, x: Self) -> Self {
        let den = self.v * self.v + x.v * x.v;
        let mut g = [0.0; N];
        for ((gk, a), b) in g.iter_mut().zip(self.g).zip(x.g) {
            *gk = (x.v * a - self.v * b) / den;
        }
        Self {
            v: libm::atan2(self.v, x.v),
            g,
        }
    }
}

impl<const N: usize> Add for D<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut g = self.g;
        for (a, b) in g.iter_mut().zip(o.g) {
            *a += b;
        }
        Self { v: self.v + o.v, g }
    }
}

impl<const N: usize> Sub for D<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut g = self.g;
        for (a, b) in g.iter_mut().zip(o.g) {
            *a -= b;
        }
        Self { v: self.v - o.v, g }
    }
}

impl<const N: usize> Mul for D<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for ((gk, a), b) in g.iter_mut().zip(self.g).zip(o.g) {
            *gk = a * o.v + self.v * b;
        }
        Self { v: self.v * o.v, g }
    }
}

impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for ((gk, a), b) in g.iter_mut().zip(self.g).zip(o.g) {
            *gk = (a * o.v - self.v * b) / (o.v * o.v);
        }
        Self { v: self.v / o.v, g }
    }
}

/// Writes the `_u` and the `_propagate` form of one plain function.
///
/// `$grad` gives the gradient from the inputs in `f64`; `$limits` gives the open range of
/// each input from the inputs in `f64`.
macro_rules! uncertain_fn {
    (
        $(#[$m:meta])*
        $u:ident, $p:ident, $n:literal, $plain:path, $grad:expr, $limits:expr, [$($arg:ident),+]
    ) => {
        $(#[$m])*
        #[doc = concat!(
            "\n\n# Errors\n\n[`crate::uncertain::UncertainError`]: a nominal value that the plain call ",
            "refuses, or a bad standard deviation; see [`", stringify!($p), "`]."
        )]
        pub fn $u<T: $crate::float::Float>(
            $($arg: $crate::uncertain::Measured<T>),+
        ) -> Result<$crate::uncertain::Uncertain<T>, $crate::uncertain::UncertainError> {
            let x = [$($arg.value()),+];
            let u = [$($arg.std_dev()),+];
            if u.iter().all(|s| *s == T::ZERO) {
                // All inputs exact: the plain value with std_dev 0, whatever the slope is.
                let [$($arg),+] = x;
                return Ok($crate::uncertain::Uncertain {
                    value: $plain($($arg),+)?,
                    std_dev: T::ZERO,
                    warning: None,
                });
            }
            Ok($p(x, u, None)?.output)
        }

        #[doc = concat!(
            "The lower-level form of [`", stringify!($u), "`]: arrays of values and of ",
            "standard deviations, an optional correlation matrix, and the full gradient ",
            "(also for an exact input).\n\n",
            "# Errors\n\n[`crate::uncertain::UncertainError::Plain`] for a nominal value that the plain call ",
            "refuses; [`crate::uncertain::UncertainError::BadStdDev`]; [`crate::uncertain::UncertainError::BadCorrelation`]."
        )]
        pub fn $p<T: $crate::float::Float>(
            x: [T; $n],
            u: [T; $n],
            corr: Option<&[[T; $n]; $n]>,
        ) -> Result<$crate::uncertain::Propagated<T, $n>, $crate::uncertain::UncertainError> {
            let [$($arg),+] = x;
            let v = $plain($($arg),+)?;
            let xf = x.map(|e| e.to_f64());
            $crate::uncertain::assemble(
                v,
                ($grad)(&xf),
                x,
                u,
                corr,
                [$(stringify!($arg)),+],
                ($limits)(&xf),
            )
        }
    };
}
pub(crate) use uncertain_fn;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_checks_std_dev() {
        assert!(Measured::new(1.0_f64, -1.0).is_err());
        assert!(Measured::new(1.0_f64, f64::NAN).is_err());
        assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
        assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    }

    const OPEN: [(f64, f64); 2] = [(f64::NEG_INFINITY, f64::INFINITY); 2];
    const NAMES: [&str; 2] = ["a", "b"];

    fn std_of(g: [f64; 2], u: [f64; 2], corr: Option<&[[f64; 2]; 2]>) -> f64 {
        assemble(0.0_f64, g, [1.0, 1.0], u, corr, NAMES, OPEN)
            .expect("finite inputs give a result")
            .output
            .std_dev
    }

    #[test]
    fn overflowing_product_with_zero_deviation_gives_true_std() {
        // slopes [1e200, 1], deviations [0, 1], no correlation: the true value is 1.
        assert_eq!(std_of([1e200, 1.0], [0.0, 1.0], None), 1.0);
    }

    #[test]
    fn overflowing_negative_correlation_is_not_zero() {
        // slopes [1e200, 1e200], deviations [1, 1], correlation -0.5: the true value is 1e200.
        let r = [[1.0, -0.5], [-0.5, 1.0]];
        let s = std_of([1e200, 1e200], [1.0, 1.0], Some(&r));
        assert!(s.is_finite());
        assert!(libm::fabs(s - 1e200) <= 1e-12 * 1e200, "got {s}");
    }

    #[test]
    fn ordinary_case_is_unchanged() {
        // slopes [3, 4], deviations [1, 2], no correlation: sqrt(9 + 64).
        let s = std_of([3.0, 4.0], [1.0, 2.0], None);
        assert!(libm::fabs(s - libm::sqrt(73.0)) <= 1e-15, "got {s}");
    }
}
