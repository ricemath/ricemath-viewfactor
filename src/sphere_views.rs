//! A sphere to a coaxial disk, to a rectangle, and concentric spheres.
//!
//! Status: planned. Row `SPHERE-VIEWS` writes this module and its test file `tests/sphere_views.rs`,
//! and sets `status: implemented` in `spec/sphere_views.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn sphere_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>
//! pub fn sphere_to_rectangle_corner<T: Float>(a: T, b: T, h: T) -> Result<T, Error>
//! pub fn concentric_spheres<T: Float>(r_inner: T, r_outer: T) -> Result<T, Error>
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
//! - `sphere_to_coaxial_disk`: `"r"`, `"h"` each `check_positive`. From a sphere to a disk of
//!   radius `r`; the axis of the disk goes through the center of the sphere, at the distance
//!   `h` from the disk plane (the sphere radius does not count; the sphere does not cut the
//!   plane of the disk).
//! - `sphere_to_rectangle_corner`: `"a"`, `"b"`, `"h"` each `check_positive`. From a sphere to a
//!   rectangle `a` by `b`; the center of the sphere is on the normal through one corner, at
//!   the distance `h`.
//! - `concentric_spheres`: `"r_inner"`, `"r_outer"` each `check_positive`, then
//!   `require(r_outer > r_inner, "r_outer", ...)`. From the outer sphere to the inner sphere.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! to_coaxial_disk:      x = r / h
//!                       s = sqrt(1 + x * x)
//!                       f = x * x / (s * (1 + s)) * c(0.5)
//! to_rectangle_corner:  x = a / h; y = b / h
//!                       f = atan((x * y) / sqrt((1 + x * x) + y * y)) / (c(4.0) * PI)
//! concentric:           t = r_inner / r_outer
//!                       f = t * t
//! ```
//!
//! A sphere sees a surface with the fraction of the solid angle that the surface subtends
//! at its center, over `4 pi`. The catalogue form `(1 - 1 / sqrt(1 + R^2)) / 2` of the disk
//! cancels for a small disk; the form above does not. The outer-to-self view factor of
//! concentric spheres is `1 - (r_inner / r_outer)^2` by the summation rule (not a function).
