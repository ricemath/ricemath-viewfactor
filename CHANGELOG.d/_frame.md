# Release notes

This file lists what is new for a user of `ricemath-viewfactor`, release by release. The newest release is first. For the full list of functions, see [docs/pages/functions.md](docs/pages/functions.md).

## Review runs only the gate steps of the changed languages (unreleased)

<!-- parts -->

With `SKYBUILD_REVIEW_BASE` set to the base commit, `tools/gate.sh` leaves out the steps of the languages that the change does not touch. The merge gate does not set the variable and runs every step. If a step of the shorter gate fails, the whole gate runs.

## NuGet package build and test (unreleased)

The script `csharp/pack.sh` builds the package RiceMath.Viewfactor and replays the C# fixtures against it. The workflow `.github/workflows/nuget.yml` does this on five platforms and keeps the package as an artifact. The package is not on nuget.org yet.

## SIMD batch is no longer slower (unreleased)

The AVX2 kernel of `two_surface_exchange_batch` is faster than the loop. `concentric_spheres_batch` and `reciprocity_batch` use the scalar kernel on x86-64, because AVX2 was slower. Results are unchanged. See docs/benchmarks.md.

## Pages for Kotlin, PHP, Swift and Visual Basic (unreleased)

The Languages line now links to a page for Kotlin, PHP, Swift and Visual Basic. Each page says that its package is in preparation and names the page to use now.

## Shared C library finds its own name (unreleased)

The shared C library no longer names a folder of the build machine: a program that links with it finds it through its file name, not through the folder where it was built.

## Package is tested as the user gets it (unreleased)

- Perl: the distribution's `LICENSE` now has the full Apache-2.0 text as well as the MIT text, so a copy of the Perl distribution carries both licences; the test `perl/t/26-licence.t` checks it.

The release workflow `release-ci.yml` and the gate now test the crate package as a user gets it: `cargo package` makes the `.crate` file, it is unpacked in an empty folder and `cargo test` runs there. The core crate is patched in by `--config` and copied in only for this test. Tests of the repository itself (documents, generators, lint) stay out of the package and run in the gate.

## Python source package holds the shared number crate (unreleased)

- The Python source package (`maturin sdist` in `python/`) now holds the shared number crate `ricemath-core` (folder `vendor/generated/num-core`), because `python/pyo3/Cargo.toml` names it as a path dependency. A user can build the package from the archive alone. The gate no longer adds the folder to the archive after it is made, and no longer calls `tools/python/sdist_add_vendor.py`; the gate checks that the archive holds `vendor/generated/num-core/Cargo.toml` and builds the unpacked archive with no file copied into it.

## Ada coding rules check in the gate (unreleased)

The gate now puts `$HOME/.local/opt/gnatcheck/gate-bin` on the PATH when it exists, so the Ada gnatcheck step runs there. The rule `Metrics_Cyclomatic_Complexity:20` had the wrong name and is fixed. A non-zero exit code of gnatcheck makes the gate red and prints the findings. `Gray_Enclosure_Heat_Flows` (Ada) is split into private helpers; its results are unchanged.

## Shared measured-value types (unreleased, for release 0.2.0)

- Rust API: `Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable` and `Field` of `ricemath_viewfactor::uncertain` are now the types of `ricemath_core::measured`, shared by the ricemath libraries. A measured value of another ricemath library goes into a `_u` function with no conversion. `Fraction` is exported too, so `Measured::from_fraction` is usable.
- Rust API: `Measured::new` gives `ricemath_core::measured::UncertainError`; `UncertainError` of this library has `From` for it, with the same texts. `WarningKind` has one more variant, `OutsideCalibration` (the enum is `non_exhaustive`).
- No value, warning or error text changes. The C structs and headers and the packages of the other languages do not change.

## GitHub gate runs only for shared branches (unreleased)

- CI: the `gate` workflow runs on push only for `main`, `dev-*`, `release/**` and tags, and on pull requests; task branches are gated on the local machine before merge.

## Ada gray enclosure (unreleased)

- Ada: `Gray_Enclosure_Heat_Flows` gives the net heat flow of each surface in a closed gray enclosure, the same as the Rust function `gray_enclosure_heat_flows`.

## MATLAB polygon view factor (unreleased)

- MATLAB: `ricemath.viewfactor.polygon_view_factor(a, b, flat_tol, rel_tol, max_depth, max_leaves)` takes two 3-by-N point lists and gives `[f_ab; f_ba; area_a; area_b; error_estimate]`. Only double input is offered; the MATLAB coverage test (`matlab/tests/test_coverage.m`) fails when a C function has no MATLAB wrapper.

## Ada tests use AUnit 26 (unreleased)

- Ada tests: `ada/tests/alire.toml` asks for AUnit `^26.0.0`, because AUnit 27.0.0 crashes in its text reporter after the tests pass. The library's own manifest does not need AUnit.

## Ada uncertain forms (unreleased)

- Ada: `Perpendicular_Rectangles_Offset` takes two `Measured_Rect` records and gives an `Uncertain_Result`; it was the last C function without an Ada form. The gate now runs a coverage test (`tests/ada_uncertainty_coverage.rs`) that fails when a function with an uncertainty form has none in `ada/`. The user page `docs/ada.md` names each function.
- Ada: the remaining functions take a `Measured` for each input (strips, rectangle pairs, offset rectangles, sphere views, element views and the four coaxial cylinder functions, which also get a plain Ada call). `tools/ada/check_uncertain_forms.py` now prints nothing.
- Ada: 17 more functions take a `Measured` for each input (cones, cylinder enclosure, disk pairs, concentric spheres, crossed strings, element views). `tools/ada/check_uncertain_forms.py` lists the C functions that still lack an Ada form. Plain calls do not change.

## Python source package (unreleased)

- The `wheels.yml` workflow builds a Python source package and wheels for free-threaded Python 3.14t; neither goes to PyPI yet. See [python/README.md](python/README.md).

## Polygons (unreleased)

- New `polygon::polygon_view_factor`: the view factor between two flat polygons in any position, by contour integration, with `PolygonOptions` and `PolygonResult`. Present functions do not change. See [docs/expansion/polygon-contour-integral.md](docs/expansion/polygon-contour-integral.md).
- `polygon_view_factor` and `polygon_view_factor_f32` are now in the C library and in Python (ctypes and pyo3). See [python/README.md](python/README.md).

## COBOL (unreleased)

- The COBOL page shows how to call `perpendicular_rectangles_offset`, `sphere_to_triangle` and `gray_enclosure_heat_flows`, with an example and its output. The test program replays the rows of `tests/data` for them. See [cobol/README.md](cobol/README.md).

## C archives (unreleased)

- The C release has an archive for Windows on ARM64 and archives for the processor levels x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives do not change. See [docs/c-api.md](docs/c-api.md).

## Excel (unreleased)

- The Excel add-in and the XLL have a function with `_U` at the end beside each function that has an uncertain form. The arguments are the inputs in the same order, then one standard deviation for each input. The result is a row: value, std_dev, note. Existing formulas do not change. See [docs/excel.md](docs/excel.md) and [docs/excel-xll.md](docs/excel-xll.md).

## Perl (unreleased)

- The Perl module loads with a C library that lacks the cone and frustum functions; calling one of them then throws a missing-library error that says a newer library is needed. See [docs/perl.md](docs/perl.md).
- The Perl functions accept a record `{ value => ..., std_dev => ... }` in place of a number and then return a hash reference with `value`, `std_dev`, `gradient` and `unavailable`. Plain calls do not change. See [docs/perl.md](docs/perl.md).

## MATLAB (unreleased)

- The MATLAB and Octave functions accept a scalar struct with the fields `value` and `std_dev` in place of a number and then return a struct with `value`, `std_dev`, `gradient` and `unavailable`. A near-limit input gives a warning with the identifier `ricemath:viewfactor:near_limit`. Plain calls do not change. See [docs/matlab.md](docs/matlab.md).

## Python (unreleased)

- The Python functions accept objects with the attributes `nominal` and `std_dev`, mixed with plain numbers, and give a result with the value, `std_dev` and the gradient of the C `_propagate` function. A near-limit input gives `NearLimitWarning`. The pages [python/README.md](python/README.md) and [docs/python.md](docs/python.md) show the plain call first, and a later section compares it with the uncertain call. Plain Python calls do not change.

## R (unreleased)

- The gate builds the R package into a temporary library and runs its `testthat` tests (replay of the stored reference values and an error case). The package has a `DESCRIPTION` file and a `Makevars` file. No R function changes.
- The R functions accept objects of the S3 class `uncertain`, mixed with plain numbers, and give an `uncertain` result with the gradient of the C `_propagate` function. A near-limit input gives a warning of class `viewfactor_near_limit`. Plain R calls do not change.

## JavaScript (unreleased)

- The JavaScript functions of `wasm/js` accept a record `{ value, stdDev }` in place of a number and then return `value`, `stdDev`, `gradient`, `warnings` and `unavailable`. The page [docs/wasm.md](docs/wasm.md) shows the plain call first, and a later section compares it with the uncertain call. Plain JavaScript calls do not change.

## Java (unreleased)

- The Java binding has `Measured`, `MeasuredResult` and overloads that take `Measured` arguments, with `Propagate` methods that take arrays and a correlation matrix, for every in-scope function that has a C `_propagate` export (all but `perpendicularRectanglesOffset`). Plain calls keep their signatures and result bits.

## COBOL (unreleased)

- The copybook `RMVFUP` has an entry with the ending `-U` for each function that has a C `_propagate` form. It gives the value, the standard deviation, the gradient and a note field, and `RM-NOTE-TEXT-U` gives the note as text. Plain COBOL calls do not change. See the section Uncertain numbers of [cobol/README.md](cobol/README.md).

## Fortran (unreleased)

- The module `ricemath_viewfactor_uncertain` gives generic interfaces with the names of the plain functions that take `measured` arguments and give a `measured_out` with the value, the standard deviation, the gradient and a note. An optional argument takes the correlation matrix. Plain Fortran calls do not change. See the section Uncertain numbers of [fortran/README.md](fortran/README.md).

## Ada (unreleased)

- The functions of `Tubes_2D` have uncertain forms with the same name that take `Measured` arguments and give an `Uncertain_Result` with the value, the standard deviation, the gradient and a note. Plain Ada calls do not change. See the section Uncertainty of [docs/ada.md](docs/ada.md).

## Go (unreleased)

- The Go module has uncertainty forms (`U` and `Propagate`) for its functions. The page [docs/go.md](docs/go.md) shows the plain call first, and a later section compares it with the uncertain call. Plain Go calls do not change: a test fixes their signatures.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New cargo feature `simd` (off by default): AVX2 kernels for the batch functions on x86-64. The processor is checked at run time. Each result has the bits of the scalar function. The feature needs Rust 1.87. `batch::force_scalar_kernel` forces the scalar kernel.

- No change for users after the last release.

## JavaScript and TypeScript 0.1.1 (2026-12-12)

- First release of the npm package `@ricemath/viewfactor`.
- Gives all 45 functions for `f64` and `f32` numbers. It uses a WebAssembly module. See `docs/wasm.md`.

## Python 0.1.1 (2026-12-11)

- First release of the PyPI package `pyrmathviewfactor`.
- Gives all functions for `f64` and `f32` numbers. See `docs/python.md` and `docs/python-install.md`.

## Rust 0.1.1 (2026-12-08)

- The README now explains the library for a user, with examples.
- The functions are the same as in 0.1.0.

## Rust 0.1.0 (2026-12-08)

First release of the crate `ricemath-viewfactor` on crates.io. It works for `f32` and `f64`, needs no allocation and can run without the standard library.

- Relations: reciprocity and the enclosure summation rule.
- Rectangles: opposed parallel rectangles; perpendicular rectangles with a common edge; parallel rectangles in any position.
- Disks and cylinders: coaxial disks; a disk to a coaxial annulus; the closed right circular cylinder.
- Spheres: a sphere to a coaxial disk; a sphere to a rectangle; concentric spheres.
- 2D strips and tubes: crossed strings; opposed and common-edge strips; offset strips; parallel and concentric cylinders; a plane to a tube row; a strip to a cylinder.
- Differential elements: a parallel rectangle; a perpendicular rectangle; a coaxial disk; a sphere.
- A validation report checks all functions for `f32` and `f64`. See `docs/validation-report.json`.
