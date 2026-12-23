//! Coaxial parallel disks: a disk to a disk, and a disk to an annulus.
//!
//! Status: implemented (spec `spec/disk_pairs.yaml`). The catalogue form of two coaxial
//! disks cancels when the target is small; both functions use the factored form (design
//! point C6 in `PLAN.md`). The annulus is the difference of two disk values.

use crate::error::{Error, check_non_negative, check_positive, finite_value, require};
use crate::float::Float;

/// `2 R2^2 / (1 + R1^2 + R2^2 + sqrt(1 + (R1 - R2)^2) sqrt(1 + (R1 + R2)^2))`,
/// with `R1 = r1 / h` and `R2 = r2 / h`.
///
/// Operation order (the fixture tolerances were measured for it):
/// `x1 = r1 / h`, `x2 = r2 / h`, `dm = x1 - x2`, `sp = x1 + x2`,
/// `root = sqrt(1 + dm * dm) * sqrt(1 + sp * sp)`,
/// `f = (2 * x2 * x2) / ((1 + x1 * x1 + x2 * x2) + root)`.
fn disk<T: Float>(r1: T, r2: T, h: T) -> T {
    let x1 = r1 / h;
    let x2 = r2 / h;
    let dm = x1 - x2;
    let sp = x1 + x2;
    let root = (T::ONE + dm * dm).sqrt() * (T::ONE + sp * sp).sqrt();
    (T::TWO * x2 * x2) / (((T::ONE + x1 * x1) + x2 * x2) + root)
}

/// The view factor from a disk of radius `r1` to a coaxial parallel disk of radius `r2`.
/// Use it for two round plates in a furnace, or a lamp and a round target.
///
/// The disks are parallel, on one axis, at the distance `h`. With `R1 = r1 / h` and
/// `R2 = r2 / h`, the catalogue form is
///
/// ```text
/// F = (S - sqrt(S^2 - 4 (R2/R1)^2)) / 2,  S = 1 + (1 + R2^2) / R1^2
/// ```
///
/// That form cancels when `F` is small. The function evaluates the same value as
/// `2 R2^2 / (1 + R1^2 + R2^2 + sqrt(1 + (R1 - R2)^2) sqrt(1 + (R1 + R2)^2))`:
/// `S^2 - 4 (R2/R1)^2` factors into `((R1 - R2)^2 + 1) ((R1 + R2)^2 + 1) / R1^4`,
/// so a small target keeps its digits. The three lengths are in one unit; only their
/// ratios count. Reciprocity is `r1^2 F12 = r2^2 F21` (each area is `pi` times the
/// square of the radius).
///
/// `r1`, `r2` and `h` are each finite and greater than 0.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r1`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for two facing parallel disks sharing an axis; use
/// [`disk_to_coaxial_annulus`] when the target has a central hole.
/// Source radius `r1`, target radius `r2`, and plane separation `h` must be finite,
/// positive lengths in one unit. Supply radii, not diameters; touching planes (`h = 0`)
/// are outside the domain.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `r1`, `r2` or `h` is not finite and greater than 0 (checked
/// in this order). [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::coaxial_disks;
/// // Two unit disks at distance 1: F = (3 - sqrt(5)) / 2, within 1e-14.
/// let f = coaxial_disks(1.0_f64, 1.0, 1.0).unwrap();
/// let expect = (3.0 - 5.0_f64.sqrt()) / 2.0;
/// assert!((f - expect).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// Use [`disk_to_coaxial_annulus`] when the target has a hole.
/// [`cylinder_end_to_end`](crate::cylinder_end_to_end) is the case of equal radii. Use
/// [`element_to_coaxial_disk`](crate::element_to_coaxial_disk) when the source is a small
/// patch. Background: [view factor](https://en.wikipedia.org/wiki/View_factor).
///
/// # See also
///
/// [`disk_to_coaxial_annulus`] removes a central disk from the target.
/// [`crate::element_to_coaxial_disk`] uses a differential source instead of a finite disk.
pub fn coaxial_disks<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error> {
    check_positive("r1", r1)?;
    check_positive("r2", r2)?;
    check_positive("h", h)?;
    let f = disk(r1, r2, h);
    finite_value(f)
}

/// The view factor from a disk of radius `r1` to a coaxial parallel annulus.
/// Use it when the target has a hole in the middle.
///
/// The annulus is the ring `r_inner <= rho <= r_outer` in a plane parallel to the source
/// disk, on the same axis, at the distance `h`. It is the difference of two disks,
/// [`coaxial_disks`] from `r1` to `r_outer` minus [`coaxial_disks`] from `r1` to `r_inner`.
/// `r_inner = 0` is the full disk (the inner term is 0). A thin ring is a small difference
/// of two close values; its error is judged on the sum of those two terms.
///
/// The lengths are in one unit; only their ratios count.
///
/// `r1` and `h` are finite and greater than 0, `r_inner` is finite and at least 0, and
/// `r_outer` is finite, greater than 0, and greater than `r_inner`.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: `r1`, `h` finite and > 0, finite `0 <= r_inner < r_outer`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
///
/// Use for a disk facing a coaxial parallel ring; use [`coaxial_disks`] for a full target.
/// All lengths share one unit: source radius `r1` and separation `h` are finite and
/// positive; `r_inner` is finite and nonnegative; `r_outer` is finite and positive
/// with `r_outer > r_inner`. Zero inner radius is allowed, but equal radii are not.
/// Thin rings subtract close disk factors, so prefer `f64` when that difference matters.
///
/// # Errors
///
/// [`Error::InvalidInput`] when an input fails, checked in this order: `r1` finite and
/// greater than 0, `r_inner` finite and at least 0, `r_outer` finite and greater than 0,
/// `r_outer` greater than `r_inner`, `h` finite and greater than 0.
/// [`Error::NoValue`] when input ratios or intermediate arithmetic
/// produce a nonfinite result.
///
/// # Examples
///
/// ```
/// use ricemath_viewfactor::disk_to_coaxial_annulus;
/// // The annulus from 0 to 1 is the disk of radius 1: F = (3 - sqrt(5)) / 2, within 1e-14.
/// let f = disk_to_coaxial_annulus(1.0_f64, 0.0, 1.0, 1.0)
///     .unwrap();
/// let expect = (3.0 - 5.0_f64.sqrt()) / 2.0;
/// assert!((f - expect).abs() < 1e-14);
/// ```
///
/// # How it fits
///
/// It calls the same maths as [`coaxial_disks`]. Use [`coaxial_disks`] directly when the target
/// has no hole. Background: [annulus](https://en.wikipedia.org/wiki/Annulus_%28mathematics%29).
///
/// # See also
///
/// [`coaxial_disks`] gives the full disk factor before subtracting the hole.
/// [`crate::cylinder_end_to_end`] specializes equal disks as cylinder ends.
pub fn disk_to_coaxial_annulus<T: Float>(r1: T, r_inner: T, r_outer: T, h: T) -> Result<T, Error> {
    check_positive("r1", r1)?;
    check_non_negative("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    check_positive("h", h)?;
    let inner = if r_inner > T::ZERO {
        disk(r1, r_inner, h)
    } else {
        T::ZERO
    };
    let f = disk(r1, r_outer, h) - inner;
    finite_value(f)
}

/// View factor from a coaxial parallel annulus to a disk.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `0 <= r_inner < r_outer`, `r2`, `h` finite and > 0; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Finite lengths in one unit: `0 <= r_inner < r_outer`, `r2 > 0`, `h > 0`.
/// With `G(r) = coaxial_disks(r, r2, h)`, evaluate
/// `(r_outer² G(r_outer) - r_inner² G(r_inner)) / ((r_outer-r_inner)(r_outer+r_inner))`,
/// omitting the zero-radius term. Thin rings lose about
/// `log10((r_outer+r_inner)/(r_outer-r_inner))` decimal digits.
/// The error scale is the sum of absolute numerator terms divided by the area difference.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument; [`Error::NoValue`] means
/// arithmetic gave a nonfinite result. Arguments are checked in signature order.
/// # Examples
/// ```
/// use ricemath_viewfactor::disk_pairs::annulus_to_coaxial_disk;
/// let f = annulus_to_coaxial_disk(0.5_f64, 1.0, 2.0, 1.0)?;
/// assert!((0.0..=1.0).contains(&f));
/// # Ok::<(), ricemath_viewfactor::Error>(())
/// ```
/// # See also
/// [`annulus_to_coaxial_annulus`] permits a hole in the target.
pub fn annulus_to_coaxial_disk<T: Float>(r_inner: T, r_outer: T, r2: T, h: T) -> Result<T, Error> {
    check_non_negative("r_inner", r_inner)?;
    check_positive("r_outer", r_outer)?;
    require(r_outer > r_inner, "r_outer", "must be greater than r_inner")?;
    check_positive("r2", r2)?;
    check_positive("h", h)?;
    let inner = if r_inner > T::ZERO {
        r_inner * r_inner * disk(r_inner, r2, h)
    } else {
        T::ZERO
    };
    finite_value(
        (r_outer * r_outer * disk(r_outer, r2, h) - inner)
            / ((r_outer - r_inner) * (r_outer + r_inner)),
    )
}

/// View factor between coaxial parallel annuli, using disk superposition and reciprocity.
///
/// Arithmetic: `f32` inputs use `f32` arithmetic and `f64` inputs use `f64` arithmetic; the result has the input type ([policy](crate#floating-point-arithmetic-policy)).
/// Domain and units: finite `0 <= r1_inner < r1_outer`, `0 <= r2_inner < r2_outer`, `h > 0`; lengths in one unit (only their ratios count). The result is a dimensionless view factor.
///
/// # Usage
/// Finite lengths in one unit: `0 <= r1_inner < r1_outer`,
/// `0 <= r2_inner < r2_outer`, `h > 0`. Uses the source-area formula of
/// [`annulus_to_coaxial_disk`] with `G(r) = disk_to_coaxial_annulus(r, r2_inner, r2_outer, h)`.
/// Keeps target operation order and omits the zero-radius source term. Source loss
/// is described above and target loss is about `log10((D_outer+D_inner)/abs(G))`.
/// The error scale sums all four absolute weighted disk terms over the source area difference.
/// # Errors
/// [`Error::InvalidInput`] names the first invalid argument in signature order.
/// [`Error::NoValue`] means intermediate arithmetic or the result is nonfinite.
/// # Examples
/// ```
/// use ricemath_viewfactor::disk_pairs::annulus_to_coaxial_annulus;
/// let f = annulus_to_coaxial_annulus(0.5_f32, 1.0, 0.2, 2.0, 1.0)?;
/// assert!((0.0..=1.0).contains(&f));
/// # Ok::<(), ricemath_viewfactor::Error>(())
/// ```
/// # See also
/// [`disk_to_coaxial_annulus`] uses a full source disk.
pub fn annulus_to_coaxial_annulus<T: Float>(
    r1_inner: T,
    r1_outer: T,
    r2_inner: T,
    r2_outer: T,
    h: T,
) -> Result<T, Error> {
    check_non_negative("r1_inner", r1_inner)?;
    check_positive("r1_outer", r1_outer)?;
    require(
        r1_outer > r1_inner,
        "r1_outer",
        "must be greater than r1_inner",
    )?;
    check_non_negative("r2_inner", r2_inner)?;
    check_positive("r2_outer", r2_outer)?;
    require(
        r2_outer > r2_inner,
        "r2_outer",
        "must be greater than r2_inner",
    )?;
    check_positive("h", h)?;
    let inner = if r1_inner > T::ZERO {
        r1_inner * r1_inner * disk_to_coaxial_annulus(r1_inner, r2_inner, r2_outer, h)?
    } else {
        T::ZERO
    };
    finite_value(
        (r1_outer * r1_outer * disk_to_coaxial_annulus(r1_outer, r2_inner, r2_outer, h)? - inner)
            / ((r1_outer - r1_inner) * (r1_outer + r1_inner)),
    )
}
