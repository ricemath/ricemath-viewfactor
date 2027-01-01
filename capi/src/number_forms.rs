//! Exact scalar C inputs without silent integer rounding.
use ricemath_viewfactor::{Error, ExactNumber};

/// A signed exact ratio; a zero denominator is invalid.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RmRatio {
    /// Numerator.
    pub num: i64,
    /// Denominator.
    pub den: i64,
}

fn invalid(name: &'static str) -> Error {
    Error::InvalidInput {
        name,
        reason: "must have a nonzero denominator and an exactly representable integer",
    }
}

fn real_integer(value: i64, name: &'static str) -> Result<f64, Error> {
    value.to_f64().ok_or_else(|| invalid(name))
}

fn real_ratio(value: RmRatio, name: &'static str) -> Result<f64, Error> {
    if value.den == 0 {
        return Err(invalid(name));
    }
    if let Some(integer) = value.num.checked_div(value.den) {
        if value.num.checked_rem(value.den) == Some(0) {
            return real_integer(integer, name);
        }
    } else {
        return Err(invalid(name));
    }
    (value.num, value.den).to_f64().ok_or_else(|| invalid(name))
}

#[path = "number_forms_generated.rs"]
mod generated;
pub use generated::*;
