# viewfactor, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

This library gives radiation view factors. A view factor tells you how much of the radiation that leaves one surface lands on another surface. It is a number from 0 to 1. The library has the answer for many common shapes, such as plates, pipes, balls, cones and boxes.

The R package `ricemathviewfactor` calls the C library of the same name.

The source is at https://github.com/ricemath/ricemath-viewfactor/tree/main/r .

## Install

You need R 4.0 or newer, a C compiler, and Rust (to build the C library).

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-viewfactor
cd ricemath-viewfactor
cargo build --release --manifest-path capi/Cargo.toml
```

2. Tell R where the header and the library are, then install the package:

```sh
export RICEMATH_VIEWFACTOR_INCLUDE="$PWD/capi/include"
export RICEMATH_VIEWFACTOR_LIBDIR="$PWD/target/release"
R CMD INSTALL r
```

3. In R, load it with `library(ricemathviewfactor)`.

These commands are for Linux. The package links the static C library into itself at install time, so the build folder can be moved or deleted after `R CMD INSTALL`.

## Example

```r
library(ricemathviewfactor)

# Two equal plates, 2 wide and 2 long, 1 apart.
f <- parallel_rectangles(2, 2, 1)
cat(sprintf("plate to plate: %.6f\n", f))

# An outer sphere of radius 2 around an inner sphere of radius 1.
f <- concentric_spheres(1, 2)
cat(sprintf("outer sphere to inner sphere: %.6f\n", f))

# A radius that is not allowed. The call gives an R error and the program goes on.
message <- tryCatch(concentric_spheres(-1, 2), error = function(e) conditionMessage(e))
cat(message, "\n", sep = "")
```

It prints:

```text
plate to plate: 0.415253
outer sphere to inner sphere: 0.250000
invalid_input: r_inner (must be at least 0)
```

You can run it in the `r` folder with `Rscript example/quickstart.R`.

## How to read an error

A function that gets an input that is not allowed stops with an R error. The R session does not stop. Catch the error with `tryCatch`. The message has three parts: the kind, the name of the bad input and the reason, for example `invalid_input: r_inner (must be at least 0)`.

* `invalid_input` is an input that is not allowed.
* `no_value` means that the inputs are valid but give no value.
* Other kinds are a fault inside the library. They should not happen with valid use.

An argument that is not one number (or not a vector of the right size) also gives an R error.

## Not offered

`polygon_view_factor` is not in the R package. It takes vertex lists of any length, and the R binding offers only calls with scalar arguments. Use the C library or Rust for it.

The C `_ratio` and `_i64` forms are not offered: the forms of this language come with its own task.

## Types

* Numbers are R numbers (double precision). The single precision forms of the C library are not in this package.
* A rectangle is a vector `c(x0, x1, y0, y1)`. A point is a vector of 3 numbers.
* Lengths use one unit. View factors have no unit. Angles are in radian.

## Numbers with an uncertainty

A function also takes objects of the S3 class `uncertain`, mixed with plain numbers. The package knows the class name and three accessors only: `nominal(x)`, `std_dev(x)` and, if the class has it, `covariance(x, y)`. The result is `value + sum(g[i] * (x[i] - nominal(x[i])))`, made with the operators of the class, so the correlation between inputs stays. A nominal value within 2 `std_dev` of the range gives the full result and a warning of class `viewfactor_near_limit` that names the input (field `input`). A result field that is unavailable is `NA`, and `unavailable(result)` gives the reason for each field name. A result with no field left is an error. A negative, infinite or NaN `std_dev` is an error that names `std_dev`. An array argument takes plain numbers only. The plain call does not change.

Plain call and uncertain call side by side. Your own code makes `h`, an object of class `uncertain`: here the number 2.5 with a `std_dev` of 0.05. `is.numeric` must give FALSE for it, so the package takes the uncertain path:

```r
h <- structure(2.5, class = "uncertain", sd = 0.05)
is.numeric.uncertain <- function(x) FALSE
nominal.uncertain <- function(x) as.numeric(unclass(x))
std_dev.uncertain <- function(x) attr(x, "sd")
cylinder_end_to_end(1.0, 2.5)  # plain call: a number
cylinder_end_to_end(1.0, h)    # uncertain call: an `uncertain` result
```

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Functions

Each function takes numbers and gives one number.

### version

**Call:** `version()` (no arguments).

**Result:** The version text of the native C library.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Call:**

```r
reciprocity(f12, a1, a2)
```

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.

**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.

### parallel_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Call:**

```r
parallel_rectangles(a, b, c)
```

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### perpendicular_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Call:**

```r
perpendicular_rectangles(w, h, l)
```

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### coaxial_disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Call:**

```r
coaxial_disks(r1, r2, h)
```

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### disk_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Call:**

```r
disk_to_coaxial_annulus(r1, r_inner, r_outer, h)
```

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_end_to_end

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Call:**

```r
cylinder_end_to_end(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_end_to_side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Call:**

```r
cylinder_end_to_side(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_side_to_end

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Call:**

```r
cylinder_side_to_end(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_side_to_self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Call:**

```r
cylinder_side_to_self(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Call:**

```r
sphere_to_coaxial_disk(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_rectangle_corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Call:**

```r
sphere_to_rectangle_corner(a, b, h)
```

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### concentric_spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Call:**

```r
concentric_spheres(r_inner, r_outer)
```

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.

### crossed_strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Call:**

```r
crossed_strings(crossed, uncrossed, w1)
```

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Call:**

```r
parallel_strips(w, h)
```

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### strips_common_edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Call:**

```r
strips_common_edge(w1, w2, angle)
```

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_strips_offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Call:**

```r
parallel_strips_offset(w1, w2, s, h)
```

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Call:**

```r
parallel_cylinders(r, d)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).

**Result:** The view factor: a number from 0 to 1 with no unit.

### concentric_cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Call:**

```r
concentric_cylinders(r_inner, r_outer)
```

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### plane_to_tube_row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Call:**

```r
plane_to_tube_row(d, s)
```

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### strip_to_cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Call:**

```r
strip_to_cylinder(r, b1, b2, c)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_parallel_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Call:**

```r
element_to_parallel_rectangle(a, b, c)
```

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_perpendicular_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Call:**

```r
element_to_perpendicular_rectangle(a, b, c)
```

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Call:**

```r
element_to_coaxial_disk(r, h)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Call:**

```r
element_to_sphere(r, d)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Call:**

```r
parallel_rectangles_offset(r1, r2, z)
```

`r1` and `r2` are numbers of the form `c(x0, x1, y0, y1)`.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### summation_remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Call:**

```r
summation_remainder(known)
```

`known` is a vector of numbers (it may be empty).

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.

**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.

### coaxial_cylinders_outer_to_inner

**In plain words:** Coaxial cylinders outer to inner. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### coaxial_cylinders_inner_to_outer

**In plain words:** Coaxial cylinders inner to outer. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
coaxial_cylinders_inner_to_outer(r_inner, r_outer, l)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### coaxial_cylinders_outer_to_self

**In plain words:** Coaxial cylinders outer to self. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
coaxial_cylinders_outer_to_self(r_inner, r_outer, l)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### coaxial_cylinders_outer_to_end

**In plain words:** Coaxial cylinders outer to end. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
coaxial_cylinders_outer_to_end(r_inner, r_outer, l)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### annulus_to_coaxial_disk

**In plain words:** Annulus to coaxial disk. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
annulus_to_coaxial_disk(r_inner, r_outer, r2, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### annulus_to_coaxial_annulus

**In plain words:** Annulus to coaxial annulus. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### element_to_parallel_rectangle_offset

**In plain words:** Element to parallel rectangle offset. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
element_to_parallel_rectangle_offset(x0, x1, y0, y1, c)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### element_to_perpendicular_rectangle_offset

**In plain words:** Element to perpendicular rectangle offset. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### element_to_parallel_disk_offset

**In plain words:** Element to parallel disk offset. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
element_to_parallel_disk_offset(r, h, e)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### element_to_parallel_annulus_offset

**In plain words:** Element to parallel annulus offset. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
element_to_parallel_annulus_offset(r_inner, r_outer, h, e)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### perpendicular_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on another rectangle in a plane at a right angle? The rectangles can have different sizes and positions.

**Call:**

```r
perpendicular_rectangles_offset(r1, r2)
```

`r1` and `r2` are numbers of the form `c(x0, x1, y0, y1)`.

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. For `r1 = r2 = (0, 1, 0, 1)` the result is 0.200044 (COBOL: `0.200044`, status 0).

**Result:** The view factor: a number from 0 to 1 with no unit.

### two_surface_exchange

**In plain words:** Two surface exchange. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
two_surface_exchange(e1, e2, a1, a2, f12)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### reradiating_exchange

**In plain words:** Reradiating exchange. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
reradiating_exchange(e1, e2, a1, a2, f12)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### sphere_to_parallel_rectangle_offset

**In plain words:** Sphere to parallel rectangle offset. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### sphere_to_coaxial_annulus

**In plain words:** Sphere to coaxial annulus. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
sphere_to_coaxial_annulus(r_inner, r_outer, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### parallel_cylinders_unequal

**In plain words:** Parallel cylinders unequal. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
parallel_cylinders_unequal(r1, r2, d)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### cone_lateral_to_base

**In plain words:** Cone lateral to base. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
cone_lateral_to_base(half_angle)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### cone_lateral_to_lateral

**In plain words:** Cone lateral to lateral. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
cone_lateral_to_lateral(half_angle)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### frustum_end_to_lateral

**In plain words:** Frustum end to lateral. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
frustum_end_to_lateral(r_end, r_other, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### frustum_lateral_to_end

**In plain words:** Frustum lateral to end. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
frustum_lateral_to_end(r_end, r_other, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### frustum_lateral_to_lateral

**In plain words:** Frustum lateral to lateral. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
frustum_lateral_to_lateral(r1, r2, h)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### shielded_plates_exchange

**In plain words:** Shielded plates exchange. It is a view factor, or a heat exchange that uses view factors, between the shapes of its name.

**Call:**

```r
shielded_plates_exchange(e1, e2, e_shield, shields)
```

`shields` is a whole number, 0 or more.

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radian. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** A number. A view factor is from 0 to 1 and has no unit.

### sphere_to_triangle

**In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? Give the three corners relative to the ball centre.

**Call:**

```r
sphere_to_triangle(p0, p1, p2)
```

`p0`, `p1` and `p2` are points: each is a vector of 3 numbers.

**Inputs:** `p0`, `p1`, `p2` (length, one unit): the three corners `x`, `y`, `z`, all finite and not on one line. For the corners (2, 0, 0), (2, 1, 0), (2, 0, 1) the result is 0.008860.

**Result:** The view factor: a number from 0 to 1 with no unit.

### gray_enclosure_heat_flows

**In plain words:** How much net heat leaves each wall of a closed space? Give the view factors, areas, surface properties and radiation powers of all walls.

**Call:**

```r
gray_enclosure_heat_flows(f, area, emissivity, eb)
```

`f` is a square matrix: `f[i, j]` is the view factor from wall i to wall j. `area`, `emissivity` and `eb` are vectors with one number for each wall. The result is a vector with the net heat flow of each wall.

**Inputs:** `n` (count): number of surfaces. `f` (no unit): the n by n view factors, row by row, each row sums to 1 within 2^-10. `area` (area): n values greater than 0. `emissivity` (no unit): n values greater than 0 and at most 1. `eb` (power for each area): n values, 0 or more. `work` (scratch, at least n*(n+1) values) and `q` (room for n values).

**Result:** The net heat flow out of each surface, written into `q`, in area unit times the unit of `eb`. A positive value means that the surface loses heat. For two surfaces with `f = [0, 1, 1, 0]`, areas 1 and 1, emissivities 0.8 and 0.8 and `eb` 5.67 and 0.567 the result is 3.402 and -3.402.

Not in this language: batch_kernel, concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch

## Release notes

* 0.1.1: the first release of the R package. It has 50 functions.
* Unreleased: the package has tests in `r/tests`. They compare the functions with stored reference values and check that a bad input gives an R error. After `R CMD INSTALL`, run them with `testthat`. The repository check builds the package and runs them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
