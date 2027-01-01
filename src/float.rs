//! The float trait of the crate: the operations that the view factors need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// Units: primitive values have the units assigned by the calling function; constants
/// and predicates are dimensionless. Angles passed to trigonometric operations and
/// returned by inverse trigonometric operations are in radians.
/// Domain: all binary32/binary64 values can be represented, including NaN and infinities.
/// Operations return IEEE floating values rather than [`crate::Error`]. Individual
/// mathematical domains and exceptional results are stated below.
/// API-contract basis: design point C1 in `PLAN.md`; these are arithmetic primitives,
/// not radiation formulas and not citations of a catalogue.
///
/// The trait is sealed: other crates cannot implement it.
/// Its operations use the caller's type: `f32` operations use the single-precision
/// `libm` functions, and `f64` operations use their double-precision counterparts.
/// There is no implicit promotion to `f64`; [`Float::to_f64`] and
/// [`Float::from_f64`] are explicit conversions. Function-specific intermediate
/// rounding is described by the crate's [arithmetic policy](crate#floating-point-arithmetic-policy).
///
/// ```
/// use ricemath_viewfactor::Float;
///
/// // A generic operation uses the selected type and libm in either build mode.
/// fn diagonal<T: Float>(width: T, height: T) -> T {
///     Float::hypot(width, height)
/// }
///
/// assert_eq!(diagonal(3.0_f32, 4.0_f32), 5.0_f32);
/// assert_eq!(diagonal(3.0_f64, 4.0_f64), 5.0_f64);
/// assert_eq!(<f32 as Float>::from_f64(0.5), 0.5_f32);
/// assert_eq!(Float::to_f64(0.5_f32), 0.5_f64);
/// ```
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
    + num_core::measured::MeasuredFloat
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// pi, the nearest value of the type.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`, in the same units; all f64 values are accepted.
    /// Overflow when converting to f32 gives signed infinity; NaN remains NaN.
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact), preserving units, infinities and NaN.
    fn to_f64(self) -> f64;
    /// The absolute value, preserving units; NaN gives NaN and infinities give infinity.
    #[must_use]
    fn abs(self) -> Self;
    /// The square root (libm), with square-root input units.
    /// A negative input gives NaN; zero and positive infinity are accepted.
    #[must_use]
    fn sqrt(self) -> Self;
    /// `sqrt(self^2 + other^2)` without overflow or underflow of the squares (libm).
    /// Both arguments have the same units as the result. All signs are accepted;
    /// an infinite argument gives infinity, otherwise NaN propagates.
    #[must_use]
    fn hypot(self, other: Self) -> Self;
    /// The arc tangent, in radians (libm); any real dimensionless input, including infinity.
    #[must_use]
    fn atan(self) -> Self;
    /// The angle of the point `(other, self)`: the arc tangent of `self / other` in the
    /// quadrant of the point, in radians, in `[-pi, pi]` (libm).
    /// Inputs have matching units; signed zeros and infinities select limiting angles;
    /// NaN gives NaN.
    #[must_use]
    fn atan2(self, other: Self) -> Self;
    /// The arc sine, in radians (libm); dimensionless input in `[-1, 1]`, otherwise NaN.
    #[must_use]
    fn asin(self) -> Self;
    /// The dimensionless sine of a finite angle in radians (libm); nonfinite input gives NaN.
    #[must_use]
    fn sin(self) -> Self;
    /// The dimensionless cosine of a finite angle in radians (libm); nonfinite input gives NaN.
    #[must_use]
    fn cos(self) -> Self;
    /// `exp(self) - 1`, avoiding cancellation for small dimensionless `self` (libm).
    /// All real inputs are accepted; overflow gives infinity, negative infinity gives -1;
    /// NaN propagates. The result is dimensionless.
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The dimensionless natural logarithm of a positive dimensionless input (libm).
    /// Zero gives negative infinity; negative input gives NaN; infinity and NaN propagate.
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, avoiding cancellation for small dimensionless `self` (libm).
    /// Input must exceed -1; -1 gives negative infinity and input below -1 gives NaN.
    /// Infinity and NaN propagate. The result is dimensionless.
    #[must_use]
    fn ln_1p(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

impl Float for f32 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const PI: Self = core::f32::consts::PI;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    #[expect(
        clippy::cast_possible_truncation,
        reason = "rounding f64 to the nearest f32 is the purpose of this function; core has no other f64 to f32 conversion"
    )]
    fn from_f64(v: f64) -> Self {
        v as Self
    }
    #[inline]
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabsf(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrtf(self)
    }
    #[inline]
    fn hypot(self, other: Self) -> Self {
        libm::hypotf(self, other)
    }
    #[inline]
    fn atan(self) -> Self {
        libm::atanf(self)
    }
    #[inline]
    fn atan2(self, other: Self) -> Self {
        libm::atan2f(self, other)
    }
    #[inline]
    fn asin(self) -> Self {
        libm::asinf(self)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sinf(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cosf(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1f(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::logf(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1pf(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

impl Float for f64 {
    const ZERO: Self = 0.0;
    const ONE: Self = 1.0;
    const TWO: Self = 2.0;
    const HALF: Self = 0.5;
    const PI: Self = core::f64::consts::PI;
    const NAN: Self = Self::NAN;
    const EPSILON: Self = Self::EPSILON;
    const MAX: Self = Self::MAX;
    const MIN_POSITIVE: Self = Self::MIN_POSITIVE;
    const MANTISSA_DIGITS: u32 = Self::MANTISSA_DIGITS;

    #[inline]
    fn from_f64(v: f64) -> Self {
        v
    }
    #[inline]
    fn to_f64(self) -> f64 {
        self
    }
    #[inline]
    fn abs(self) -> Self {
        libm::fabs(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        libm::sqrt(self)
    }
    #[inline]
    fn hypot(self, other: Self) -> Self {
        libm::hypot(self, other)
    }
    #[inline]
    fn atan(self) -> Self {
        libm::atan(self)
    }
    #[inline]
    fn atan2(self, other: Self) -> Self {
        libm::atan2(self, other)
    }
    #[inline]
    fn asin(self) -> Self {
        libm::asin(self)
    }
    #[inline]
    fn sin(self) -> Self {
        libm::sin(self)
    }
    #[inline]
    fn cos(self) -> Self {
        libm::cos(self)
    }
    #[inline]
    fn exp_m1(self) -> Self {
        libm::expm1(self)
    }
    #[inline]
    fn ln(self) -> Self {
        libm::log(self)
    }
    #[inline]
    fn ln_1p(self) -> Self {
        libm::log1p(self)
    }
    #[inline]
    fn is_nan(self) -> bool {
        Self::is_nan(self)
    }
    #[inline]
    fn is_finite(self) -> bool {
        Self::is_finite(self)
    }
}

#[cfg(test)]
mod tests {
    use super::Float;

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::hypot(3.0_f64, 4.0), 5.0);
        assert_eq!(Float::hypot(3e30_f32, 4e30), 5e30);
        assert_eq!(Float::atan(0.0_f64), 0.0);
        assert_eq!(Float::atan2(0.0_f32, 1.0), 0.0);
        assert_eq!(Float::atan2(1.0_f64, 0.0), core::f64::consts::FRAC_PI_2);
        assert_eq!(Float::asin(1.0_f32), core::f32::consts::FRAC_PI_2);
        assert_eq!(Float::sin(0.0_f64), 0.0);
        assert_eq!(Float::cos(0.0_f32), 1.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f32), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(<f64 as Float>::from_f64(0.1), 0.1_f64);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(<f64 as Float>::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert!(Float::is_finite(1.0_f64));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            (<f32 as Float>::ONE - <f32 as Float>::ZERO).to_bits(),
            1.0_f32.to_bits()
        );
        assert_eq!(<f32 as Float>::MAX.to_bits(), f32::MAX.to_bits());
        assert_eq!(
            <f64 as Float>::PI.to_bits(),
            core::f64::consts::PI.to_bits()
        );
        assert_eq!(
            <f32 as Float>::PI.to_bits(),
            core::f32::consts::PI.to_bits()
        );
        assert_eq!(<f64 as Float>::EPSILON.to_bits(), f64::EPSILON.to_bits());
        assert_eq!(
            <f64 as Float>::MIN_POSITIVE.to_bits(),
            f64::MIN_POSITIVE.to_bits()
        );
    }
}
