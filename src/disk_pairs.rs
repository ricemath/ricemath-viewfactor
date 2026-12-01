//! Coaxial parallel disks: disk to disk and disk to annulus.
//!
//! Status: planned. Row `DISK-PAIRS` writes this module and its test file `tests/disk_pairs.rs`,
//! and sets `status: implemented` in `spec/disk_pairs.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn coaxial_disks<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error>
//! pub fn disk_to_coaxial_annulus<T: Float>(r1: T, r_inner: T, r_outer: T, h: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Each function returns `Result<T, Error>` (`crate::Error`): a view factor.
//!
//! Inputs, checked first, in the order given, with the helpers of `crate::error`
//! (`check_positive(name, v)`: finite and > 0; `check_non_negative`: finite and >= 0;
//! `check_finite`; `require(ok, name, reason)` for a relation); the text in quotes is the
//! name of the error:
//!
//! - `coaxial_disks`: `"r1"`, `"r2"`, `"h"` each `check_positive`. `F` from the disk of radius `r1`
//!   to the disk of radius `r2`; the disks are parallel, on one axis, at the distance `h`.
//! - `disk_to_coaxial_annulus`: `"r1"` `check_positive`; `"r_inner"` `check_non_negative`;
//!   `"r_outer"` `check_positive`, then `require(r_outer > r_inner, "r_outer", ...)`; `"h"`
//!   `check_positive`. `F` from the disk `r1` to the annulus `r_inner <= rho <= r_outer` (a
//!   parallel ring on the same axis at the distance `h`); `r_inner = 0` gives the full disk.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! disk(r1, r2, h):   x1 = r1 / h; x2 = r2 / h
//!                    dm = x1 - x2; sp = x1 + x2
//!                    root = sqrt(1 + dm * dm) * sqrt(1 + sp * sp)
//!                    f = (2 * x2 * x2) / (((1 + x1 * x1) + x2 * x2) + root)
//! coaxial_disks:     f = disk(r1, r2, h)
//! annulus:           inner = if r_inner > 0 { disk(r1, r_inner, h) } else { 0 }
//!                    f = disk(r1, r_outer, h) - inner
//! ```
//!
//! The catalogue form is `F = (S - sqrt(S^2 - 4 (R2/R1)^2)) / 2`, `S = 1 + (1 + R2^2) / R1^2`.
//! It cancels when `F` is small; the form above is the same value without cancellation
//! (`S^2 - 4 (R2/R1)^2` factored as `((R1 - R2)^2 + 1)((R1 + R2)^2 + 1) / R1^4`). The annulus
//! is a difference of two disk values; its fixture scale is the sum of the two (a thin ring
//! loses digits by design). A private helper `fn disk<T: Float>(r1: T, r2: T, h: T) -> T` is
//! allowed in this file.
