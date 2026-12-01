//! Infinitely long cylinders (2D): two parallel tubes, concentric tubes, a plane and a tube row, a strip and a tube.
//!
//! Status: planned. Row `TUBES-2D` writes this module and its test file `tests/tubes_2d.rs`,
//! and sets `status: implemented` in `spec/tubes_2d.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn parallel_cylinders<T: Float>(r: T, d: T) -> Result<T, Error>
//! pub fn concentric_cylinders<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error>
//! pub fn plane_to_tube_row<T: Float>(d: T, s: T) -> Result<T, Error>
//! pub fn strip_to_cylinder<T: Float>(r: T, b1: T, b2: T, c: T) -> Result<T, Error>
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
//! - `parallel_cylinders`: `"r"`, `"d"` each `check_positive`, then
//!   `require(d >= 2 * r, "d", ...)`. Two equal parallel cylinders of radius `r` with the
//!   center distance `d` (touching at `d = 2 r`).
//! - `concentric_cylinders`: `"r_inner"`, `"r_outer"` each `check_positive`, then
//!   `require(r_outer > r_inner, "r_outer", ...)`. From the outer cylinder to the inner one.
//! - `plane_to_tube_row`: `"d"`, `"s"` each `check_positive`, then `require(s >= d, "s", ...)`. From
//!   an infinite plane to a parallel row of tubes of diameter `d` at the pitch `s` (center to
//!   center).
//! - `strip_to_cylinder`: `"r"` `check_positive`; `"b1"`, `"b2"` `check_finite`, then
//!   `require(b2 > b1, "b2", ...)`; `"c"` `check_positive`, then `require(c > r, "c", ...)`.
//!   From the strip `b1 <= x <= b2` of a plane to a parallel cylinder of radius `r` whose axis
//!   is at the distance `c` from the plane, above `x = 0`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! parallel_cylinders:  x = d / (2 * r)
//!                      q = sqrt((x - 1) * (x + 1))
//!                      f = (atan2(1, q) - 1 / (x + q)) / PI
//! concentric:          f = r_inner / r_outer
//! tube_row:            x = d / s
//!                      q = sqrt((1 - x) * (1 + x))
//!                      f = x * x / (1 + q) + x * atan2(q, x)
//! strip_to_cylinder:   rho = r / c; p1 = b1 / c; p2 = b2 / c
//!                      dp = p2 - p1
//!                      f = rho * atan2(dp, 1 + p1 * p2) / dp
//! ```
//!
//! The catalogue forms: `(sqrt(X^2 - 1) + asin(1/X) - X) / pi` with `X = d / (2 r)`;
//! `1 - sqrt(1 - x^2) + x atan(sqrt(1/x^2 - 1))` with `x = d / s`;
//! `r / (b2 - b1) (atan(b2 / c) - atan(b1 / c))`. The forms above are the same values without
//! cancellation: `asin(1/X) = atan2(1, q)` keeps its accuracy at `X` near 1, where `asin`
//! loses half of the digits.
