# PLAN: ricemath-viewfactor

Status 2026-12-01: release 0.1 prepared; all rows are done, nothing published. The rows below
record the SkyBuild project work; a row key is written here by its tail (the service adds the
project prefix `VIEWF-`). Plan source: the owner's
`ricemathplan` directory (domains/build-heat-building-physics.md row BUILD-3; 08-owner-decisions.md;
14-citations-and-validation.md; 29-lint-standard-and-refactory.md).

## Scope of release 0.1

Closed-form radiation view factors (configuration factors) for `f32` and `f64`. Each function takes
the lengths of one configuration (and an angle where it has one) and gives one view factor `F12`:

- Relations: reciprocity (`F21 = F12 A1 / A2`) and the summation rule of an enclosure (the last view
  factor of a surface).
- Rectangles: two equal directly opposed parallel rectangles; two rectangles with a common edge in
  perpendicular planes; two parallel rectangles in any position with parallel edges (the
  corner-function sum).
- Disks and cylinders: coaxial parallel disks; a disk to a coaxial annulus; the closed right circular
  cylinder (end to end, end to side, side to end, side to itself).
- Spheres: a sphere to a coaxial disk; a sphere to a rectangle (center over a corner); concentric
  spheres.
- 2D (infinitely long): Hottel's crossed strings; equal opposed strips; strips with a common edge at
  an angle; parallel strips with an offset; two equal parallel cylinders; concentric cylinders; a
  plane to a row of tubes; a strip to a parallel cylinder.
- Differential element: to a parallel rectangle (normal through a corner); to a perpendicular
  rectangle; to a coaxial disk; to a sphere.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math
through `libm`; `no_std` with the default feature `std`; no allocation; no unsafe code;
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no other
ricemath crate; lint standard v1 from the first commit.

Adjustments to the plan row BUILD-3 (2026-12-01; the owner can change each):

1. The plan row names a Monte Carlo ray-tracing fallback and a radiation network solver. They are not
   in 0.1: the Monte Carlo method needs a random number generator and statistical tolerances, and
   the network solver needs a matrix interface (caller workspace, a linear solve) and its own
   validation. Each is a later row or release. The 0.1 crate is the closed forms and the two
   relations.
2. The "one numerical method" of the seed brief is route S of the generator (an independent
   numerical integral of the defining integral of each view factor, `mpmath.quad`), not a crate
   function. A general numerical method in the crate (contour integration of two planar polygons)
   is later: its fixtures need polygon inputs, which the fixture columns do not hold.
3. The configurations are the standard ones that every catalogue and radiation textbook has. No
   catalogue, book or paper was read in the seed session (`read: none` in each spec). Each closed
   form was written from memory of the textbook forms and then checked against route S, a
   numerical integral of the definition `F12 = 1/A1 int int cos t1 cos t2 / (pi S^2) dA2 dA1` (or
   its 2D form), at 30 digits: they agree to 1e-20 or better (1e-9 for the two 2D configurations
   whose element view factor has kinks). The online catalogue of Howell is named but was not
   opened: its terms of use are not checked (plan file 14).
4. Every function is exact (a closed form of the geometry), so there is no validity range and no
   `Estimate` type: a function gives `Result<T, Error>`.
5. Perpendicular rectangles in any position (not only with a common edge) and coaxial cylinders
   (inner to outer of finite length) are later: their closed forms are long and were not checked in
   the seed session.

Later, not in 0.1: the Monte Carlo fallback, the radiation network (gray diffuse enclosure) solver,
a numerical method for general polygons, perpendicular rectangles in any position, finite coaxial
cylinders, cones and other bodies of revolution, spectral and directional properties, units, the
Python package (its own repository), calculator pages, other languages, a comparison
with printed catalogue tables, the platform matrix of the owner decision of 2026-11-28 (a row of its
own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and the operations the functions need (`abs`, `sqrt`, `hypot`, `atan`, `atan2`, `asin`, `sin`, `cos`, `exp_m1`, `ln`, `ln_1p`, `is_nan`, `is_finite`, conversions `from_f64`, `to_f64`). All math operations go through `libm`. |
| C2 | Units: the crate is unit-neutral. Give all lengths of one call in one unit: a view factor depends only on their ratios. Areas (of `reciprocity`) are in the square of that unit; for a 2D configuration, the "areas" are the lengths of the cross sections. Angles are in radians. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`. Inputs are checked first, in the order of the arguments, by the crate-internal helpers of `src/error.rs`: `check_positive` (finite and > 0: every length), `check_non_negative` (an inner radius that may be 0), `check_fraction` (a view factor in `[0, 1]`), `check_finite` (an offset or a coordinate) and `require(ok, name, reason)` (a relation: an inner radius less than the outer, a center distance at least the sum of the radii, `0 < angle < pi`). The name of the error is the argument that fails (for a relation: the second argument of the relation). `NoValue`: the inputs are valid one by one but give no view factor (a reciprocity result above 1, known view factors that sum to more than 1, a crossed-strings result outside `[0, 1]`), or a ratio of the inputs overflows the type (`finite_value`). |
| C4 | Results: a function gives the view factor as `T`. A result above 1 (or below 0) by rounding only is possible in the relations (they return exactly 1 or 0, see their docs); the closed forms are not clamped (the fixture bound covers their rounding). |
| C5 | Free functions, one public module per row, declared in the seed. Every function name is unique in the crate, so the crate root can re-export all of them. Only the seed functions are re-exported at the root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. The one input struct, `Rect<T>` (two corners of an axis-parallel rectangle), is written by its row in `src/offset_rectangles.rs`. |
| C6 | Method. Each stub doc states the method in its operation order; the tolerance factors of the fixture rows were measured for that order. The catalogue forms cancel in common cases (a small or far target: the result is a small difference of large terms; two cylinders nearly touching: `asin` near 1). Each stated method is a form without that cancellation: `ln_1p` of the exact ratio in place of a logarithm of a quotient near 1, `(R - M) = m^2 / (M + R)` in place of a difference of square roots, a series for a small ratio (`parallel_rectangles`, `x < 1/4`, 24 terms), `atan2(1, q)` in place of `asin(1/X)`, `hypot` in place of `sqrt(x^2 + y^2)`. Where the result is a difference by its nature (the annulus, crossed strings, offset strips, the corner sum), the fixture scale is the size of the terms (C7). |
| C7 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o|`, or the size of the terms of a difference: `summation_remainder` `1 + sum |known|`; `disk_to_coaxial_annulus` `F(outer) + F(inner)`; `crossed_strings` `(crossed + uncrossed) / (2 w1)`; `parallel_strips_offset` the four string lengths over `2 w1`; `parallel_rectangles_offset` the 16 absolute corner terms over `2 pi A1`. `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function. In the seed `k = 16` in every value row of both files (largest mirror error 1.8 units, `element_to_perpendicular_rectangle` and `parallel_rectangles` in f64). |
| C8 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 26 functions, 1063 rows each (765 value rows, 22 `NoValue` rows, 276 `InvalidInput` rows), columns `function a1 .. a9 error o o_dec scale k x`. Grids: ratios from 1e-8 to 1e8, lengths of one scale from 1e-30 to 1e30, the switch points of the stated methods (the series limit 1/4, `min(W, H) = 1`), the limits of each relation (touching cylinders and tubes, an inner radius near the outer), and input error rows for every argument. |
| C9 | Tests: `tests/common/` reads a fixture file and replays the rows of one function through a closure (routes O and X and the error rows). Every item of `tests/common/` is used by `replay`, so it needs no lint exception; a test file that includes it calls `replay`. `tests/replay_guard.rs` proves that the helper accepts the oracle and rejects broken values (also the textbook form of `parallel_rectangles`, which fails the rows far apart). |
| C10 | Lint standard v1 (`tools/lint/`, the lint tables of `Cargo.toml`, `tools/lint/check_lints.py` in the gate). Baseline: one `expect` in `src/float.rs` (the `f64` to `f32` conversion). |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The closed forms are written
as the radiation textbooks and catalogues give them. Each spec cites the catalogue of Howell and the
book of Siegel and Howell (and Hottel and Sarofim for the crossed strings), each with `read: none`
and no locator. The plan row says "use the papers"; no paper was read. A row that reads a source
adds it to `PROVENANCE.md` first.

| Route | What | Where |
|---|---|---|
| O | The catalogue closed form in mpmath at 70 digits | `tools/oracle/formulas.py`, the `o` column |
| S | An independent calculation in mpmath at 30 digits: the defining integral by `mpmath.quad` (an element view factor integrated over the source, or the solid angle; an inner integral by hand where it is short), the corner-function sum for the parallel rectangles, exact rational arithmetic for the relations and the concentric bodies. The generator stops when O and S differ by more than 1e-20 of the scale (1e-9 for `parallel_cylinders` and `plane_to_tube_row`, whose integrands have kinks). Checked on 190 rows of the f64 file and 185 of the f32 file; largest difference 9.5e-24 of the scale for the smooth integrals, 8.6e-13 for the two kinked ones. The generator runs in about 3 minutes on a loaded machine (3 min 11 s at nice 10) (route S of the tube row and of the offset rectangles: f64 file only). | the generator only |
| X | scipy (float64) quadrature of the same integral, a coarse independent check, on the route S rows of the f64 file; dropped when farther than 1e-6 scale from `o`. 56 values kept of 56 computed: 8 rows each of `parallel_rectangles`, `coaxial_disks`, `sphere_to_coaxial_disk`, `parallel_strips`, `strip_to_cylinder`, `element_to_perpendicular_rectangle`, `element_to_coaxial_disk`. | the `x` column |
| P | Properties: the summation rule over the faces of a cube and a box, the summation rules of the cylinder and the enclosures, reciprocity, symmetry, limits (far apart, a long common edge, touching bodies, a large disk), tilings, f32 against f64 | the test files |

Hard cases in the fixtures: rectangles far apart (`a / c = 1e-6` and `1e-8`) and very large ones
(`1e6`, `1e8`), where the catalogue forms lose all digits; the series switch of `parallel_rectangles`
at `x = 1/4` (the values next to it in both types); the long and the short common edge of the
perpendicular rectangles and the switch at `min(W, H) = 1`; lengths of one scale from 1e-30 to 1e30
(in f32 a square of 1e30 overflows: every method divides lengths first, so only ratios are squared;
a ratio above about 1e19 in f32 overflows and gives `NoValue`); a thin annulus; two cylinders
nearly touching; tubes nearly touching; a strip just wider than nothing (`b2 - b1 = 1e-6`); a
reciprocity result of exactly 1 and above 1; sums of view factors of exactly 1 and above 1; the
f32 file with its own rounded inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the
stub functions are set from a float mirror of the stated method, not from the code of the row. If a
row cannot meet a tolerance with the stated method, the author does not change the fixture and
writes in the commit message: the function, the fixture rows (arguments), the largest measured
error in units of the fixture bound, and the method used. The owner then decides on a new generator
run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `relations`, `rectangle_pairs`, oracle, fixtures, stubs, specs, gate | - |
| DISK-PAIRS | `disk_pairs`: 2 functions | - |
| CYLINDER-ENCLOSURE | `cylinder_enclosure`: 4 functions | - |
| SPHERE-VIEWS | `sphere_views`: 3 functions | - |
| STRIPS-2D | `strips_2d`: 4 functions | - |
| TUBES-2D | `tubes_2d`: 4 functions | - |
| ELEMENT-VIEWS | `element_views`: 4 functions | - |
| PARALLEL-RECTANGLES-OFFSET | `offset_rectangles`: `Rect` and 1 function | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 26 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| VIEWF-WASM-1 to -5 | WebAssembly module `wasm/`, JavaScript wrapper `wasm/js/`, gate step with types check and fixture replay, docs/wasm.md and example | C-LIBRARY-1 to -7 |
| VIEWF-PYTHON-1 to -4 | Python package `python/` (ctypes over the C library), fixture replay with equal bits, thread test, docs/python.md and example | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so
the seven function rows run in parallel without conflicts.

## Not measured or not done in the seed

- The closed forms were written from memory of the textbook forms and checked against route S; they
  are not checked against a printed catalogue table.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests
  prove that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The
  float mirror uses numpy (the C library of the host) for `atan`, `log1p`, `hypot` and the others,
  the crate uses `libm`; the factor 4 covers the difference.
- Route X covers 7 of 26 functions (scipy quadrature on 8 rows each); the other functions have route
  S (mpmath) and route P only.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
