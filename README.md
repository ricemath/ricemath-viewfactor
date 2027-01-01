# ricemath-viewfactor

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The crate has these features:

- `no_std`: the crate works without the standard library.
- No allocation: the crate allocates no memory.
- No unsafe code with the default features.
- Generic over `f32` and `f64`: one function works for both number types.
- All transcendental math (logarithms, arctangents and the like) goes through the `libm` crate.
- Every function returns `Result<T, Error>`.
- Two dependencies: `libm`, for elementary functions, and `ricemath-core`, for shared measured-value and warning types.

## Install

See the [worked examples](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/examples.md).

Run this command in your project:

```sh
cargo add ricemath-viewfactor
```

Or add this line to the `[dependencies]` table of your `Cargo.toml`:

```toml
ricemath-viewfactor = "0.1"
```

- The crate is on crates.io.
- Rust version: 1.85 or newer (Rust 2024 edition).
- Platforms: any platform that Rust supports. The crate has no system dependency.
- For `no_std`, use `ricemath-viewfactor = { version = "0.1", default-features = false }`.

Import the functions that you need from the crate root:

```rust,ignore
use ricemath_viewfactor::{parallel_rectangles, reciprocity, Error};
```

### SIMD batches

The `simd` feature is off by default. Enable it in your dependency:

```toml
ricemath-viewfactor = { version = "0.1", features = ["simd"] }
```

On x86-64 it adds an AVX2 kernel for `two_surface_exchange_batch`; the other two batch
functions use the scalar kernel there, because AVX2 was not faster. On AArch64 it adds NEON kernels
for all three.
With `std`, x86-64 checks for AVX2 at run time. Other targets use the scalar kernel.
On x86-64 without `std`, the batch kernel is scalar.
Each result has the same bits as the scalar call for that element.
Invalid inputs give the same errors. This feature permits unsafe code in the SIMD module.
Use `batch_kernel()` to check which kernel runs.
See [the measurements and repeat command](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/benchmarks.md) for costs and limits.

### Use the library from another language

The same functions exist for other languages. Only some are in a package registry.

- Python: `pip install pyrmathviewfactor`. See [the Python page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/viewfactor`. See [the WebAssembly page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/wasm.md).
- Go: install with `go get ricemath.com/viewfactor@latest`. The page is [pkg.go.dev/ricemath.com/viewfactor](https://pkg.go.dev/ricemath.com/viewfactor). See [the Go page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/go.md).
- C: in this repository only. Build from a checkout with `cargo build --release -p ricemath-viewfactor-capi`. See [the C page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md).
- Perl: `cpanm Math::RiceMath::Viewfactor`. If the registry does not have this version, build it from the source; see [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md). MATLAB and Octave, Excel: build from a checkout. See [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) and [Excel XLL add-in](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel-xll.md).

## Quick start

This program gets a result. It finds the view factor between two equal squares that face each other.
Then it reverses the direction and completes a cube.

```rust
use ricemath_viewfactor::{
    parallel_rectangles, reciprocity, summation_remainder,
};

fn main() {
    // Two directly opposed squares. Each side is 1 m.
    // They are 1 m apart.
    let f12 = parallel_rectangles(1.0_f64, 1.0, 1.0).unwrap();
    // The two squares are equal, so the view factor is the
    // same in both directions.
    let f21 = reciprocity(f12, 1.0, 1.0).unwrap();
    // In a cube, the four side faces share what is left.
    let side = summation_remainder(&[f12]).unwrap() / 4.0;
    println!("F12 = {f12:.6}");
    println!("F21 = {f21:.6}");
    println!("each side face = {side:.6}");
}
```

The program prints:

```text
F12 = 0.199825
F21 = 0.199825
each side face = 0.200044
```

This program shows an error. The side of a rectangle must be greater than 0.

```rust
use ricemath_viewfactor::{Error, parallel_rectangles};

fn main() {
    // A negative side is not a length, so the call gives an error.
    match parallel_rectangles(-1.0_f64, 1.0, 1.0) {
        Ok(f12) => println!("F12 = {f12:.6}"),
        Err(error @ Error::InvalidInput { .. }) => {
            println!("bad input: {error}");
        }
        Err(error) => println!("no value: {error}"),
    }
}
```

The program prints:

```text
bad input: invalid input a: must be at least 0
```

## Functions

All functions are at the crate root. Each function returns `Result<T, Error>`.
`F12` is the fraction of radiation that leaves surface 1 and reaches surface 2.
All view factors have no unit. `L` means one length unit that you choose, for example metres. `L²` is its square.
Angles are in radians. The crate does not convert units.
To choose a geometry, use the [guide index](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/index.md).
The module rustdoc gives the geometry, the formula, the operation order and the input checks of each function.

Each function name in this table links to its section.

- [`reciprocity`](#reciprocity): returns F21 (dimensionless); inputs `f12` (dimensionless), `a1`, `a2` (L²; L for 2D). Reverse direction with A1 F12 = A2 F21.
- [`summation_remainder`](#summation_remainder): returns Remaining F (dimensionless); inputs `known` view factors (dimensionless). Subtract their sum from one; empty input returns one.
- [`parallel_rectangles`](#parallel_rectangles): returns F12 (dimensionless); inputs Sides `a`, `b`, separation `c` (L). Equal rectangles, directly opposed.
- [`perpendicular_rectangles`](#perpendicular_rectangles): returns F12 (dimensionless); inputs Source width `w`, target width `h`, common edge `l` (L). Rectangles in perpendicular planes.
- [`coaxial_disks`](#coaxial_disks): returns F12 (dimensionless); inputs Source radius `r1`, target radius `r2`, separation `h` (L). Parallel disks on one axis.
- [`disk_to_coaxial_annulus`](#disk_to_coaxial_annulus): returns F12 (dimensionless); inputs `r1`, `r_inner`, `r_outer`, separation `h` (L). Disk to ring; inner radius may be zero.
- [`cylinder_end_to_end`](#cylinder_end_to_end): returns End to opposite end F (dimensionless); inputs Radius `r`, height `h` (L). Closed right circular cylinder.
- [`cylinder_end_to_side`](#cylinder_end_to_side): returns End to side F (dimensionless); inputs Radius `r`, height `h` (L). One end disk to the entire side.
- [`cylinder_side_to_end`](#cylinder_side_to_end): returns Side to one end F (dimensionless); inputs Radius `r`, height `h` (L). Reciprocity of end to side.
- [`cylinder_side_to_self`](#cylinder_side_to_self): returns Side to itself F (dimensionless); inputs Radius `r`, height `h` (L). Concave side of the closed cylinder.
- [`sphere_to_coaxial_disk`](#sphere_to_coaxial_disk): returns Sphere to disk F (dimensionless); inputs Disk radius `r`, center-to-plane distance `h` (L). Sphere must not cut the disk plane; sphere radius is not an input.
- [`sphere_to_rectangle_corner`](#sphere_to_rectangle_corner): returns Sphere to rectangle F (dimensionless); inputs Sides `a`, `b`, center-to-plane distance `h` (L). Sphere center on the normal through a corner.
- [`concentric_spheres`](#concentric_spheres): returns Outer to inner F (dimensionless); inputs `r_inner`, `r_outer` (L). Inner to outer is one.
- [`crossed_strings`](#crossed_strings): returns F12 (dimensionless); inputs Crossed and uncrossed string sums, source width `w1` (L). Hottel's crossed-strings rule for 2D enclosures.
- [`parallel_strips`](#parallel_strips): returns F12 (dimensionless); inputs Width `w`, separation `h` (L). Equal, directly opposed, infinitely long strips.
- [`strips_common_edge`](#strips_common_edge): returns F12 (dimensionless); inputs Widths `w1`, `w2` (L), `angle` (rad). Infinitely long strips sharing an edge.
- [`parallel_strips_offset`](#parallel_strips_offset): returns F12 (dimensionless); inputs Widths `w1`, `w2`, signed start offset `s`, separation `h` (L). Source interval starts at zero.
- [`parallel_cylinders`](#parallel_cylinders): returns F12 (dimensionless); inputs Radius `r`, axis distance `d` (L). Equal, infinitely long cylinders; touching is allowed.
- [`concentric_cylinders`](#concentric_cylinders): returns Outer to inner F (dimensionless); inputs `r_inner`, `r_outer` (L). Infinitely long cylinders; inner to outer is one.
- [`plane_to_tube_row`](#plane_to_tube_row): returns Plane to row F (dimensionless); inputs Tube diameter `d`, pitch `s` (L). One pitch of an infinitely long tube row.
- [`strip_to_cylinder`](#strip_to_cylinder): returns Strip to cylinder F (dimensionless); inputs Radius `r`, strip bounds `b1`, `b2`, axis-to-plane distance `c` (L). Axis above x = 0; cylinder must not meet the plane.
- [`element_to_parallel_rectangle`](#element_to_parallel_rectangle): returns Element to rectangle F (dimensionless); inputs Sides `a`, `b`, separation `c` (L). Element normal passes through a corner.
- [`element_to_perpendicular_rectangle`](#element_to_perpendicular_rectangle): returns Element to rectangle F (dimensionless); inputs Extents `a`, `b`, plane distance `c` (L). Element at origin, normal +z; target at y = c, x in [0,a], z in [0,b].
- [`element_to_coaxial_disk`](#element_to_coaxial_disk): returns Element to disk F (dimensionless); inputs Radius `r`, axial distance `h` (L). Disk parallel to the element.
- [`element_to_sphere`](#element_to_sphere): returns Element to sphere F (dimensionless); inputs Radius `r`, center distance `d` (L). Center on element normal; d > r.
- [`parallel_rectangles_offset`](#parallel_rectangles_offset): returns F12 (dimensionless); inputs `r1`, `r2` corners and plane separation `z` (L). Axis-parallel edges; evaluates the corner-function sum.

### `reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:**

  ```rust,ignore
  pub fn reciprocity<T: Float>(f12: T, a1: T, a2: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `f12` (`T`, no unit): View factor from surface 1 to surface 2. Limits: Finite number from 0 to 1.
  - `a1` (`T`, unit area, any unit; same unit as `a2`): Area of surface 1. Limits: Finite and greater than 0.
  - `a2` (`T`, unit area, same unit as `a1`): Area of surface 2. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` when an input is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the result is greater than 1, because the three inputs do not fit one real shape. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::reciprocity;

  let f = reciprocity(0.2_f64, 1.0, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.100000
  ```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### `summation_remainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:**

  ```rust,ignore
  pub fn summation_remainder<T: Float>(known: &[T]) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `known` (`&[T]`, unit list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Limits: Each is finite and from 0 to 1. The list can be empty.

- **Result:** `Ok(T)`, with no unit. The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` when a value in the list is outside 0 to 1. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the sum is clearly greater than 1. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::summation_remainder;

  let f = summation_remainder(&[0.2_f64, 0.3]).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.500000
  ```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### `parallel_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:**

  ```rust,ignore
  pub fn parallel_rectangles<T: Float>(
      a: T,
      b: T,
      c: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `a` (`T`, unit length, one unit for all lengths): First side of both rectangles. Limits: Finite and greater than 0.
  - `b` (`T`, unit length, one unit for all lengths): Second side of both rectangles. Limits: Finite and greater than 0.
  - `c` (`T`, unit length, one unit for all lengths): Distance between the two rectangles. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::parallel_rectangles;

  let f = parallel_rectangles(1.0_f64, 2.0, 1.5).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.175935
  ```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### `perpendicular_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:**

  ```rust,ignore
  pub fn perpendicular_rectangles<T: Float>(
      w: T,
      h: T,
      l: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `w` (`T`, unit length, one unit for all lengths): Width of the first rectangle, across the shared edge. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Limits: Finite and greater than 0.
  - `l` (`T`, unit length, one unit for all lengths): Length of the shared edge. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::perpendicular_rectangles;

  let f = perpendicular_rectangles(1.0_f64, 2.0, 3.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.318997
  ```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### `coaxial_disks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:**

  ```rust,ignore
  pub fn coaxial_disks<T: Float>(r1: T, r2: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r1` (`T`, unit length, one unit for all lengths): Radius of the first disk. Limits: Finite and greater than 0.
  - `r2` (`T`, unit length, one unit for all lengths): Radius of the second disk. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Distance between the two disks. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::coaxial_disks;

  let f = coaxial_disks(1.0_f64, 1.5, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.324905
  ```

- **Method:** It uses the closed form for two coaxial disks.

### `disk_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:**

  ```rust,ignore
  pub fn disk_to_coaxial_annulus<T: Float>(
      r1: T,
      r_inner: T,
      r_outer: T,
      h: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r1` (`T`, unit length, one unit for all lengths): Radius of the disk. Limits: Finite and greater than 0.
  - `r_inner` (`T`, unit length, same unit): Inner radius of the ring. Limits: Finite and at least 0.
  - `r_outer` (`T`, unit length, one unit for all lengths): Outer radius of the ring. Limits: Finite, greater than 0 and greater than `r_inner`.
  - `h` (`T`, unit length, one unit for all lengths): Distance between the disk and the ring. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::disk_to_coaxial_annulus;

  let f = disk_to_coaxial_annulus(1.0_f64, 0.5, 2.0, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.646714
  ```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### `cylinder_end_to_end`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:**

  ```rust,ignore
  pub fn cylinder_end_to_end<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the cylinder. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::cylinder_end_to_end;

  let f = cylinder_end_to_end(0.5_f64, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.171573
  ```

- **Method:** It uses the closed form for two coaxial disks of the same radius.

### `cylinder_end_to_side`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:**

  ```rust,ignore
  pub fn cylinder_end_to_side<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the cylinder. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::cylinder_end_to_side;

  let f = cylinder_end_to_side(0.5_f64, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.828427
  ```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.

### `cylinder_side_to_end`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:**

  ```rust,ignore
  pub fn cylinder_side_to_end<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the cylinder. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::cylinder_side_to_end;

  let f = cylinder_side_to_end(0.5_f64, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.207107
  ```

- **Method:** It uses reciprocity with the area of the side and the area of the end.

### `cylinder_side_to_self`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:**

  ```rust,ignore
  pub fn cylinder_side_to_self<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the cylinder. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::cylinder_side_to_self;

  let f = cylinder_side_to_self(0.5_f64, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.585786
  ```

- **Method:** It uses the summation rule: the side sees itself and the two ends.

### `sphere_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:**

  ```rust,ignore
  pub fn sphere_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the disk. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::sphere_to_coaxial_disk;

  let f = sphere_to_coaxial_disk(1.0_f64, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.052786
  ```

- **Method:** It uses the closed form for a sphere and a coaxial disk.

### `sphere_to_rectangle_corner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:**

  ```rust,ignore
  pub fn sphere_to_rectangle_corner<T: Float>(
      a: T,
      b: T,
      h: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `a` (`T`, unit length, one unit for all lengths): First side of the rectangle. Limits: Finite and greater than 0.
  - `b` (`T`, unit length, one unit for all lengths): Second side of the rectangle. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::sphere_to_rectangle_corner;

  let f = sphere_to_rectangle_corner(1.0_f64, 2.0, 1.5).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.036589
  ```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### `concentric_spheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:**

  ```rust,ignore
  pub fn concentric_spheres<T: Float>(
      r_inner: T,
      r_outer: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r_inner` (`T`, unit length, one unit for all lengths): Radius of the inner sphere. Limits: Finite and greater than 0.
  - `r_outer` (`T`, unit length, one unit for all lengths): Radius of the outer sphere. Limits: Finite, greater than 0 and greater than `r_inner`.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::concentric_spheres;

  let f = concentric_spheres(1.0_f64, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.250000
  ```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### `crossed_strings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:**

  ```rust,ignore
  pub fn crossed_strings<T: Float>(
      crossed: T,
      uncrossed: T,
      w1: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `crossed` (`T`, unit length, one unit for all lengths): Sum of the lengths of the two crossed strings. Limits: Finite and greater than 0.
  - `uncrossed` (`T`, unit length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Limits: Finite and greater than 0.
  - `w1` (`T`, unit length, one unit for all lengths): Width of the first strip. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` when an input is not a finite number greater than 0. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::crossed_strings;

  let f = crossed_strings(5.0_f64, 4.0, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.500000
  ```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### `parallel_strips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:**

  ```rust,ignore
  pub fn parallel_strips<T: Float>(w: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `w` (`T`, unit length, one unit for all lengths): Width of both strips. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Distance between the strips. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::parallel_strips;

  let f = parallel_strips(1.0_f64, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.414214
  ```

- **Method:** It uses the closed form for two equal, directly opposed strips.

### `strips_common_edge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:**

  ```rust,ignore
  pub fn strips_common_edge<T: Float>(
      w1: T,
      w2: T,
      angle: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `w1` (`T`, unit length, one unit for all lengths): Width of the first strip. Limits: Finite and greater than 0.
  - `w2` (`T`, unit length, one unit for all lengths): Width of the second strip. Limits: Finite and greater than 0.
  - `angle` (`T`, unit radian): Angle between the two strips. Limits: Finite, greater than 0 and less than pi.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::strips_common_edge;

  let f = strips_common_edge(1.0_f64, 1.0, core::f64::consts::FRAC_PI_2).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.292893
  ```

- **Method:** It uses the closed form for two strips with a common edge.

### `parallel_strips_offset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:**

  ```rust,ignore
  pub fn parallel_strips_offset<T: Float>(
      w1: T,
      w2: T,
      s: T,
      h: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `w1` (`T`, unit length, one unit for all lengths): Width of the first strip. Limits: Finite and greater than 0.
  - `w2` (`T`, unit length, one unit for all lengths): Width of the second strip. Limits: Finite and greater than 0.
  - `s` (`T`, unit length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Limits: Finite number, any sign.
  - `h` (`T`, unit length, one unit for all lengths): Distance between the strips. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::parallel_strips_offset;

  let f = parallel_strips_offset(1.0_f64, 1.0, 0.5, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.342371
  ```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### `parallel_cylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:**

  ```rust,ignore
  pub fn parallel_cylinders<T: Float>(r: T, d: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of both cylinders. Limits: Finite and greater than 0.
  - `d` (`T`, unit length, one unit for all lengths): Distance between the two axes. Limits: Finite and at least `2 r` (the pipes may touch, but not overlap).

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::parallel_cylinders;

  let f = parallel_cylinders(1.0_f64, 3.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.110696
  ```

- **Method:** It uses the closed form for two equal cylinders.

### `concentric_cylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:**

  ```rust,ignore
  pub fn concentric_cylinders<T: Float>(
      r_inner: T,
      r_outer: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r_inner` (`T`, unit length, one unit for all lengths): Radius of the inner cylinder. Limits: Finite and greater than 0.
  - `r_outer` (`T`, unit length, one unit for all lengths): Radius of the outer cylinder. Limits: Finite, greater than 0 and greater than `r_inner`.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::concentric_cylinders;

  let f = concentric_cylinders(1.0_f64, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.500000
  ```

- **Method:** It is the ratio of the two radii.

### `plane_to_tube_row`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:**

  ```rust,ignore
  pub fn plane_to_tube_row<T: Float>(d: T, s: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `d` (`T`, unit length, one unit for all lengths): Outer diameter of one tube. Limits: Finite and greater than 0.
  - `s` (`T`, unit length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Limits: Finite and at least `d`.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::plane_to_tube_row;

  let f = plane_to_tube_row(0.05_f64, 0.1).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.657573
  ```

- **Method:** It uses the closed form for one pitch of a tube row.

### `strip_to_cylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:**

  ```rust,ignore
  pub fn strip_to_cylinder<T: Float>(
      r: T,
      b1: T,
      b2: T,
      c: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the cylinder. Limits: Finite and greater than 0.
  - `b1` (`T`, unit length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Limits: Finite number, any sign.
  - `b2` (`T`, unit length, same unit as the other lengths): End of the strip. Limits: Finite and greater than `b1`.
  - `c` (`T`, unit length, one unit for all lengths): Distance from the pipe axis to the plane. Limits: Finite and greater than `r`.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::strip_to_cylinder;

  let f = strip_to_cylinder(1.0_f64, -1.0, 1.0, 3.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.321751
  ```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### `element_to_parallel_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:**

  ```rust,ignore
  pub fn element_to_parallel_rectangle<T: Float>(
      a: T,
      b: T,
      c: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `a` (`T`, unit length, one unit for all lengths): First side of the rectangle. Limits: Finite and greater than 0.
  - `b` (`T`, unit length, one unit for all lengths): Second side of the rectangle. Limits: Finite and greater than 0.
  - `c` (`T`, unit length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::element_to_parallel_rectangle;

  let f = element_to_parallel_rectangle(1.0_f64, 2.0, 1.5).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.122360
  ```

- **Method:** It uses the closed form for a small element and a parallel rectangle.

### `element_to_perpendicular_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:**

  ```rust,ignore
  pub fn element_to_perpendicular_rectangle<T: Float>(
      a: T,
      b: T,
      c: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `a` (`T`, unit length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Limits: Finite and greater than 0.
  - `b` (`T`, unit length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Limits: Finite and greater than 0.
  - `c` (`T`, unit length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::element_to_perpendicular_rectangle;

  let f = element_to_perpendicular_rectangle(1.0_f64, 2.0, 1.5).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.057248
  ```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### `element_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:**

  ```rust,ignore
  pub fn element_to_coaxial_disk<T: Float>(r: T, h: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the disk. Limits: Finite and greater than 0.
  - `h` (`T`, unit length, one unit for all lengths): Distance from the patch to the disk. Limits: Finite and greater than 0.

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::element_to_coaxial_disk;

  let f = element_to_coaxial_disk(1.0_f64, 2.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.200000
  ```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### `element_to_sphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:**

  ```rust,ignore
  pub fn element_to_sphere<T: Float>(r: T, d: T) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r` (`T`, unit length, one unit for all lengths): Radius of the sphere. Limits: Finite and greater than 0.
  - `d` (`T`, unit length, one unit for all lengths): Distance from the patch to the centre of the sphere. Limits: Finite and greater than `r` (the patch is outside the ball).

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::element_to_sphere;

  let f = element_to_sphere(1.0_f64, 3.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.111111
  ```

- **Method:** It uses the closed form: the square of the ratio r over d.

### `parallel_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:**

  ```rust,ignore
  pub fn parallel_rectangles_offset<T: Float>(
      r1: Rect<T>,
      r2: Rect<T>,
      z: T,
  ) -> Result<T, Error>
  ```
  `T` is `f32` or `f64`.

- **Inputs:**

  - `r1` (`Rect<T>`, unit lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. Limits: All four are finite, with `x0 < x1` and `y0 < y1`.
  - `r2` (`Rect<T>`, unit lengths in one unit): Second rectangle, with the same rules as `r1`. Limits: It lies in a plane parallel to the first.
  - `z` (`T`, unit length, one unit for all lengths): Distance between the two planes. Limits: Finite and greater than 0.

  `Rect<T>` is a public struct. It describes one rectangle by the coordinates of opposite corners in its plane. Its fields are:

  | Field | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `x0` | `T` | length | A corner coordinate | finite; x0 < x1 |
  | `x1` | `T` | length | A corner coordinate | finite; x0 < x1 |
  | `y0` | `T` | length | A corner coordinate | finite; y0 < y1 |
  | `y1` | `T` | length | A corner coordinate | finite; y0 < y1 |

- **Result:** `Ok(T)`, with no unit. The view factor: a number from 0 to 1 with no unit.
- **Errors:** the function returns `Err(Error)` in these cases:

  - `Error::InvalidInput` (with the name of the first bad input) when an input is not a finite number or is outside the range above. What to correct: Change the input that the error names, so that it follows the Inputs table.
  - `Error::NoValue` when the numbers are valid but the result is not a finite number. What to correct: Change the inputs so that they describe a real shape.

- **Example:**

  ```rust
  use ricemath_viewfactor::{Rect, parallel_rectangles_offset};

  let a = Rect {
      x0: 0.0_f64,
      x1: 1.0,
      y0: 0.0,
      y1: 1.0,
  };
  let b = Rect {
      x0: 0.5,
      x1: 1.5,
      y0: 0.0,
      y1: 1.0,
  };
  let f = parallel_rectangles_offset(a, b, 1.0).unwrap();
  println!("{f:.6}");
  ```

  The example prints:

  ```text
  0.160030
  ```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

## Errors

The non-exhaustive `Error` enum implements `Display` and `core::error::Error`. It has two cases:

- `InvalidInput { name, reason }`: an input is not finite (NaN or infinite) or is outside its domain.
  `name` is the name of the first bad input. The checks run in argument order.
  - Lengths and areas must be greater than 0. The inner radius of an annulus may be 0.
  - Coordinates and offsets may be negative.
  - Input view factors must be in the range 0 to 1.
  - The inner radius must be less than the outer radius.
  - The axis distance of two cylinders must be at least their diameter.
  - The tube pitch must be at least the tube diameter.
  - The axis distance of a strip-to-cylinder call must be greater than the radius.
  - The element-to-sphere distance must be greater than the radius.
  - The angle between two strips must be greater than 0 and less than pi.
  - Rectangle corners must be in order.
- `NoValue { reason }`: each input is valid, but together they give an impossible view factor.
  This applies to `reciprocity`, `summation_remainder` and `crossed_strings`.
  `NoValue` also occurs when a middle step of the arithmetic is not finite, because the ratios of the inputs are too large for the number type.

The relations accept the small rounding errors that their rustdoc describes.
Reciprocity can round to 1. The summation remainder can round to 0. The functions do not clamp closed-form results.
The sphere-to-surface functions take no sphere radius. You must make sure that the stated geometry is true.

## Number types

The functions are generic over the sealed `Float` trait. Only `f32` and `f64` implement it.
To select the type of the result, put a type suffix on an input, for example `1.0_f32` or `1.0_f64`.
All inputs in one call use that type.

The `name` form takes `f64`; `name_f32` takes `f32` and rounds one time; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when the function has a rational formula; otherwise it is the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold is an error. The complete list is in `docs/number-forms.tsv`.

For example, `parallel_rectangles(1.0_f64, 1.0, 1.0)` gives `Ok(0.199824895698387)`; `parallel_rectangles_f32(1.0_f32, 1.0, 1.0)` gives the `f32` result; `reciprocity_u` accepts measured inputs; and `reciprocity_ratio(1, 1, 4)` gives `Ok(Fraction(1/4))`.

## Accuracy

The authors compared the functions with independent calculations. The comparison covers 26 root functions, in `f32` and in `f64`.
It has 1,063 test rows for each type: 765 values and 298 error cases (22 `NoValue` and 276 `InvalidInput`).

- The main reference is a calculation in 70 digits with the mpmath library.
- A second, independent calculation of the definition, in 30 digits, checked the closed forms.
- A third check used 56 numerical integrals (scipy, `f64`) for seven functions.
- Other tests check reciprocity, summation, symmetry, limits and tilings.

The error limit of each test is 16 times `eps * scale`. `eps` is the rounding step of the number type. `scale` accounts for cancellation.
Thus the limit is not a general claim of relative error.
The largest error found was 1.831 times `eps * scale`, for `element_to_perpendicular_rectangle` in `f64`. It is far below the limit of 16.
See [the validation report](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json) for each function.
This page makes no claim about speed.

## Sources

The closed forms are the standard forms of radiation heat transfer textbooks and catalogues.
The methods are:

- closed forms for rectangles, disks, cylinders, spheres and differential elements,
- Hottel's crossed-strings method for long strips and tubes,
- reciprocity and the summation rule for enclosures.

The authors wrote the code new. They did not port the code of any other library. No author read the textbooks or the catalogue for this release.
Each closed form was checked against an independent numerical integral of its definition.
[PROVENANCE.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/PROVENANCE.md) lists each source, its licence and whether anyone read it. See [NOTICE](https://github.com/ricemath/ricemath-viewfactor/blob/main/NOTICE) for third-party material.

## Numbers with an uncertainty

You do not need this section for the calls above. Read it when your inputs are measured and you want the `+/-` of the result. Plain calls do not change. The uncertain call has one `Measured` (value, `std_dev`) for each input, in the same order. The type is shared by the ricemath libraries: `Measured`, `Uncertain` and `Warning` are those of the crate `ricemath-core` (`ricemath_core::measured`), so a measured value of another ricemath library goes into a `_u` function with no conversion.

```rust,ignore
let plain = parallel_rectangles(1.0_f64, 1.0, 1.0)?;
let side = Measured::new(1.0_f64, 0.01)?;
let r = parallel_rectangles_u(side, side, Measured::exact(1.0))?; // r.value, r.std_dev
```

The value of `r` has the bits of `plain`. The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) has the full example, the warnings and the rules.

The [bibliography](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/bibliography.md) names the source of each function.

## Release notes

Newest first. Only changes that a Rust user can see are here. See the [full CHANGELOG.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

- **0.1.2** (2026-12-14): new pages. Each function has a section in plain words with its inputs, its result, its errors and an example. The functions are the same as in 0.1.1.
- **0.1.1** (2026-12-08): the README now explains the library for a user, with examples. The functions are the same as in 0.1.0.
- **0.1.0** (2026-12-08): first release of the crate on crates.io. It works for `f32` and `f64`, needs no allocation and can run without the standard library.
  - Relations: reciprocity and the enclosure summation rule.
  - Rectangles: opposed parallel rectangles, perpendicular rectangles with a common edge, and parallel rectangles in any position.
  - Disks and cylinders: coaxial disks, a disk to a coaxial annulus, and the closed right circular cylinder.
  - Spheres: a sphere to a coaxial disk, a sphere to a rectangle, and concentric spheres.
  - 2D strips and tubes: crossed strings, opposed and common-edge strips, offset strips, parallel and concentric cylinders, a plane to a tube row, and a strip to a cylinder.
  - Differential elements: a parallel rectangle, a perpendicular rectangle, a coaxial disk and a sphere.
  - A validation report checks all functions for `f32` and `f64`.

## Help

To ask a question or report a problem, open an issue on [the issues page](https://github.com/ricemath/ricemath-viewfactor/issues).


Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
