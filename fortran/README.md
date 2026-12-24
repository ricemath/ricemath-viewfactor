# viewfactor, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

This library gives radiation view factors. A view factor tells you how much of the radiation that leaves one surface lands on another surface. It is a number from 0 to 1. The library has the answer for many common shapes, such as plates, pipes, balls, cones and boxes.

The Fortran module `ricemath_viewfactor` calls the C library of the same name through `iso_c_binding`.

The source is at https://github.com/ricemath/ricemath-viewfactor/tree/main/fortran .

## Install

You need gfortran, the Fortran package manager `fpm`, and Rust (to build the C library).

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-viewfactor
cd ricemath-viewfactor
cargo build --release --manifest-path capi/Cargo.toml
```

2. In the `fpm.toml` of your project, add the module:

```toml
[dependencies]
ricemath_viewfactor = { path = "../ricemath-viewfactor/fortran" }
```

3. Tell `fpm` where the C library is. Run this from your project folder:

```sh
export LD_LIBRARY_PATH="$PWD/../ricemath-viewfactor/target/release"
fpm run --link-flag "-L$PWD/../ricemath-viewfactor/target/release"
```

These commands are for Linux.

## Example

```fortran
program quickstart
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_viewfactor
  implicit none
  real(c_double) :: f
  integer(c_int32_t) :: code
  type(rm_viewfactor_error_detail) :: detail

  ! Two equal plates, 2 wide and 2 long, 1 apart.
  code = rm_viewfactor_parallel_rectangles(2.0_c_double, 2.0_c_double, 1.0_c_double, f, detail)
  if (code == RM_VIEWFACTOR_OK) print '(a, f8.6)', 'plate to plate: ', f

  ! An outer sphere of radius 2 around an inner sphere of radius 1.
  code = rm_viewfactor_concentric_spheres(1.0_c_double, 2.0_c_double, f, detail)
  if (code == RM_VIEWFACTOR_OK) print '(a, f8.6)', 'outer sphere to inner sphere: ', f

  ! A radius that is not allowed. The call returns a code and the program goes on.
  code = rm_viewfactor_concentric_spheres(-1.0_c_double, 2.0_c_double, f, detail)
  if (code /= RM_VIEWFACTOR_OK) then
    print '(a, a, a, a, a, a)', rm_viewfactor_error_kind_name(code), ': ', &
        rm_viewfactor_text(detail%field), ' (', rm_viewfactor_text(detail%reason), ')'
  end if
end program quickstart
```

It prints:

```text
plate to plate: 0.415253
outer sphere to inner sphere: 0.250000
invalid_input: r_inner (must be at least 0)
```

You can run it in the `fortran` folder with `fpm run --example quickstart` and the two settings of the install steps.

## How to read an error

Every function returns a code. The code 0 (`RM_VIEWFACTOR_OK`) is success. Any other code means that the library did not write the result. The program does not stop.

* `rm_viewfactor_error_kind(code)` is the kind: 1 is an input that is not allowed, 2 means that the inputs give no value, 3 is a missing pointer, 4 is a fault inside the library, 5 is an unknown error.
* `rm_viewfactor_error_kind_name(code)` is the name of the kind.
* The last argument of each function, `detail`, is optional. If you give it, `rm_viewfactor_text(detail%field)` is the name of the bad input and `rm_viewfactor_text(detail%reason)` says what is wrong.

## Types

* Numbers are `real(c_double)`. Each function also has a form with `_f32` at the end of its name that uses `real(c_float)`.
* Counts such as `shields` are `integer(c_int32_t)`. Array sizes are `integer(c_size_t)`.
* A rectangle is `type(rm_viewfactor_rect)` with `x0`, `x1`, `y0`, `y1` (`rm_viewfactor_rect_f32` for single precision).
* Lengths use one unit. View factors have no unit. Angles are in radian.
* `rm_viewfactor_version()` is the version of the C library.

## Functions

In each call, `out` is the variable that gets the result.

### reciprocity

**In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.

**Call:**

```fortran
code = rm_viewfactor_reciprocity(f12, a1, a2, out, detail)
```

**Inputs:** `f12` (no unit): View factor from surface 1 to surface 2. Finite number from 0 to 1. `a1` (area, any unit; same unit as `a2`): Area of surface 1. Finite and greater than 0. `a2` (area): Area of surface 2. Finite and greater than 0.

**Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit.

### parallel_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.

**Call:**

```fortran
code = rm_viewfactor_parallel_rectangles(a, b, c, out, detail)
```

**Inputs:** `a` (length, one unit for all lengths): First side of both rectangles. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of both rectangles. Finite and greater than 0. `c` (length, one unit for all lengths): Distance between the two rectangles. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### perpendicular_rectangles

**In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.

**Call:**

```fortran
code = rm_viewfactor_perpendicular_rectangles(w, h, l, out, detail)
```

**Inputs:** `w` (length, one unit for all lengths): Width of the first rectangle, across the shared edge. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the second rectangle, away from the shared edge. Finite and greater than 0. `l` (length, one unit for all lengths): Length of the shared edge. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### coaxial_disks

**In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.

**Call:**

```fortran
code = rm_viewfactor_coaxial_disks(r1, r2, h, out, detail)
```

**Inputs:** `r1` (length, one unit for all lengths): Radius of the first disk. Finite and greater than 0. `r2` (length, one unit for all lengths): Radius of the second disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the two disks. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### disk_to_coaxial_annulus

**In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.

**Call:**

```fortran
code = rm_viewfactor_disk_to_coaxial_annulus(r1, r_inner, r_outer, h, out, detail)
```

**Inputs:** `r1` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `r_inner` (length, same unit): Inner radius of the ring. Finite and at least 0. `r_outer` (length, one unit for all lengths): Outer radius of the ring. Finite, greater than 0 and greater than `r_inner`. `h` (length, one unit for all lengths): Distance between the disk and the ring. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_end_to_end

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.

**Call:**

```fortran
code = rm_viewfactor_cylinder_end_to_end(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_end_to_side

**In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.

**Call:**

```fortran
code = rm_viewfactor_cylinder_end_to_side(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_side_to_end

**In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.

**Call:**

```fortran
code = rm_viewfactor_cylinder_side_to_end(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cylinder_side_to_self

**In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.

**Call:**

```fortran
code = rm_viewfactor_cylinder_side_to_self(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `h` (length, one unit for all lengths): Height of the cylinder (distance between the two end disks). Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.

**Call:**

```fortran
code = rm_viewfactor_sphere_to_coaxial_disk(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_rectangle_corner

**In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.

**Call:**

```fortran
code = rm_viewfactor_sphere_to_rectangle_corner(a, b, h, out, detail)
```

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the centre of the sphere to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### concentric_spheres

**In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.

**Call:**

```fortran
code = rm_viewfactor_concentric_spheres(r_inner, r_outer, out, detail)
```

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner sphere. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer sphere. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes.

### crossed_strings

**In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.

**Call:**

```fortran
code = rm_viewfactor_crossed_strings(crossed, uncrossed, w1, out, detail)
```

**Inputs:** `crossed` (length, one unit for all lengths): Sum of the lengths of the two crossed strings. Finite and greater than 0. `uncrossed` (length, one unit for all lengths): Sum of the lengths of the two uncrossed strings. Finite and greater than 0. `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_strips

**In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.

**Call:**

```fortran
code = rm_viewfactor_parallel_strips(w, h, out, detail)
```

**Inputs:** `w` (length, one unit for all lengths): Width of both strips. Finite and greater than 0. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### strips_common_edge

**In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.

**Call:**

```fortran
code = rm_viewfactor_strips_common_edge(w1, w2, angle, out, detail)
```

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `angle` (radian): Angle between the two strips. Finite, greater than 0 and less than pi.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_strips_offset

**In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.

**Call:**

```fortran
code = rm_viewfactor_parallel_strips_offset(w1, w2, s, h, out, detail)
```

**Inputs:** `w1` (length, one unit for all lengths): Width of the first strip. Finite and greater than 0. `w2` (length, one unit for all lengths): Width of the second strip. Finite and greater than 0. `s` (length, same unit as the other lengths): Sideways shift of the start of the second strip; it can be negative. Finite number, any sign. `h` (length, one unit for all lengths): Distance between the strips. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_cylinders

**In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.

**Call:**

```fortran
code = rm_viewfactor_parallel_cylinders(r, d, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of both cylinders. Finite and greater than 0. `d` (length, one unit for all lengths): Distance between the two axes. Finite and at least `2 r` (the pipes may touch, but not overlap).

**Result:** The view factor: a number from 0 to 1 with no unit.

### concentric_cylinders

**In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.

**Call:**

```fortran
code = rm_viewfactor_concentric_cylinders(r_inner, r_outer, out, detail)
```

**Inputs:** `r_inner` (length, one unit for all lengths): Radius of the inner cylinder. Finite and greater than 0. `r_outer` (length, one unit for all lengths): Radius of the outer cylinder. Finite, greater than 0 and greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### plane_to_tube_row

**In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.

**Call:**

```fortran
code = rm_viewfactor_plane_to_tube_row(d, s, out, detail)
```

**Inputs:** `d` (length, one unit for all lengths): Outer diameter of one tube. Finite and greater than 0. `s` (length, one unit for all lengths): Distance between the centres of two next tubes (the pitch). Finite and at least `d`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### strip_to_cylinder

**In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.

**Call:**

```fortran
code = rm_viewfactor_strip_to_cylinder(r, b1, b2, c, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the cylinder. Finite and greater than 0. `b1` (length, same unit as the other lengths): Start of the strip, measured on the plane from the foot of the pipe axis. Finite number, any sign. `b2` (length, same unit as the other lengths): End of the strip. Finite and greater than `b1`. `c` (length, one unit for all lengths): Distance from the pipe axis to the plane. Finite and greater than `r`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_parallel_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.

**Call:**

```fortran
code = rm_viewfactor_element_to_parallel_rectangle(a, b, c, out, detail)
```

**Inputs:** `a` (length, one unit for all lengths): First side of the rectangle. Finite and greater than 0. `b` (length, one unit for all lengths): Second side of the rectangle. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_perpendicular_rectangle

**In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.

**Call:**

```fortran
code = rm_viewfactor_element_to_perpendicular_rectangle(a, b, c, out, detail)
```

**Inputs:** `a` (length, one unit for all lengths): Length of the rectangle side that lies in the plane of the patch. Finite and greater than 0. `b` (length, one unit for all lengths): Height of the rectangle, away from the plane of the patch. Finite and greater than 0. `c` (length, one unit for all lengths): Distance from the patch to the plane of the rectangle. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_coaxial_disk

**In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.

**Call:**

```fortran
code = rm_viewfactor_element_to_coaxial_disk(r, h, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the disk. Finite and greater than 0. `h` (length, one unit for all lengths): Distance from the patch to the disk. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_sphere

**In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.

**Call:**

```fortran
code = rm_viewfactor_element_to_sphere(r, d, out, detail)
```

**Inputs:** `r` (length, one unit for all lengths): Radius of the sphere. Finite and greater than 0. `d` (length, one unit for all lengths): Distance from the patch to the centre of the sphere. Finite and greater than `r` (the patch is outside the ball).

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_rectangles_offset

**In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.

**Call:**

```fortran
code = rm_viewfactor_parallel_rectangles_offset(r1, r2, z, out, detail)
```

**Inputs:** `r1` (`Rect`, lengths in one unit): First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. All four are finite, with `x0 < x1` and `y0 < y1`. `r2` (`Rect`): Second rectangle, with the same rules as `r1`. It lies in a plane parallel to the first. `z` (length, one unit for all lengths): Distance between the two planes. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### summation_remainder

**In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.

**Call:**

```fortran
code = rm_viewfactor_summation_remainder(known, known_len, out, detail)
```

**Inputs:** `known` (list of numbers, no unit): View factors from one surface to the other surfaces, one for each surface that you know. Each is finite and from 0 to 1. The list can be empty.

**Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0.

### coaxial_cylinders_outer_to_inner

**In plain words:** Two tubes, one inside the other, of equal length. How much of the radiation that leaves the inside of the outer wall goes to the inner cylinder?

**Call:**

```fortran
code = rm_viewfactor_coaxial_cylinders_outer_to_inner(r_inner, r_outer, l, out, detail)
```

**Inputs:** `r_inner`, `r_outer`, `l` (length, one unit for all lengths): inner radius, outer radius and length. Finite and greater than 0, with `r_outer` greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### coaxial_cylinders_inner_to_outer

**In plain words:** Two tubes, one inside the other, of equal length. How much of the radiation that leaves the inner tube lands on the outer wall?

**Call:**

```fortran
code = rm_viewfactor_coaxial_cylinders_inner_to_outer(r_inner, r_outer, l, out, detail)
```

**Inputs:** `r_inner`, `r_outer`, `l` (length, one unit for all lengths): inner radius, outer radius and length. Finite and greater than 0, with `r_outer` greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### coaxial_cylinders_outer_to_self

**In plain words:** Two tubes, one inside the other, of equal length. How much of the radiation that leaves the inside of the outer wall goes on the outer wall itself?

**Call:**

```fortran
code = rm_viewfactor_coaxial_cylinders_outer_to_self(r_inner, r_outer, l, out, detail)
```

**Inputs:** `r_inner`, `r_outer`, `l` (length, one unit for all lengths): inner radius, outer radius and length. Finite and greater than 0, with `r_outer` greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### coaxial_cylinders_outer_to_end

**In plain words:** Two tubes, one inside the other, of equal length. How much of the radiation that leaves the inside of the outer wall goes out through one ring-shaped end?

**Call:**

```fortran
code = rm_viewfactor_coaxial_cylinders_outer_to_end(r_inner, r_outer, l, out, detail)
```

**Inputs:** `r_inner`, `r_outer`, `l` (length, one unit for all lengths): inner radius, outer radius and length. Finite and greater than 0, with `r_outer` greater than `r_inner`.

**Result:** The view factor: a number from 0 to 1 with no unit.

### annulus_to_coaxial_disk

**In plain words:** Annulus to coaxial disk. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_annulus_to_coaxial_disk(r_inner, r_outer, r2, h, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### annulus_to_coaxial_annulus

**In plain words:** Annulus to coaxial annulus. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, &
    h, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_parallel_rectangle_offset

**In plain words:** Element to parallel rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_element_to_parallel_rectangle_offset(x0, x1, y0, y1, c, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_perpendicular_rectangle_offset

**In plain words:** Element to perpendicular rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1, out, &
    detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_parallel_disk_offset

**In plain words:** Element to parallel disk offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_element_to_parallel_disk_offset(r, h, e, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### element_to_parallel_annulus_offset

**In plain words:** Element to parallel annulus offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_element_to_parallel_annulus_offset(r_inner, r_outer, h, e, out, &
    detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### perpendicular_rectangles_offset

**In plain words:** Perpendicular rectangles offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_perpendicular_rectangles_offset(r1, r2, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### two_surface_exchange

**In plain words:** Two surface exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_two_surface_exchange(e1, e2, a1, a2, f12, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### reradiating_exchange

**In plain words:** Reradiating exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_reradiating_exchange(e1, e2, a1, a2, f12, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_parallel_rectangle_offset

**In plain words:** Sphere to parallel rectangle offset. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_coaxial_annulus

**In plain words:** Sphere to coaxial annulus. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_sphere_to_coaxial_annulus(r_inner, r_outer, h, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### parallel_cylinders_unequal

**In plain words:** Parallel cylinders unequal. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_parallel_cylinders_unequal(r1, r2, d, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cone_lateral_to_base

**In plain words:** Inside a closed cone, how much of the radiation that leaves the curved side lands on the flat base?

**Call:**

```fortran
code = rm_viewfactor_cone_lateral_to_base(half_angle, out, detail)
```

**Inputs:** `half_angle` (radian): the angle between the axis and the side at the tip. Greater than 0 and less than pi/2.

**Result:** The view factor: a number from 0 to 1 with no unit.

### cone_lateral_to_lateral

**In plain words:** Inside a closed cone, how much of the radiation that leaves the curved side lands on the curved side again?

**Call:**

```fortran
code = rm_viewfactor_cone_lateral_to_lateral(half_angle, out, detail)
```

**Inputs:** `half_angle` (radian): the angle between the axis and the side at the tip. Greater than 0 and less than pi/2.

**Result:** The view factor: a number from 0 to 1 with no unit.

### frustum_end_to_lateral

**In plain words:** A cone with the tip cut off, closed by two flat ends. How much of the radiation that leaves one end lands on the curved side?

**Call:**

```fortran
code = rm_viewfactor_frustum_end_to_lateral(r_end, r_other, h, out, detail)
```

**Inputs:** `r_end`, `r_other`, `h` (length, one unit for all lengths): radius of the chosen end, radius of the other end, and height. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### frustum_lateral_to_end

**In plain words:** A cone with the tip cut off. How much of the radiation that leaves the curved side lands on one end?

**Call:**

```fortran
code = rm_viewfactor_frustum_lateral_to_end(r_end, r_other, h, out, detail)
```

**Inputs:** `r_end`, `r_other`, `h` (length, one unit for all lengths): radius of the chosen end, radius of the other end, and height. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### frustum_lateral_to_lateral

**In plain words:** A cone with the tip cut off. How much of the radiation that leaves the curved side lands on the curved side again?

**Call:**

```fortran
code = rm_viewfactor_frustum_lateral_to_lateral(r1, r2, h, out, detail)
```

**Inputs:** `r1`, `r2`, `h` (length, one unit for all lengths): the two end radii and the height. Finite and greater than 0.

**Result:** The view factor: a number from 0 to 1 with no unit.

### shielded_plates_exchange

**In plain words:** Shielded plates exchange. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_shielded_plates_exchange(e1, e2, e_shield, shields, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### sphere_to_triangle

**In plain words:** Sphere to triangle. It is a view factor between the two shapes of its name; the result has no unit.

**Call:**

```fortran
code = rm_viewfactor_sphere_to_triangle(p0, p1, p2, out, detail)
```

**Inputs:** Every input is a finite number. Lengths use one unit for all lengths, areas use its square, and angles are in radians. Lengths and radii are greater than 0 unless the name says an offset; an inner radius is less than its outer radius.

**Result:** The view factor: a number from 0 to 1 with no unit.

### gray_enclosure_heat_flows

**In plain words:** A closed space with `n` grey walls. What net heat flow leaves each wall?

**Call:**

```fortran
code = rm_viewfactor_gray_enclosure_heat_flows(n, f, f_len, area, area_len, emissivity, &
    emissivity_len, eb, eb_len, work, work_len, q, q_len, detail)
```

**Inputs:** `n`: the number of walls. `f` (no unit): the `n*n` view factors, row by row: the factor from wall i to wall j is element `(i-1)*n + j`. `area` (area unit), `emissivity` (no unit) and `eb` (power per area, the black body emission of each wall): `n` values each. Each `_len` argument is the size of its array. `work` is scratch space that you give, with size `work_len`; `n*(n+1)` elements are enough.

**Result:** `q(1:n)`: the net heat flow from each wall, in the unit of `eb` times the area unit. `q_len` is the size of `q`.

Not in this language: batch_kernel, concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch

## Uncertain numbers

This section is for a caller whose inputs have a standard deviation. The plain calls above do not change: same names, same arguments, same results. To use uncertain numbers, use the module `ricemath_viewfactor_uncertain` in place of `ricemath_viewfactor`. It gives everything of the plain module, and the name of each function (for example `rm_viewfactor_concentric_spheres`) also takes `measured` numbers.

Give one `measured(value, std_dev)` for each input, in the order of the plain call, and a `measured_out` for the result. A `std_dev` of 0 is an exact input.

Plain call and uncertain call, side by side:

```fortran
program uncertain_example
  use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
  use ricemath_viewfactor_uncertain
  implicit none
  real(c_double) :: f
  type(measured_out) :: g
  integer(c_int32_t) :: code
  type(rm_viewfactor_error_detail) :: detail

  ! Plain call.
  code = rm_viewfactor_concentric_spheres(1.0_c_double, 2.0_c_double, f, detail)
  ! Uncertain call: one measured number for each input.
  code = rm_viewfactor_concentric_spheres(measured(1.0_c_double, 0.01_c_double), &
      measured(2.0_c_double, 0.02_c_double), g, detail)
  if (code == RM_VIEWFACTOR_OK) print '(a, f8.6, a, f8.6)', 'value ', g%value, ' std_dev ', g%std_dev
end program uncertain_example
```

The value of `g` has the same bits as `f`. `g%std_dev` is the standard deviation of the result, and `g%gradient` has the partial derivatives, one for each input. An optional last argument `corr` takes the correlation matrix (a square matrix, one row and one column for each input); without it the inputs are independent. A rectangle input is a `measured_rect` with the four `measured` fields `x0`, `x1`, `y0` and `y1`.

How to read the note: `g%note` is 0 when there is nothing to report. The call still gives the status `RM_VIEWFACTOR_OK` when the note is not 0. `rm_viewfactor_note_text(g%note)` gives the text. `near_limit` with the name of an input says that the value plus or minus two standard deviations of this input leaves its range; the result is complete, but treat the standard deviation with care. `unavailable` with a reason says that the value and the standard deviation are not valid because the function has a jump near this point. `rm_viewfactor_note_kind(g%note)` gives `RM_VIEWFACTOR_NOTE_NEAR_LIMIT` or `RM_VIEWFACTOR_NOTE_UNAVAILABLE`.

A `std_dev` that is negative, infinite or not a number gives an error status, and `detail%field` is `std_dev`.

The uncertain forms are for the double precision functions with a real input. Plain calls do not change.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Release notes

* 0.1.1: the first release of the Fortran module. It has 50 functions, each for double and single precision.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
