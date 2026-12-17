# X22: cones and bodies of revolution; spectral and directional properties

Search of `src/` on 2026-12-16: no cone, frustum or other body-of-revolution function existed.
Module `src/cones.rs` (Rust only) is new. All views are from the inside of a closed body; the
lengths are in one unit, angles are in radians, results are dimensionless. Citation: textbook
reciprocity and summation algebra, locator `missing`, read `none`. Reference values: mpmath,
`tools/oracle/gen_cones.py`, `tests/fixtures/cones.tsv`; tests in `tests/cones.rs`.

## Built

- `cone_lateral_to_base<T: Float>(half_angle: T) -> Result<T, Error>`: `sin(alpha)`; `0 < alpha < pi/2`.
- `cone_lateral_to_lateral<T: Float>(half_angle: T) -> Result<T, Error>`: `1 - sin(alpha)`.
- `frustum_end_to_lateral<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error>`: `1 - F(disk to disk)`.
- `frustum_lateral_to_end<T: Float>(r_end: T, r_other: T, h: T) -> Result<T, Error>`: by reciprocity.
- `frustum_lateral_to_lateral<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error>`: by summation.

## Already present

- Cylinder enclosure and coaxial disks: `cylinder_enclosure`, `disk_pairs` (used by the frustum).

## Left out

- Cone base to lateral surface: it is 1 (no function needed).
- Other bodies of revolution (spheroids, tori, paraboloids): no closed form was read from a source.
- Spectral and directional properties: no published source was read, no clear-licence data table
  exists in the repository, and a model of these properties is not a view factor. Not built.
- Spec file `spec/cones.yaml`: `tools/check_specs.py` lists its modules and is outside this row waiver; a later row adds the spec and the README entry.

## Ada port and Perl binding
`Ricemath_Viewfactor.Generic_Real.Cones` (instances `Double_Cones`, `Single_Cones`) ports the five built functions; `ada/tests/cone_tests.adb` checks them against `tests/fixtures/cones.tsv` within 1e-12 (`Float`: 1e-5). `Math::RiceMath::Viewfactor` exports the five functions and their `_f32` forms; `perl/t/10-replay.t` compares the double forms bit for bit with the native results and `perl/t/23-cones.t` checks the `_f32` forms.

## Go port

`go/cones.go` ports the five built functions (`ConeLateralToBase`, `ConeLateralToLateral`, `FrustumEndToLateral`, `FrustumLateralToEnd`, `FrustumLateralToLateral`). `go/cones_test.go` checks them against `tests/fixtures/cones.tsv` within 1e-12, the Rust rule.

## MATLAB/Octave and Excel

The five built functions are bound in MATLAB/Octave (`matlab/generated/+ricemath/+viewfactor/`, the MEX table), in Excel Office.js (`excel/src/functions.ts`, `excel/src/register.ts`, `excel/generated/functions.json`) and in the Excel XLL (`excel-xll/src/udf_list.h`). They call the C API and are replayed against the Rust results by `matlab/tests/test_replay.m` and the Excel and XLL replay tests, under the existing rule. Spectral and directional properties are not built, so they have no binding.
