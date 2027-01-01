//! The error type of every function, and the shared input checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// Units: this diagnostic has no physical units; `name` and `reason` are text.
/// Domain: either an invalid argument or a valid set of arguments for which the
/// computation cannot return a value, including arithmetic overflow or a singular solve.
/// API-contract basis: design point C3 in `PLAN.md`; this type describes validation,
/// not a radiation formula. Matching callers must retain a wildcard arm because the
/// enum is non-exhaustive.
///
/// ```
/// use ricemath_viewfactor::{Error, parallel_rectangles};
/// let error = parallel_rectangles(0.0_f64, 1.0, 1.0).unwrap_err();
/// match error {
///     Error::InvalidInput { name, reason } => {
///         assert_eq!(name, "a");
///         assert!(!reason.is_empty());
///     }
///     other => panic!("unexpected error: {other}"),
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite, or outside its domain (for example a length that
    /// is not greater than 0, an inner radius that is not less than the outer radius, or a
    /// view factor that is not in `[0, 1]`).
    InvalidInput {
        /// The name of the argument (for example `"a"`, `"r_outer"`, `"f12"`, `"r1"`).
        name: &'static str,
        /// A nonempty diagnostic of the failed predicate; unitless text.
        reason: &'static str,
    },
    /// The inputs are valid one by one, but together they give no view factor (for example a
    /// reciprocity result greater than 1, or known view factors whose sum is greater than 1).
    NoValue {
        /// A nonempty diagnostic of the relation or arithmetic failure; unitless text.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// Checks a coordinate or an offset that may have any sign: finite.
pub(crate) fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    require(v.is_finite(), name, "must be finite")
}

/// Checks a value that may be 0: finite and at least 0.
pub(crate) fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_finite(name, v)?;
    require(v >= T::ZERO, name, "must be at least 0")
}

/// Checks a length or an area: finite and greater than 0.
pub(crate) fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    require(v > T::ZERO, name, "must be greater than 0")
}

/// Checks a view factor given as an input: finite and in `[0, 1]`.
pub(crate) fn check_fraction<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    check_non_negative(name, v)?;
    require(v <= T::ONE, name, "must be a view factor in [0, 1]")
}

/// Checks a relation between inputs: `ok` must be true, else `InvalidInput` with `name` and
/// `reason`. Example: `require(r_inner < r_outer, "r_outer", "must be greater than r_inner")`.
pub(crate) fn require(ok: bool, name: &'static str, reason: &'static str) -> Result<(), Error> {
    if ok {
        Ok(())
    } else {
        Err(Error::InvalidInput { name, reason })
    }
}

/// The result of a method: `v` when it is finite, else [`Error::NoValue`] (a ratio of the
/// inputs is outside the range of the float type, so a step overflowed).
pub(crate) fn finite_value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "a ratio of the inputs is outside the range of the float type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_finite, check_fraction, check_non_negative, check_positive, finite_value,
        require,
    };

    #[test]
    fn checks() {
        assert_eq!(check_positive("a", 1e-300_f64), Ok(()));
        assert_eq!(check_non_negative("r", 0.0_f32), Ok(()));
        assert_eq!(check_non_negative("r", -0.0_f64), Ok(()));
        assert_eq!(check_fraction("f", 1.0_f64), Ok(()));
        assert_eq!(check_fraction("f", 0.0_f32), Ok(()));
        assert_eq!(check_finite("s", -1e30_f32), Ok(()));
        assert_eq!(require(true, "x", "y"), Ok(()));
        assert_eq!(finite_value(0.5_f32), Ok(0.5));
        assert!(matches!(finite_value(f64::NAN), Err(Error::NoValue { .. })));
        assert!(matches!(
            finite_value(f32::INFINITY),
            Err(Error::NoValue { .. })
        ));
    }

    #[test]
    fn checks_reject() {
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_positive("a", bad),
                Err(Error::InvalidInput { name: "a", .. })
            ));
        }
        for bad in [-1e-30_f32, f32::NAN, f32::NEG_INFINITY] {
            assert!(matches!(
                check_non_negative("r", bad),
                Err(Error::InvalidInput { name: "r", .. })
            ));
        }
        for bad in [-1e-30_f64, 1.000_001, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                check_fraction("f", bad),
                Err(Error::InvalidInput { name: "f", .. })
            ));
        }
    }

    #[test]
    fn checks_reject_more() {
        assert!(matches!(
            check_finite("s", f32::NAN),
            Err(Error::InvalidInput { name: "s", .. })
        ));
        assert_eq!(
            require(false, "r_outer", "must be greater than r_inner"),
            Err(Error::InvalidInput {
                name: "r_outer",
                reason: "must be greater than r_inner"
            })
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "a",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input a: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
