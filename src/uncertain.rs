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
//! A warning `near_limit` says that the nominal value of an input plus or minus two standard
//! deviations leaves the range of that input. The result is complete in that case.

#![expect(
    clippy::indexing_slicing,
    clippy::float_cmp,
    clippy::needless_range_loop,
    reason = "fixed-size derivative arrays and matrices are indexed by loop bounds that equal their length; exact float comparison checks the stated unit diagonal and symmetry"
)]

use core::fmt;
use core::ops::{Add, Div, Mul, Sub};

use crate::error::Error;
use crate::float::Float;

/// A measured number: a value and its standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A value with a standard deviation (in the unit of the value).
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN. The value
    /// is not checked here: the function that receives it checks its range.
    ///
    /// # Usage
    ///
    /// Give the nominal value and its standard deviation in the same unit.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let length = Measured::new(2.0_f64, 0.01).unwrap();
    /// assert_eq!(length.value(), 2.0);
    /// assert_eq!(length.std_dev(), 0.01);
    /// assert!(Measured::new(2.0_f64, -0.01).is_err());
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::exact`] constructs an input with zero standard deviation.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`.
    /// - No published source is named: the method is a definition or is derived in the method page.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if !std_dev.is_finite() || std_dev < T::ZERO {
            return Err(UncertainError::BadStdDev { input: "" });
        }
        Ok(Self { value, std_dev })
    }

    /// An exact value (standard deviation 0).
    ///
    /// # Usage
    ///
    /// Use for an input whose uncertainty does not contribute to the output variance.
    /// The receiving function checks the nominal value's range.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let length = Measured::exact(2.0_f32);
    /// assert_eq!(length.value(), 2.0);
    /// assert_eq!(length.std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::new`] constructs an input with a checked standard deviation.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredexact`.
    /// - No published source is named: the method is a definition or is derived in the method page.
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Read the nominal value supplied to [`Self::new`] or [`Self::exact`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let length = Measured::new(2.0_f64, 0.01).unwrap();
    /// assert_eq!(length.value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::std_dev`] reads the standard deviation.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - No published source is named: the method is a definition or is derived in the method page.
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation in the same unit as [`Self::value`].
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_viewfactor::uncertain::Measured;
    /// let length = Measured::new(2.0_f64, 0.01).unwrap();
    /// assert_eq!(length.std_dev(), 0.01);
    /// ```
    ///
    /// # See also
    ///
    /// [`Self::exact`] constructs an input whose standard deviation is zero.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - No published source is named: the method is a definition or is derived in the method page.
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of the input.
    NearLimit,
}

/// A warning that names an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// What the warning is.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with an uncertainty.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value; the bits are those of the plain result.
    pub value: T,
    /// The standard deviation, in the unit of the value.
    pub std_dev: T,
    /// A warning, when there is one. The result is complete.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation at this point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// Why.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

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
    for i in 0..N {
        for j in 0..N {
            a[i][j] = r[i][j].to_f64();
            if !a[i][j].is_finite() {
                return Err(UncertainError::BadCorrelation {
                    reason: "has an entry that is not finite",
                });
            }
        }
    }
    for i in 0..N {
        if a[i][i] != 1.0 {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if a[i][j] != a[j][i] {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    // Cholesky with a tolerance: a zero pivot needs a zero column.
    let bad = UncertainError::BadCorrelation {
        reason: "is not positive semidefinite",
    };
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = a[j][j];
        for k in 0..j {
            d -= l[j][k] * l[j][k];
        }
        if d < -1e-9 {
            return Err(bad);
        }
        let pivot = if d <= 1e-12 { 0.0 } else { libm::sqrt(d) };
        for i in (j + 1)..N {
            let mut s = a[i][j];
            for k in 0..j {
                s -= l[i][k] * l[j][k];
            }
            if pivot == 0.0 {
                if s.abs() > 1e-9 {
                    return Err(bad);
                }
            } else {
                l[i][j] = s / pivot;
            }
        }
        l[j][j] = pivot;
    }
    Ok(a)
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
    for i in 0..N {
        if !u[i].is_finite() || u[i] < T::ZERO {
            return Err(UncertainError::BadStdDev { input: names[i] });
        }
        uf[i] = u[i].to_f64();
    }
    let r = match corr {
        Some(m) => Some(check_corr(m)?),
        None => None,
    };
    if g.iter().any(|d| !d.is_finite()) {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the slope of the output is not finite at this point",
        }));
    }
    let mut var = 0.0_f64;
    for i in 0..N {
        for j in 0..N {
            let rij = match &r {
                Some(m) => m[i][j],
                None if i == j => 1.0,
                None => 0.0,
            };
            var += g[i] * g[j] * uf[i] * uf[j] * rij;
        }
    }
    let std = libm::sqrt(var.max(0.0));
    if !std.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = None;
    for i in 0..N {
        let xi = x[i].to_f64();
        if uf[i] > 0.0 && (xi - 2.0 * uf[i] <= limits[i].0 || xi + 2.0 * uf[i] >= limits[i].1) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: names[i],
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
        let mut g = [0.0; N];
        g[i] = 1.0;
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
        for (k, gk) in g.iter_mut().enumerate() {
            *gk = (x.v * self.g[k] - self.v * x.g[k]) / den;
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
        for (k, gk) in g.iter_mut().enumerate() {
            *gk = self.g[k] * o.v + self.v * o.g[k];
        }
        Self { v: self.v * o.v, g }
    }
}

impl<const N: usize> Div for D<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let mut g = [0.0; N];
        for (k, gk) in g.iter_mut().enumerate() {
            *gk = (self.g[k] * o.v - self.v * o.g[k]) / (o.v * o.v);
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
        $u:ident, $p:ident, $n:literal, $plain:path, $grad:path, $limits:path, [$($arg:ident),+]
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
                $grad(&xf),
                x,
                u,
                corr,
                [$(stringify!($arg)),+],
                $limits(&xf),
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
}
