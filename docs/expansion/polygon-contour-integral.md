# Polygon view factor by contour integration (Rust)

Row `VIEWF-POLYGON-CONTOUR-INTEGRAL-RS`. Module `src/polygon.rs`, spec `spec/polygon.yaml`, test `tests/polygon.rs`, fixture `tests/fixtures/polygon.tsv` (made by `tools/oracle/gen_polygon.py`).

## Signatures (for the later language tasks)

```rust
pub struct PolygonOptions<T: Float> { pub flat_tol: T, pub rel_tol: T, pub max_depth: u32, pub max_leaves: u32 }
impl<T: Float> Default for PolygonOptions<T> { /* f64: 1e-8, 1e-10, 40, 2048; f32: 1e-4, 1e-5, 40, 2048 */ }
pub struct PolygonResult<T: Float> { pub f_ab: T, pub f_ba: T, pub area_a: T, pub area_b: T, pub error_estimate: T }
pub const fn polygon_work_len(n_a: usize, n_b: usize) -> usize   // n_a + n_b + 2
pub fn polygon_view_factor<T: Float>(
    a: &[[T; 3]], b: &[[T; 3]], work: &mut [[T; 3]], options: &PolygonOptions<T>,
) -> Result<PolygonResult<T>, Error>
```

`a` and `b` are corner points in order; the front side is the side from which the corners run counterclockwise. The function does not allocate: the caller gives `work` (points). A C or a language port can pass a flat array of `3 n` numbers and a work array of `3 (n_a + n_b + 2)` numbers.

Errors: `InvalidInput` with the name `a`, `b`, `work` or `options`; `NoValue` for a sum that is not finite.

## Method

`F_ab = 1/(2 pi A_a) sum_i sum_j int int ln(r) (e_i . e_j) ds dt` (Stokes' theorem), with the inner integral `(G(L - u) - G(-u))/2`, `G(x) = x ln(x^2 + d^2) - 2x + 2d atan2(x, d)`, `u` and `d` the position along the edge and the distance from its line (from a cross product, stable on the line). The outer integral is an adaptive 8-point Gauss-Legendre rule (4 starting parts, bisection towards a singular point, a rounding floor, caps on depth and on intervals). A polygon that crosses the plane of the other is cut at the plane (Sutherland-Hodgman, convex only). `F_ab` divides by the area of the whole `a`, so a cut part that cannot see the other polygon counts as 0.

## Measured accuracy (f64, default options)

Largest absolute difference to the independent mpmath references of the fixture (22 rows):

| Case | Difference |
|---|---|
| parallel rectangles, also turned and moved (8 rows) | 1.2e-16 |
| perpendicular rectangles with a common edge (3 rows) | 2.3e-16 |
| the same, with one polygon cut at the plane of the other (6 rows) | 2.3e-16 |
| parallel rectangles with an offset (2 rows) | 6e-17 |
| skew triangle against a square (nested integral, 15 digits) | 2e-17 |
| regular 64-gon pair against the disk formula (2 rows) | 2.8e-4 (the polygon is smaller than the disk; the test allows 2e-3) |

The six faces of a box (1 x 2 x 3) seen from one face add up to 1 within 1e-8 (the test bound). The error estimate is below 1e-8 on all rows. `f32` agrees with the closed form of two unit squares within 2e-4.

## Left out, with the reason

- **No `_u`, `_propagate` or `_f32` names.** The inputs are `3 (n_a + n_b)` coordinates and there is no closed-form derivative in them; a first-order rule would need a numerical difference quotient, which the caller can choose. `f32` is the same generic function.
- **No shading.** Nothing between the two polygons is taken into account.
- **Non-convex polygons** that cross the plane of the other are refused: the cut needs a convex polygon.
- **No Monte Carlo and no C or other language binding:** the next tasks do that (`capi/` and the language folders are not changed here).
- **Far-apart polygons** have an absolute error, not a relative one, because the logarithm terms cancel.

## Language bindings (row `VIEWF-POLYGON-CONTOUR-INTEGRAL-C-BINDINGS`)

- **Now available:** the C library (`rm_viewfactor_polygon_view_factor` and `_f32`; `a`, `b` and `work` are flat arrays with counts in points, `out` holds five numbers) and Python (ctypes and pyo3, `polygon_view_factor` and `_f32`, tests in `capi/tests/polygon.rs` and `python/tests/test_polygon.py`).
- **Not yet:** C#, Java, Perl, MATLAB and Octave, R, Fortran, COBOL and the Excel XLL. Their pages do not list the function yet.
- `polygon_work_len` and `PolygonOptions::default` have no export: the caller computes `n_a + n_b + 2` points and the wrappers hold the default numbers (f64: 1e-8, 1e-10, 40, 2048; f32: 1e-4, 1e-5, 40, 2048).
