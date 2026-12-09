# ricemath-viewfactor

This crate calculates radiation view factors (configuration factors) in Rust.
A view factor is the dimensionless fraction of radiation that leaves one surface and reaches another surface.
The crate is for engineering and scientific heat-transfer calculations.
It uses closed-form geometry, Hottel's crossed strings, reciprocity and the enclosure summation rule.

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates nothing.
- No unsafe code.
- Generic over `f32` and `f64`.
- All transcendental math goes through `libm`.
- Every function returns `Result<T, Error>`.

## Install

```sh
cargo add ricemath-viewfactor
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-viewfactor = "0.1"
```

For `no_std`, use `ricemath-viewfactor = { version = "0.1", default-features = false }`.

## Example

This example calculates the view factor between two equal, directly opposed rectangles.
Then it completes a cube enclosure:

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

## What you can calculate

- [Rectangle view factors](docs/guide/rectangle-view-factors.md): opposed, perpendicular with a common edge, and parallel with offsets.
- [Disk and cylinder enclosure view factors](docs/guide/disk-and-cylinder-view-factors.md): coaxial disks, annuli, and the ends and side of a closed cylinder.
- [Sphere view factors](docs/guide/sphere-view-factors.md): a sphere to a disk or rectangle, and concentric spheres.
- [Strip and tube view factors with crossed strings](docs/guide/strip-and-tube-view-factors.md): infinitely long strips, cylinders, and tube rows.
- [Differential element view factors](docs/guide/differential-element-view-factors.md): a plane element to a rectangle, disk, or sphere.
- [Complete enclosure view factors](docs/guide/reciprocity-and-summation-rule.md): reverse a view factor or find the last unknown one.

To choose a geometry, use the [guide index and “Which function do I need?” map](docs/guide/index.md).

## Functions: find a view factor for your geometry

All functions below are at the crate root. Each function returns `Result<T, Error>`.
`F12` is the fraction of radiation that leaves surface 1 and reaches surface 2.
All view factors are dimensionless. In the input column, `L` is one consistent length unit (for example metres).
`L²` is its square. Angles are in radians. The crate does not convert units.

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

`Rect<T>` holds `x0`, `x1`, `y0`, `y1`. These are the coordinates of opposite corners in the plane of each rectangle.
The offset function checks for finite coordinates, `x0 < x1` and `y0 < y1`. Then it checks for positive `z`.
The module rustdoc gives the geometry, formula, operation order and input checks of each function.

## Handle errors and choose float types

The non-exhaustive `Error` enum implements `Display` and `core::error::Error`:

- `InvalidInput { name, reason }`: an input is nonfinite or outside its domain.
  Lengths and areas must be positive. The annulus inner radius may be zero.
  Coordinates and offsets may be negative. Input view factors must be in [0, 1].
  The checks run in argument order.
- Geometry checks also return `InvalidInput`:
  - The inner radius must be less than the outer radius.
  - The cylinder axis distance must be at least the cylinder diameter.
  - The tube pitch must be at least the tube diameter.
  - The strip-to-cylinder axis distance must be greater than the radius.
  - The element-to-sphere distance must be greater than the radius.
  - The strip angle must be strictly between zero and pi.
  - Rectangles need ordered corners.
- `NoValue { reason }`: the inputs are valid one by one, but together they give an impossible view factor.
  This applies to `reciprocity`, `summation_remainder` and `crossed_strings`.
  `NoValue` also occurs when intermediate arithmetic is nonfinite, because the input ratios exceed the range of the float type.

The relations accept the small rounding excursions that their rustdoc describes.
Reciprocity can round to one. The summation remainder can round to zero. Closed-form outputs are not clamped.
The sphere-to-surface functions take no sphere radius. The caller must make sure that the stated geometry is true.

The functions are generic over the sealed `Float` trait. Only `f32` and `f64` implement it.
To select the result type, put a type suffix on an input, for example `1.0_f32` or `1.0_f64`.
All inputs in one call use that type.

## Check accuracy and validation

[The validation report](docs/validation-report.json) covers 26 root functions.
It has 1,063 fixture rows per type: 765 values and 298 error cases (22 `NoValue`, 276 `InvalidInput`).

- Route O compares against mpmath closed forms at 70 digits.
- Route S checks independent definitions at 30 digits during fixture generation.
- Route X adds 56 scipy float64 quadrature checks for seven functions.
- Route P tests reciprocity, summation, symmetry, limits and tilings. See [PLAN.md](PLAN.md).

The fixture bounds are `|y - o| <= k * eps * scale`. The scale accounts for cancellation.
Thus the bound is not a universal relative-error claim.
The `worst` field of the report records the error in units of `eps * scale`. The fixture `k` is 16.
This README makes no speed claim.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python: the package `pyrmathviewfactor` in `python/`.
It calls the C library through `ctypes` and gives the same bits as the Rust result.
The PyPI package is `pyrmathviewfactor` (`pip install pyrmathviewfactor`), a platform wheel with the C library inside.
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library for C, in `capi/`, with static and shared libraries and a `no_std` static library option.
It gives the bits of the Rust result and uses `unsafe` only at the C boundary.
Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a plain C ABI in `wasm/`, and an ES module wrapper for Node and browsers in `wasm/js/`.
Install the JavaScript package from npm:

```sh
npm install @ricemath/viewfactor
```

Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go, in `go/` (package `viewfactor`, standard library only, `float32` and `float64`).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, in `perl/`, with FFI::Platypus.
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel as an Office add-in.
Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel as an XLL add-in.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The specs record these citations and read states. This README adds no source reading.

- J. R. Howell, *A Catalog of Radiation Heat Transfer Configuration Factors*: `read: none`,
  locator `missing`. The catalogue terms are not checked, and the catalogue was not opened.
- R. Siegel and J. R. Howell, *Thermal Radiation Heat Transfer*: `read: none`, locator `missing`.
- H. C. Hottel and A. F. Sarofim, *Radiative Transfer*: crossed strings; `read: none`, locator `missing`.
- mpmath 1.4.1: `read: none` in the specs, locator routes O and S in the oracle.
- scipy 1.18.1: `read: none` in the specs, locator route X quadrature. Its source was not read.

[PROVENANCE.md](PROVENANCE.md) records the permitted documentation sources, including numpy 2.5.5 for the float mirror.
The closed forms were written from memory and checked by independent integrals.
No view-factor library code was ported. See [NOTICE](NOTICE) for third-party material.

Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
