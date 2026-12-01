//! Two parallel rectangles in any position (edges parallel): the corner-function sum.
//!
//! Status: planned. Row `PARALLEL-RECTANGLES-OFFSET` writes this module and its test file `tests/offset_rectangles.rs`,
//! and sets `status: implemented` in `spec/offset_rectangles.yaml`. Nothing else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub struct Rect<T> { pub x0: T, pub x1: T, pub y0: T, pub y1: T }
//! pub fn parallel_rectangles_offset<T: Float>(r1: Rect<T>, r2: Rect<T>, z: T) -> Result<T, Error>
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
//! - `"r1"`: the four values `check_finite`, then `require(x0 < x1 && y0 < y1, ...)`, all with the
//!   name `"r1"`; `"r2"` the same with the name `"r2"`; `"z"` `check_positive`. `F` from the rectangle
//!   `r1` (in the plane `z = 0`) to the rectangle `r2` (in the plane at the distance `z`); the
//!   edges of both are parallel to the x and y axes. `Rect` derives `Clone`, `Copy`, `Debug`,
//!   `PartialEq` and has a doc comment on each field.
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`; `c(x)` is `T::from_f64(x)`; `sqrt`, `hypot`, `atan`,
//! `atan2`, `asin`, `sin`, `cos`, `ln`, `ln_1p` are the `Float` methods; `PI` is `T::PI`;
//! end each function with `crate::error::finite_value(f)`):
//!
//! ```text
//! g(x, y) = (x * hy * atan(x / hy) + y * hx * atan(y / hx)) - c(0.5) * ln_1p(x * x + y * y)
//!           with hy = hypot(y, 1), hx = hypot(x, 1)
//! total = 0
//! for (i, xi) in [r1.x0, r1.x1], (j, yj) in [r1.y0, r1.y1],
//!     (k, uk) in [r2.x0, r2.x1], (m, vm) in [r2.y0, r2.y1]   (nested in this order)
//!     g = g((uk - xi) / z, (vm - yj) / z)
//!     total = total + g when i + j + k + m is even, else total - g
//! area = ((r1.x1 - r1.x0) / z) * ((r1.y1 - r1.y0) / z)
//! f = total / (2 * PI * area)
//! ```
//!
//! This is the corner-function (contour-integral) sum of the view-factor catalogues,
//! `A1 F12 = 1 / (2 pi) sum (-1)^(i+j+k+m) G(u_k - x_i, v_m - y_j)`, with every length
//! divided by `z`. It cancels when the rectangles are small or far apart: the fixture scale is
//! the sum of the 16 absolute terms over `2 pi A1`. Equal rectangles directly opposed give
//! the value of `crate::rectangle_pairs::parallel_rectangles`.
