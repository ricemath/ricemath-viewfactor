//! Batch functions: slices in, slices out. Each lane has the bits (or the error) of the
//! scalar function for that element. The lanes run in chunks of at most 64; nothing is
//! allocated.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;
use crate::relations::{reciprocity, two_surface_exchange};
use crate::sphere_views::concentric_spheres;

/// A slice length that does not match the others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice and the output slice differ in length. Nothing was written.
    LengthMismatch {
        /// The name of the argument with the wrong length.
        name: &'static str,
        /// The length of the first input slice.
        expected: usize,
        /// The length found.
        found: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch {
                name,
                expected,
                found,
            } => write!(f, "slice {name} has length {found}, expected {expected}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the lane kernel in use: `"scalar"`, or `"avx2"` with the feature `simd` on a
/// processor with AVX2.
///
/// # Usage
/// Call it to learn which code runs the batch functions.
///
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_viewfactor::batch_kernel()));
/// ```
///
/// # How it fits
///
/// Call it to see which code runs [`concentric_spheres_batch`], [`reciprocity_batch`] and
/// [`two_surface_exchange_batch`]. Background:
/// [SIMD](https://en.wikipedia.org/wiki/Single_instruction,_multiple_data).
///
/// # See also
/// [`concentric_spheres_batch`], [`reciprocity_batch`], [`two_surface_exchange_batch`].
///
/// # References
/// - Method: `docs/methods/batch.md#batch_kernel`.
/// - No published source is named: the method is a definition or is derived in the method page.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// Test hook: `true` forces the scalar kernel, `false` allows the SIMD kernel again.
///
/// # Usage
/// Call it in a test to run the batch functions with the scalar kernel.
///
/// # Examples
/// ```
/// ricemath_viewfactor::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_viewfactor::batch_kernel(), "scalar");
/// ricemath_viewfactor::batch::force_scalar_kernel(false);
/// ```
///
/// # See also
/// [`batch_kernel`].
///
/// # References
/// - Method: `docs/methods/batch.md#force_scalar_kernel`.
/// - No published source is named: the method is a definition or is derived in the method page.
#[cfg(feature = "simd")]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::force_scalar(on);
}

/// Checks that each named slice has the length of the first.
fn check<const N: usize>(lens: [(&'static str, usize); N]) -> Result<(), BatchError> {
    let expected = lens.first().map_or(0, |l| l.1);
    for (name, found) in lens {
        if found != expected {
            return Err(BatchError::LengthMismatch {
                name,
                expected,
                found,
            });
        }
    }
    Ok(())
}

/// [`concentric_spheres`] for many pairs of radii.
///
/// # Usage
/// Give one slice for each argument of the scalar function, and an output slice of the same length.
///
/// # Errors
/// [`BatchError::LengthMismatch`] if `r_inner`, `r_outer` and `out` differ in length;
/// `out` is not written then. Each lane holds the result or the [`Error`] of the scalar function.
///
/// # Examples
/// ```
/// use ricemath_viewfactor::{Error, concentric_spheres_batch};
/// let mut out = [Err(Error::NoValue { reason: "" }); 2];
/// concentric_spheres_batch(&[1.0_f64, 1.0], &[2.0, 4.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.25), Ok(0.0625)]);
/// ```
///
/// # How it fits
///
/// It repeats [`concentric_spheres`]. [`reciprocity_batch`] and
/// [`two_surface_exchange_batch`] work in the same way. Background: [view
/// factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
/// [`concentric_spheres`], [`reciprocity_batch`].
///
/// # References
/// - Same method as `concentric_spheres`; see its entry in `docs/bibliography/functions.toml`.
pub fn concentric_spheres_batch<T: Float>(
    r_inner: &[T],
    r_outer: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check([
        ("r_inner", r_inner.len()),
        ("r_outer", r_outer.len()),
        ("out", out.len()),
    ])?;
    kernel::lanes2(r_inner, r_outer, out, concentric_spheres::<T>);
    Ok(())
}

/// [`reciprocity`] for many triples.
///
/// # Usage
/// Give one slice for each argument of the scalar function, and an output slice of the same length.
///
/// # Errors
/// [`BatchError::LengthMismatch`] if `f12`, `a1`, `a2` and `out` differ in length;
/// `out` is not written then. Each lane holds the result or the [`Error`] of the scalar function.
///
/// # Examples
/// ```
/// use ricemath_viewfactor::{Error, reciprocity_batch};
/// let mut out = [Err(Error::NoValue { reason: "" }); 1];
/// reciprocity_batch(&[1.0_f64], &[1.0], &[4.0], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.25)]);
/// ```
///
/// # How it fits
///
/// It repeats [`reciprocity`]. [`concentric_spheres_batch`] works in the
/// same way. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
/// [`reciprocity`], [`concentric_spheres_batch`].
///
/// # References
/// - Same method as `reciprocity`; see its entry in `docs/bibliography/functions.toml`.
pub fn reciprocity_batch<T: Float>(
    f12: &[T],
    a1: &[T],
    a2: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    check([
        ("f12", f12.len()),
        ("a1", a1.len()),
        ("a2", a2.len()),
        ("out", out.len()),
    ])?;
    kernel::lanes3(f12, a1, a2, out, reciprocity::<T>);
    Ok(())
}

/// [`two_surface_exchange`] for many inputs, given as `[e1, e2, a1, a2, f12]`.
///
/// # Usage
/// Give one slice for each argument of the scalar function, and an output slice of the same length.
///
/// # Errors
/// [`BatchError::LengthMismatch`] if an input slice and `out` differ in length;
/// `out` is not written then. Each lane holds the result or the [`Error`] of the scalar function.
///
/// # Examples
/// ```
/// use ricemath_viewfactor::{Error, two_surface_exchange_batch};
/// let mut out = [Err(Error::NoValue { reason: "" }); 1];
/// two_surface_exchange_batch([&[1.0_f64], &[1.0], &[1.0], &[2.0], &[0.5]], &mut out).unwrap();
/// assert_eq!(out, [Ok(0.5)]);
/// ```
///
/// # How it fits
///
/// It repeats [`two_surface_exchange`], which takes its
/// f12 from a function such as [`parallel_rectangles`](crate::parallel_rectangles).
/// [`reciprocity_batch`] works in the same way. Background: [gray
/// body](https://en.wikipedia.org/wiki/Gray_body).
///
/// # See also
/// [`two_surface_exchange`], [`reciprocity_batch`].
///
/// # References
/// - Same method as `two_surface_exchange`; see its entry in `docs/bibliography/functions.toml`.
pub fn two_surface_exchange_batch<T: Float>(
    inputs: [&[T]; 5],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError> {
    let [e1, e2, a1, a2, f12] = inputs;
    check([
        ("e1", e1.len()),
        ("e2", e2.len()),
        ("a1", a1.len()),
        ("a2", a2.len()),
        ("f12", f12.len()),
        ("out", out.len()),
    ])?;
    kernel::lanes5(inputs, out, two_surface_exchange::<T>);
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
