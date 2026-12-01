//! The closed right circular cylinder: the view factors between its two ends and its side.
//!
//! Status: planned. Row `CYLINDER-ENCLOSURE` writes this module and its test file `tests/cylinder_enclosure.rs`,
//! and sets `status: implemented` in `spec/cylinder_enclosure.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn cylinder_end_to_end<T: Float>(r: T, h: T) -> Result<T, Error>
//! pub fn cylinder_end_to_side<T: Float>(r: T, h: T) -> Result<T, Error>
//! pub fn cylinder_side_to_end<T: Float>(r: T, h: T) -> Result<T, Error>
//! pub fn cylinder_side_to_self<T: Float>(r: T, h: T) -> Result<T, Error>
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
//! - Every function: `"r"`, `"h"` each `check_positive`. A cylinder of radius `r` and height `h`,
//!   closed by two end disks. End to end: from one end disk to the other. End to side: from
//!   one end disk to the side. Side to end: from the side to one end disk. Side to self: from
//!   the side to itself.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! common:        x = r / h; tr = 2 * x
//!                s = sqrt(1 + tr * tr)
//!                den = (1 + 2 * x * x) + s
//! end_to_end:    f = 2 * x * x / den
//! end_to_side:   f = (1 + s) / den
//! side_to_end:   f = (x * c(0.5)) * ((1 + s) / den)
//! side_to_self:  delta = 1 / (s + 2 * x)
//!                f = ((1 + x) + delta * (1 - x)) / den
//! ```
//!
//! These are the equal coaxial disks (`R = r / h`), the summation rule
//! (`end_to_side = 1 - end_to_end`), reciprocity (`side_to_end = (R / 2) end_to_side`) and the
//! summation rule again (`side_to_self = 1 - 2 side_to_end`), each written without
//! cancellation: `1 - 2 side_to_end` cancels for a flat cylinder; the form with
//! `delta = s - 2x = 1 / (s + 2x)` does not. A private helper for the common part is allowed.
