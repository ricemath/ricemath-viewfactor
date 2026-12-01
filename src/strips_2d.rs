//! Infinitely long strips (2D): Hottel's crossed strings, parallel strips, strips with a common edge.
//!
//! Status: planned. Row `STRIPS-2D` writes this module and its test file `tests/strips_2d.rs`,
//! and sets `status: implemented` in `spec/strips_2d.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn crossed_strings<T: Float>(crossed: T, uncrossed: T, w1: T) -> Result<T, Error>
//! pub fn parallel_strips<T: Float>(w: T, h: T) -> Result<T, Error>
//! pub fn strips_common_edge<T: Float>(w1: T, w2: T, angle: T) -> Result<T, Error>
//! pub fn parallel_strips_offset<T: Float>(w1: T, w2: T, s: T, h: T) -> Result<T, Error>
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
//! - `crossed_strings`: `"crossed"`, `"uncrossed"`, `"w1"` each `check_positive`. Hottel's rule for
//!   two surfaces of a 2D enclosure: `crossed` is the sum of the lengths of the two crossed
//!   strings, `uncrossed` the sum of the two uncrossed strings, `w1` the width of surface 1.
//!   `Error::NoValue` when the result is not in `[0, 1]`.
//! - `parallel_strips`: `"w"`, `"h"` each `check_positive`. Two equal, directly opposed strips of
//!   width `w` at the distance `h`.
//! - `strips_common_edge`: `"w1"`, `"w2"` each `check_positive`; `"angle"` finite and
//!   `0 < angle < PI` (`require`, name `"angle"`). From strip `w1` to strip `w2`; the strips have
//!   a common edge and the angle between them is `angle` (radians).
//! - `parallel_strips_offset`: `"w1"`, `"w2"` `check_positive`; `"s"` `check_finite`; `"h"`
//!   `check_positive`. From the strip `0 <= x <= w1` to the parallel strip
//!   `s <= x <= s + w2` at the distance `h` (`s` may be negative).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! crossed_strings:   f = (crossed - uncrossed) / (2 * w1)
//!                    NoValue when f < 0 or f > 1
//! parallel_strips:   x = h / w
//!                    f = 1 / (hypot(1, x) + x)
//! common_edge:       v = w2 / w1; half = angle * c(0.5)
//!                    cs = cos(half); sn = sin(half); dv = 1 - v
//!                    cc = sqrt(dv * dv + (c(4.0) * v) * (sn * sn))
//!                    f = (2 * v * (cs * cs)) / ((1 + v) + cc)
//! offset:            cross = hypot(s + w2, h) + hypot(s - w1, h)
//!                    uncross = hypot(s, h) + hypot((s + w2) - w1, h)
//!                    f = (cross - uncross) / (2 * w1)
//! ```
//!
//! The catalogue forms: `sqrt(1 + H^2) - H` (`H = h / w`) for parallel strips and
//! `(w1 + w2 - sqrt(w1^2 + w2^2 - 2 w1 w2 cos angle)) / (2 w1)` for the common edge; the forms
//! above are the same values without cancellation. The crossed-strings and offset results
//! are differences: their fixture scale is the sum of the string lengths over `2 w1`.
