//! A differential element to a finite surface: a parallel rectangle, a perpendicular rectangle, a coaxial disk, a sphere.
//!
//! Status: planned. Row `ELEMENT-VIEWS` writes this module and its test file `tests/element_views.rs`,
//! and sets `status: implemented` in `spec/element_views.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn element_to_parallel_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error>
//! pub fn element_to_perpendicular_rectangle<T: Float>(a: T, b: T, c: T) -> Result<T, Error>
//! pub fn element_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>
//! pub fn element_to_sphere<T: Float>(r: T, d: T) -> Result<T, Error>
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
//! - `element_to_parallel_rectangle`: `"a"`, `"b"`, `"c"` each `check_positive`. From a plane
//!   element to a parallel rectangle `a` by `b` at the distance `c`; the normal of the element
//!   goes through one corner of the rectangle.
//! - `element_to_perpendicular_rectangle`: `"a"`, `"b"`, `"c"` each `check_positive`. The element is
//!   at the origin with its normal on +z; the rectangle is in the plane `y = c` with
//!   `0 <= x <= a`, `0 <= z <= b` (one edge of length `a` in the plane of the element, its
//!   first corner at the foot of the perpendicular from the element).
//! - `element_to_coaxial_disk`: `"r"`, `"h"` each `check_positive`. From an element to a parallel
//!   disk of radius `r` whose axis goes through the element, at the distance `h`.
//! - `element_to_sphere`: `"r"`, `"d"` each `check_positive`, then `require(d > r, "d", ...)`. From
//!   an element whose normal goes through the center of a sphere of radius `r` at the center
//!   distance `d`.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! parallel:       x = a / c; y = b / c
//!                 sx = hypot(1, x); sy = hypot(1, y)
//!                 f = ((x / sx) * atan(y / sx) + (y / sy) * atan(x / sy)) / (2 * PI)
//! perpendicular:  x = a / c; y = b / c
//!                 s = hypot(1, y)
//!                 u = (y * y) / (1 + s)
//!                 f = (atan((x * u) / (s + x * x)) + atan(x / s) * (u / s)) / (2 * PI)
//! coaxial_disk:   x = r / h; t = x * x
//!                 f = t / (1 + t)
//! sphere:         t = r / d
//!                 f = t * t
//! ```
//!
//! The perpendicular catalogue form is `(atan X - atan(X / s) / s) / (2 pi)` with `X = a / c`,
//! `s = sqrt(1 + (b / c)^2)`; it cancels for a low rectangle (`b` small). The form above is
//! the same value as a sum of two positive terms (`u = s - 1`).
