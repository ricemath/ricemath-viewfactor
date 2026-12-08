# ricemath-viewfactor

Compute dimensionless radiation view factors (configuration factors) in Rust for engineering and
scientific heat-transfer calculations, using closed-form geometry, Hottel's crossed strings,
reciprocity and the enclosure summation rule.

## What you can compute

- [Compute rectangle view factors](docs/guide/rectangle-view-factors.md): opposed, perpendicular with a common edge, and parallel with offsets.
- [Compute disk and cylinder enclosure view factors](docs/guide/disk-and-cylinder-view-factors.md): coaxial disks, annuli, and the ends and side of a closed cylinder.
- [Compute sphere view factors](docs/guide/sphere-view-factors.md): a sphere to a disk or rectangle, and concentric spheres.
- [Compute strip and tube view factors with crossed strings](docs/guide/strip-and-tube-view-factors.md): infinitely long strips, cylinders, and tube rows.
- [Compute differential element view factors](docs/guide/differential-element-view-factors.md): a plane element to a rectangle, disk, or sphere.
- [Complete enclosure view factors](docs/guide/reciprocity-and-summation-rule.md): reverse a view factor or find the last unknown one.

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a geometry.

## Install and compute rectangle view factors

Release 0.1.0 is prepared; nothing is published (`publish = false`). After the owner publishes,
add this dependency to your `Cargo.toml`:

```toml
[dependencies]
ricemath-viewfactor = "0.1.0"
```

Until then, use a local checkout with `ricemath-viewfactor = { path = "../ricemath-viewfactor" }`.
Compute the view factor between equal, directly opposed rectangles and complete a cube enclosure:

```rust
use ricemath_viewfactor::{parallel_rectangles, reciprocity, summation_remainder};

// Two directly opposed unit squares, one unit apart.
let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
assert_eq!(f12, f21);
// In a cube, the four adjacent faces share the remaining view factor.
let side = summation_remainder(&[f12]).unwrap() / 4.0;
assert!(side > 0.0);
assert!((f12 + 4.0 * side - 1.0).abs() <= f64::EPSILON);
```

## Functions: find a view factor for your geometry

Every function below is available at the crate root and returns `Result<T, Error>`.
`F12` is the fraction of radiation leaving surface 1 that reaches surface 2.
All view factors are dimensionless. In the input column, `L` means any one consistent length unit
(for example metres); `L²` means its square. Angles are in radians. The crate does not convert units.

| Function | Returns (units) | Main inputs (units) | Geometry or rule |
|---|---|---|---|
| `reciprocity` | F21 (dimensionless) | `f12` (dimensionless), `a1`, `a2` (L²; L for 2D) | Reverse direction with A1 F12 = A2 F21. |
| `summation_remainder` | Remaining F (dimensionless) | `known` view factors (dimensionless) | Subtract their sum from one; empty input returns one. |
| `parallel_rectangles` | F12 (dimensionless) | Sides `a`, `b`, separation `c` (L) | Equal rectangles, directly opposed. |
| `perpendicular_rectangles` | F12 (dimensionless) | Source width `w`, target width `h`, common edge `l` (L) | Rectangles in perpendicular planes. |
| `coaxial_disks` | F12 (dimensionless) | Source radius `r1`, target radius `r2`, separation `h` (L) | Parallel disks on one axis. |
| `disk_to_coaxial_annulus` | F12 (dimensionless) | `r1`, `r_inner`, `r_outer`, separation `h` (L) | Disk to ring; inner radius may be zero. |
| `cylinder_end_to_end` | End to opposite end F (dimensionless) | Radius `r`, height `h` (L) | Closed right circular cylinder. |
| `cylinder_end_to_side` | End to side F (dimensionless) | Radius `r`, height `h` (L) | One end disk to the entire side. |
| `cylinder_side_to_end` | Side to one end F (dimensionless) | Radius `r`, height `h` (L) | Reciprocity of end to side. |
| `cylinder_side_to_self` | Side to itself F (dimensionless) | Radius `r`, height `h` (L) | Concave side of the closed cylinder. |
| `sphere_to_coaxial_disk` | Sphere to disk F (dimensionless) | Disk radius `r`, center-to-plane distance `h` (L) | Sphere must not cut the disk plane; sphere radius is not an input. |
| `sphere_to_rectangle_corner` | Sphere to rectangle F (dimensionless) | Sides `a`, `b`, center-to-plane distance `h` (L) | Sphere center on the normal through a corner. |
| `concentric_spheres` | Outer to inner F (dimensionless) | `r_inner`, `r_outer` (L) | Inner to outer is one. |
| `crossed_strings` | F12 (dimensionless) | Crossed and uncrossed string sums, source width `w1` (L) | Hottel's crossed-strings rule for 2D enclosures. |
| `parallel_strips` | F12 (dimensionless) | Width `w`, separation `h` (L) | Equal, directly opposed, infinitely long strips. |
| `strips_common_edge` | F12 (dimensionless) | Widths `w1`, `w2` (L), `angle` (rad) | Infinitely long strips sharing an edge. |
| `parallel_strips_offset` | F12 (dimensionless) | Widths `w1`, `w2`, signed start offset `s`, separation `h` (L) | Source interval starts at zero. |
| `parallel_cylinders` | F12 (dimensionless) | Radius `r`, axis distance `d` (L) | Equal, infinitely long cylinders; touching is allowed. |
| `concentric_cylinders` | Outer to inner F (dimensionless) | `r_inner`, `r_outer` (L) | Infinitely long cylinders; inner to outer is one. |
| `plane_to_tube_row` | Plane to row F (dimensionless) | Tube diameter `d`, pitch `s` (L) | One pitch of an infinitely long tube row. |
| `strip_to_cylinder` | Strip to cylinder F (dimensionless) | Radius `r`, strip bounds `b1`, `b2`, axis-to-plane distance `c` (L) | Axis above x = 0; cylinder must not meet the plane. |
| `element_to_parallel_rectangle` | Element to rectangle F (dimensionless) | Sides `a`, `b`, separation `c` (L) | Element normal passes through a corner. |
| `element_to_perpendicular_rectangle` | Element to rectangle F (dimensionless) | Extents `a`, `b`, plane distance `c` (L) | Element at origin, normal +z; target at y = c, x in [0,a], z in [0,b]. |
| `element_to_coaxial_disk` | Element to disk F (dimensionless) | Radius `r`, axial distance `h` (L) | Disk parallel to the element. |
| `element_to_sphere` | Element to sphere F (dimensionless) | Radius `r`, center distance `d` (L) | Center on element normal; d > r. |
| `parallel_rectangles_offset` | F12 (dimensionless) | `r1`, `r2` corners and plane separation `z` (L) | Axis-parallel edges; evaluates the corner-function sum. |

`Rect<T>` holds `x0`, `x1`, `y0`, `y1`, the coordinates of opposite corners in each rectangle's
plane. The offset function checks finite coordinates, `x0 < x1`, `y0 < y1`, then positive `z`.
Module rustdoc gives each function's geometry, formula, operation order and input checks.

## Handle errors and choose float types

The non-exhaustive `Error` enum implements `Display` and `core::error::Error`:

- `InvalidInput { name, reason }`: an input is nonfinite or outside its domain. Lengths and areas
  must be positive, except the annulus inner radius may be zero. Coordinates and offsets may be
  negative. Input view factors must be in [0, 1]. Checks run in argument order.
- Geometry checks also return `InvalidInput`: inner radius must be less than outer radius,
  cylinder axis distance must be at least its diameter, tube pitch at least tube diameter,
  strip-to-cylinder axis distance greater than radius, element-to-sphere distance greater than
  radius, and strip angle strictly between zero and pi. Rectangles need ordered corners.
- `NoValue { reason }`: individually valid inputs imply an impossible view factor in
  `reciprocity`, `summation_remainder` or `crossed_strings`, or intermediate arithmetic is
  nonfinite because input ratios exceed the float type's range.

The relations accept the small rounding excursions described in their rustdoc: reciprocity can
round to one and the summation remainder to zero. Closed-form outputs are not clamped.
The sphere-to-surface functions take no sphere radius; callers must ensure the stated geometry.

Functions are generic over the sealed `Float` trait, implemented only for `f32` and `f64`.
Use a type suffix such as `1.0_f32` or `1.0_f64` on an input to select the result type.
All inputs in one call use that type. All transcendental math goes through `libm`.

For `no_std`, set `ricemath-viewfactor = { version = "0.1.0", default-features = false }`
after publication, or use the equivalent local path dependency. The crate allocates nothing.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers 26 root functions: 1,063 fixture rows
per type, including 765 values and 298 error cases (22 `NoValue`, 276 `InvalidInput`).
Route O compares against mpmath closed forms at 70 digits; route S checks independent definitions
at 30 digits during fixture generation. Route X adds 56 scipy float64 quadrature checks for seven functions.
Route P tests reciprocity, summation, symmetry, limits and tilings; see [PLAN.md](PLAN.md).
Fixture bounds are `|y - o| <= k * eps * scale`; scale accounts for cancellation, so this is not a universal relative-error claim.
The report's `worst` records error in units of `eps * scale`; fixture `k` is 16. No speed claim is made.

## C library

The C library `capi/` exposes every function of its interface to C with the bits of the Rust
result, as static and shared libraries, with a `no_std` static library option.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md) for build commands and an example.

A pure Go port of every function is in `go/` (package `viewfactor`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding in `perl/` uses FFI::Platypus over the C library; see [docs/perl.md](docs/perl.md).

- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)
- MATLAB and Octave functions: [docs/matlab.md](docs/matlab.md)

## JavaScript and WebAssembly

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI, and `wasm/js/` holds an
ES module wrapper for Node and browsers. It is not published; see [docs/wasm.md](docs/wasm.md).

## Python

The package `pyrmathviewfactor` in `python/` calls the C library through `ctypes`, with the same
bits as the Rust result; see [docs/python.md](docs/python.md).
The PyPI package is `pyrmathviewfactor` (`pip install pyrmathviewfactor`), a platform wheel with the C library inside.

## Citations and licence

The specs record these citations and read states; this README adds no source reading:

- J. R. Howell, *A Catalog of Radiation Heat Transfer Configuration Factors*: `read: none`,
  locator `missing`; catalogue terms have not been checked and it was not opened.
- R. Siegel and J. R. Howell, *Thermal Radiation Heat Transfer*: `read: none`, locator `missing`.
- H. C. Hottel and A. F. Sarofim, *Radiative Transfer*: crossed strings; `read: none`, locator `missing`.
- mpmath 1.4.1: `read: none` in the specs, locator routes O and S in the oracle.
- scipy 1.18.1: `read: none` in the specs, locator route X quadrature; its source was not read.

[PROVENANCE.md](PROVENANCE.md) records permitted documentation sources, including numpy 2.5.5
for the float mirror. Closed forms were written from memory and checked by independent integrals;
no view-factor library code was ported. See [NOTICE](NOTICE) for third-party material.

Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
