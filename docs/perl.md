# Math::RiceMath::Viewfactor, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

The Perl module is `Math::RiceMath::Viewfactor`. It calls the Rust core through the C library, so the numbers are the same as in Rust. It has 45 functions. Each one has a version for `f64` and a version for `f32` (the name ends in `_f32`).

## Install

Install with `cpanm Math::RiceMath::Viewfactor`. If the registry does not have this version, build it from the source. From a copy of this repository, on Linux:

```sh
git clone https://github.com/ricemath/ricemath-viewfactor.git
cd ricemath-viewfactor
cargo build --release -p ricemath-viewfactor-capi
export RICEMATH_VIEWFACTOR_LIB="$PWD/target/release/libricemath_viewfactor_capi.so"
export PERL5LIB="$PWD/perl/lib"
perl perl/examples/example.pl
```

`cpanm` installs the C library through Alien::RiceMath, a runtime prerequisite of the Perl module. You can use your own C library by setting `RICEMATH_VIEWFACTOR_LIB` to its full path.

```sh
cpanm Math::RiceMath::Viewfactor
```

Use Perl 5.20 or newer on Linux or macOS. The module needs FFI::Platypus 2.00 or newer and Alien::RiceMath.

- On macOS, use `target/release/libricemath_viewfactor_capi.dylib` instead.
- Set `RICEMATH_VIEWFACTOR_LIB` to an absolute path before you load the module. Without it, the loader checks Alien::RiceMath, shared distribution files, FFI::CheckLib, system paths and the release library next to the source tree, in that order.
- A wrong path raises `Math::RiceMath::Viewfactor::Error::LibraryNotFound`. Its text gives the path that you chose and the default path.
- To install the Perl files, run `perl Makefile.PL`, `make` and `make install` in the `perl/` folder. These commands do not build or copy the C library.

## Quick start

This program gets results and shows an error. It is the file `perl/examples/example.pl`.

```perl
package main;

use strict;
use warnings;

use Carp                       qw(croak);
use Math::RiceMath::Viewfactor qw(
    parallel_rectangles reciprocity coaxial_disks_f32
    cylinder_end_to_side element_to_sphere
);

my $opposite = parallel_rectangles( 1, 1, 1 );
printf "opposed squares: %.6f\n",      $opposite;
printf "reverse direction: %.6f\n",    reciprocity( $opposite, 1, 1 );
printf "disks f32: %.6f\n",            coaxial_disks_f32( 1, 1, 1 );
printf "cylinder end to side: %.6f\n", cylinder_end_to_side( 1, 2 );
printf "element to sphere: %.6f\n",    element_to_sphere( 1, 2 );

my $ok = eval { element_to_sphere( 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Viewfactor::Error::InvalidInput');
    printf "caught %s: %s: %s\n", $error->kind_name, $error->field, $error->reason;
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
opposed squares: 0.199825
reverse direction: 0.199825
disks f32: 0.381966
cylinder end to side: 0.828427
element to sphere: 0.250000
caught invalid_input: d: must be greater than r
```

This second program shows an error and its fields:

```perl
use strict;
use warnings;
use Math::RiceMath::Viewfactor qw(reciprocity);

my $ok = eval { reciprocity( 2, 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    printf "kind: %s\n", $error->kind_name;
    printf "field: %s\n", $error->field;
    printf "reason: %s\n", $error->reason;
}
```

```text
kind: invalid_input
field: f12
reason: must be a view factor in [0, 1]
```

## Functions

Each name in the table links to its section. Use one length unit in a call. Areas use its square. Angles are in radian. View factors and exchange factors have no unit. Each function has a version for `f32`: add `_f32` to the name. That version rounds the inputs to `f32`, calculates in `f32` and returns a Perl number.

- A rectangle argument is a hash reference with the keys `x0`, `x1`, `y0` and `y1`.
- A point is an array reference of exactly three numbers.
- `known` is an array reference of view factors. An empty list `[]` is valid.
- The enclosure function takes array references. It changes `work` and `q` in place.

| Functions (f64 / f32) | Arguments in order | Result |
|---|---|---|
| [`cylinder_end_to_end`](#cylinder_end_to_end) / `cylinder_end_to_end_f32` | `r, h` | The view factor: |
| [`cylinder_end_to_side`](#cylinder_end_to_side) / `cylinder_end_to_side_f32` | `r, h` | The view factor: |
| [`cylinder_side_to_end`](#cylinder_side_to_end) / `cylinder_side_to_end_f32` | `r, h` | The view factor: |
| [`cylinder_side_to_self`](#cylinder_side_to_self) / `cylinder_side_to_self_f32` | `r, h` | The view factor: |
| [`coaxial_cylinders_outer_to_inner`](#coaxial_cylinders_outer_to_inner) / `coaxial_cylinders_outer_to_inner_f32` | `r_inner, r_outer, l` | The view factor: |
| [`coaxial_cylinders_inner_to_outer`](#coaxial_cylinders_inner_to_outer) / `coaxial_cylinders_inner_to_outer_f32` | `r_inner, r_outer, l` | The view factor: |
| [`coaxial_cylinders_outer_to_self`](#coaxial_cylinders_outer_to_self) / `coaxial_cylinders_outer_to_self_f32` | `r_inner, r_outer, l` | The view factor: |
| [`coaxial_cylinders_outer_to_end`](#coaxial_cylinders_outer_to_end) / `coaxial_cylinders_outer_to_end_f32` | `r_inner, r_outer, l` | The view factor: |
| [`coaxial_disks`](#coaxial_disks) / `coaxial_disks_f32` | `r1, r2, h` | The view factor: |
| [`disk_to_coaxial_annulus`](#disk_to_coaxial_annulus) / `disk_to_coaxial_annulus_f32` | `r1, r_inner, r_outer, h` | The view factor: |
| [`annulus_to_coaxial_disk`](#annulus_to_coaxial_disk) / `annulus_to_coaxial_disk_f32` | `r_inner, r_outer, r2, h` | The view factor: |
| [`annulus_to_coaxial_annulus`](#annulus_to_coaxial_annulus) / `annulus_to_coaxial_annulus_f32` | `r1_inner, r1_outer, r2_inner, r2_outer, h` | The view factor: |
| [`element_to_parallel_rectangle`](#element_to_parallel_rectangle) / `element_to_parallel_rectangle_f32` | `a, b, c` | The view factor: |
| [`element_to_perpendicular_rectangle`](#element_to_perpendicular_rectangle) / `element_to_perpendicular_rectangle_f32` | `a, b, c` | The view factor: |
| [`element_to_coaxial_disk`](#element_to_coaxial_disk) / `element_to_coaxial_disk_f32` | `r, h` | The view factor: |
| [`element_to_sphere`](#element_to_sphere) / `element_to_sphere_f32` | `r, d` | The view factor: |
| [`element_to_parallel_rectangle_offset`](#element_to_parallel_rectangle_offset) / `element_to_parallel_rectangle_offset_f32` | `x0, x1, y0, y1, c` | The view factor: |
| [`element_to_perpendicular_rectangle_offset`](#element_to_perpendicular_rectangle_offset) / `element_to_perpendicular_rectangle_offset_f32` | `d, y0, y1, z0, z1` | The view factor: |
| [`element_to_parallel_disk_offset`](#element_to_parallel_disk_offset) / `element_to_parallel_disk_offset_f32` | `r, h, e` | The view factor: |
| [`element_to_parallel_annulus_offset`](#element_to_parallel_annulus_offset) / `element_to_parallel_annulus_offset_f32` | `r_inner, r_outer, h, e` | The view factor: |
| [`parallel_rectangles_offset`](#parallel_rectangles_offset) / `parallel_rectangles_offset_f32` | `r1, r2, z` | The view factor: |
| [`perpendicular_rectangles_offset`](#perpendicular_rectangles_offset) / `perpendicular_rectangles_offset_f32` | `r1, r2` | The view factor: |
| [`parallel_rectangles`](#parallel_rectangles) / `parallel_rectangles_f32` | `a, b, c` | The view factor: |
| [`perpendicular_rectangles`](#perpendicular_rectangles) / `perpendicular_rectangles_f32` | `w, h, l` | The view factor: |
| [`reciprocity`](#reciprocity) / `reciprocity_f32` | `f12, a1, a2` | The view factor from surface 2 to surface 1: |
| [`summation_remainder`](#summation_remainder) / `summation_remainder_f32` | `known` | The view factor that is left: |
| [`two_surface_exchange`](#two_surface_exchange) / `two_surface_exchange_f32` | `e1, e2, a1, a2, f12` | The exchange factor: |
| [`reradiating_exchange`](#reradiating_exchange) / `reradiating_exchange_f32` | `e1, e2, a1, a2, f12` | The exchange factor: |
| [`shielded_plates_exchange`](#shielded_plates_exchange) / `shielded_plates_exchange_f32` | `e1, e2, e_shield, shields` | The exchange factor: |
| [`gray_enclosure_heat_flows`](#gray_enclosure_heat_flows) / `gray_enclosure_heat_flows_f32` | `n, f, area, emissivity, eb, work, q` | Nothing. |
| [`sphere_to_coaxial_disk`](#sphere_to_coaxial_disk) / `sphere_to_coaxial_disk_f32` | `r, h` | The view factor: |
| [`sphere_to_rectangle_corner`](#sphere_to_rectangle_corner) / `sphere_to_rectangle_corner_f32` | `a, b, h` | The view factor: |
| [`concentric_spheres`](#concentric_spheres) / `concentric_spheres_f32` | `r_inner, r_outer` | The view factor: |
| [`sphere_to_parallel_rectangle_offset`](#sphere_to_parallel_rectangle_offset) / `sphere_to_parallel_rectangle_offset_f32` | `x0, x1, y0, y1, h` | The view factor: |
| [`sphere_to_coaxial_annulus`](#sphere_to_coaxial_annulus) / `sphere_to_coaxial_annulus_f32` | `r_inner, r_outer, h` | The view factor: |
| [`sphere_to_triangle`](#sphere_to_triangle) / `sphere_to_triangle_f32` | `p0, p1, p2` | The view factor: |
| [`crossed_strings`](#crossed_strings) / `crossed_strings_f32` | `crossed, uncrossed, w1` | The view factor: |
| [`parallel_strips`](#parallel_strips) / `parallel_strips_f32` | `w, h` | The view factor: |
| [`strips_common_edge`](#strips_common_edge) / `strips_common_edge_f32` | `w1, w2, angle` | The view factor: |
| [`parallel_strips_offset`](#parallel_strips_offset) / `parallel_strips_offset_f32` | `w1, w2, s, h` | The view factor: |
| [`parallel_cylinders`](#parallel_cylinders) / `parallel_cylinders_f32` | `r, d` | The view factor: |
| [`concentric_cylinders`](#concentric_cylinders) / `concentric_cylinders_f32` | `r_inner, r_outer` | The view factor: |
| [`plane_to_tube_row`](#plane_to_tube_row) / `plane_to_tube_row_f32` | `d, s` | The view factor: |
| [`strip_to_cylinder`](#strip_to_cylinder) / `strip_to_cylinder_f32` | `r, b1, b2, c` | The view factor: |
| [`parallel_cylinders_unequal`](#parallel_cylinders_unequal) / `parallel_cylinders_unequal_f32` | `r1, r2, d` | The view factor: |

### `cylinder_end_to_end`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** `Math::RiceMath::Viewfactor::cylinder_end_to_end($r, $h)`, or `cylinder_end_to_end($r, $h)` after `use Math::RiceMath::Viewfactor qw(cylinder_end_to_end);`. For single precision, call `cylinder_end_to_end_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(cylinder_end_to_end cylinder_end_to_end_f32);

printf "f64: %.6f\n", cylinder_end_to_end(1, 2);
printf "f32: %.4f\n", cylinder_end_to_end_f32(1, 2);
```

```text
f64: 0.171573
f32: 0.1716
```

- **Method:** It uses the closed form for two coaxial disks of the same radius.

### `cylinder_end_to_side`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** `Math::RiceMath::Viewfactor::cylinder_end_to_side($r, $h)`, or `cylinder_end_to_side($r, $h)` after `use Math::RiceMath::Viewfactor qw(cylinder_end_to_side);`. For single precision, call `cylinder_end_to_side_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(cylinder_end_to_side cylinder_end_to_side_f32);

printf "f64: %.6f\n", cylinder_end_to_side(1, 2);
printf "f32: %.4f\n", cylinder_end_to_side_f32(1, 2);
```

```text
f64: 0.828427
f32: 0.8284
```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.

### `cylinder_side_to_end`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** `Math::RiceMath::Viewfactor::cylinder_side_to_end($r, $h)`, or `cylinder_side_to_end($r, $h)` after `use Math::RiceMath::Viewfactor qw(cylinder_side_to_end);`. For single precision, call `cylinder_side_to_end_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(cylinder_side_to_end cylinder_side_to_end_f32);

printf "f64: %.6f\n", cylinder_side_to_end(1, 2);
printf "f32: %.4f\n", cylinder_side_to_end_f32(1, 2);
```

```text
f64: 0.207107
f32: 0.2071
```

- **Method:** It uses reciprocity with the area of the side and the area of the end.

### `cylinder_side_to_self`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** `Math::RiceMath::Viewfactor::cylinder_side_to_self($r, $h)`, or `cylinder_side_to_self($r, $h)` after `use Math::RiceMath::Viewfactor qw(cylinder_side_to_self);`. For single precision, call `cylinder_side_to_self_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(cylinder_side_to_self cylinder_side_to_self_f32);

printf "f64: %.6f\n", cylinder_side_to_self(1, 2);
printf "f32: %.4f\n", cylinder_side_to_self_f32(1, 2);
```

```text
f64: 0.585786
f32: 0.5858
```

- **Method:** It uses the summation rule: the side sees itself and the two ends.

### `coaxial_cylinders_outer_to_inner`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on the outer face of the inner tube?
- **Call:** `Math::RiceMath::Viewfactor::coaxial_cylinders_outer_to_inner($r_inner, $r_outer, $l)`, or `coaxial_cylinders_outer_to_inner($r_inner, $r_outer, $l)` after `use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_inner);`. For single precision, call `coaxial_cylinders_outer_to_inner_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | number | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_inner coaxial_cylinders_outer_to_inner_f32);

printf "f64: %.6f\n", coaxial_cylinders_outer_to_inner(1, 2, 3);
printf "f32: %.4f\n", coaxial_cylinders_outer_to_inner_f32(1, 2, 3);
```

```text
f64: 0.385759
f32: 0.3858
```

- **Method:** It uses a closed form with arctangent terms for coaxial cylinders of equal length.

### `coaxial_cylinders_inner_to_outer`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the outer face of the inner tube lands on the inner face of the outer tube?
- **Call:** `Math::RiceMath::Viewfactor::coaxial_cylinders_inner_to_outer($r_inner, $r_outer, $l)`, or `coaxial_cylinders_inner_to_outer($r_inner, $r_outer, $l)` after `use Math::RiceMath::Viewfactor qw(coaxial_cylinders_inner_to_outer);`. For single precision, call `coaxial_cylinders_inner_to_outer_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | number | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(coaxial_cylinders_inner_to_outer coaxial_cylinders_inner_to_outer_f32);

printf "f64: %.6f\n", coaxial_cylinders_inner_to_outer(1, 2, 3);
printf "f32: %.4f\n", coaxial_cylinders_inner_to_outer_f32(1, 2, 3);
```

```text
f64: 0.771519
f32: 0.7715
```

- **Method:** It multiplies the outer-to-inner value by the ratio of the radii (reciprocity).

### `coaxial_cylinders_outer_to_self`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on another part of the same face?
- **Call:** `Math::RiceMath::Viewfactor::coaxial_cylinders_outer_to_self($r_inner, $r_outer, $l)`, or `coaxial_cylinders_outer_to_self($r_inner, $r_outer, $l)` after `use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_self);`. For single precision, call `coaxial_cylinders_outer_to_self_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | number | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_self coaxial_cylinders_outer_to_self_f32);

printf "f64: %.6f\n", coaxial_cylinders_outer_to_self(1, 2, 3);
printf "f32: %.4f\n", coaxial_cylinders_outer_to_self_f32(1, 2, 3);
```

```text
f64: 0.288184
f32: 0.2882
```

- **Method:** It uses a closed form with arctangent terms for a tube face that sees itself.

### `coaxial_cylinders_outer_to_end`

- **In plain words:** Two round tubes of the same length share one centre line, one inside the other. How much of the radiation that leaves the inner face of the outer tube lands on one ring-shaped end between the tubes?
- **Call:** `Math::RiceMath::Viewfactor::coaxial_cylinders_outer_to_end($r_inner, $r_outer, $l)`, or `coaxial_cylinders_outer_to_end($r_inner, $r_outer, $l)` after `use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_end);`. For single precision, call `coaxial_cylinders_outer_to_end_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the inner tube. | Finite, greater than 0, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outer tube. | Finite and greater than `r_inner`. |
| `l` | number | length | Length of both tubes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(coaxial_cylinders_outer_to_end coaxial_cylinders_outer_to_end_f32);

printf "f64: %.6f\n", coaxial_cylinders_outer_to_end(1, 2, 3);
printf "f32: %.4f\n", coaxial_cylinders_outer_to_end_f32(1, 2, 3);
```

```text
f64: 0.163028
f32: 0.1630
```

- **Method:** It uses the summation rule: what does not reach the inner tube or the same face is shared by the two ends.

### `coaxial_disks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** `Math::RiceMath::Viewfactor::coaxial_disks($r1, $r2, $h)`, or `coaxial_disks($r1, $r2, $h)` after `use Math::RiceMath::Viewfactor qw(coaxial_disks);`. For single precision, call `coaxial_disks_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | length, one unit for all lengths | Radius of the first disk. | Finite and greater than 0. |
| `r2` | number | length, one unit for all lengths | Radius of the second disk. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Distance between the two disks. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(coaxial_disks coaxial_disks_f32);

printf "f64: %.6f\n", coaxial_disks(1, 1, 1);
printf "f32: %.4f\n", coaxial_disks_f32(1, 1, 1);
```

```text
f64: 0.381966
f32: 0.3820
```

- **Method:** It uses the closed form for two coaxial disks.

### `disk_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** `Math::RiceMath::Viewfactor::disk_to_coaxial_annulus($r1, $r_inner, $r_outer, $h)`, or `disk_to_coaxial_annulus($r1, $r_inner, $r_outer, $h)` after `use Math::RiceMath::Viewfactor qw(disk_to_coaxial_annulus);`. For single precision, call `disk_to_coaxial_annulus_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `r_inner` | number | length, same unit | Inner radius of the ring. | Finite and at least 0. |
| `r_outer` | number | length, one unit for all lengths | Outer radius of the ring. | Finite, greater than 0 and greater than `r_inner`. |
| `h` | number | length, one unit for all lengths | Distance between the disk and the ring. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(disk_to_coaxial_annulus disk_to_coaxial_annulus_f32);

printf "f64: %.6f\n", disk_to_coaxial_annulus(1, 0.5, 1, 2);
printf "f32: %.4f\n", disk_to_coaxial_annulus_f32(1, 0.5, 1, 2);
```

```text
f64: 0.123514
f32: 0.1235
```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### `annulus_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate that faces it on the same centre line?
- **Call:** `Math::RiceMath::Viewfactor::annulus_to_coaxial_disk($r_inner, $r_outer, $r2, $h)`, or `annulus_to_coaxial_disk($r_inner, $r_outer, $r2, $h)` after `use Math::RiceMath::Viewfactor qw(annulus_to_coaxial_disk);`. For single precision, call `annulus_to_coaxial_disk_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the hole of the ring. | Finite, 0 or more, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `r2` | number | length | Radius of the round plate. | Finite and greater than 0. |
| `h` | number | length | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(annulus_to_coaxial_disk annulus_to_coaxial_disk_f32);

printf "f64: %.6f\n", annulus_to_coaxial_disk(0.5, 1, 1, 2);
printf "f32: %.4f\n", annulus_to_coaxial_disk_f32(0.5, 1, 1, 2);
```

```text
f64: 0.164685
f32: 0.1647
```

- **Method:** It combines the closed forms for coaxial disks, weighted by area.

### `annulus_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring that faces it on the same centre line?
- **Call:** `Math::RiceMath::Viewfactor::annulus_to_coaxial_annulus($r1_inner, $r1_outer, $r2_inner, $r2_outer, $h)`, or `annulus_to_coaxial_annulus($r1_inner, $r1_outer, $r2_inner, $r2_outer, $h)` after `use Math::RiceMath::Viewfactor qw(annulus_to_coaxial_annulus);`. For single precision, call `annulus_to_coaxial_annulus_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1_inner` | number | length | Radius of the hole of the first ring. | Finite, 0 or more, and less than `r1_outer`. |
| `r1_outer` | number | length | Radius of the outside of the first ring. | Finite and greater than `r1_inner`. |
| `r2_inner` | number | length | Radius of the hole of the second ring. | Finite, 0 or more, and less than `r2_outer`. |
| `r2_outer` | number | length | Radius of the outside of the second ring. | Finite and greater than `r2_inner`. |
| `h` | number | length | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(annulus_to_coaxial_annulus annulus_to_coaxial_annulus_f32);

printf "f64: %.6f\n", annulus_to_coaxial_annulus(0.5, 1, 0.5, 1, 2);
printf "f32: %.4f\n", annulus_to_coaxial_annulus_f32(0.5, 1, 0.5, 1, 2);
```

```text
f64: 0.119183
f32: 0.1192
```

- **Method:** It combines the closed forms for a disk and a coaxial ring, weighted by area.

### `element_to_parallel_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** `Math::RiceMath::Viewfactor::element_to_parallel_rectangle($a, $b, $c)`, or `element_to_parallel_rectangle($a, $b, $c)` after `use Math::RiceMath::Viewfactor qw(element_to_parallel_rectangle);`. For single precision, call `element_to_parallel_rectangle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | length, one unit for all lengths | First side of the rectangle. | Finite and greater than 0. |
| `b` | number | length, one unit for all lengths | Second side of the rectangle. | Finite and greater than 0. |
| `c` | number | length, one unit for all lengths | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_parallel_rectangle element_to_parallel_rectangle_f32);

printf "f64: %.6f\n", element_to_parallel_rectangle(1, 1, 1);
printf "f32: %.4f\n", element_to_parallel_rectangle_f32(1, 1, 1);
```

```text
f64: 0.138532
f32: 0.1385
```

- **Method:** It uses the closed form for a small element and a parallel rectangle.

### `element_to_perpendicular_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** `Math::RiceMath::Viewfactor::element_to_perpendicular_rectangle($a, $b, $c)`, or `element_to_perpendicular_rectangle($a, $b, $c)` after `use Math::RiceMath::Viewfactor qw(element_to_perpendicular_rectangle);`. For single precision, call `element_to_perpendicular_rectangle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | length, one unit for all lengths | Length of the rectangle side that lies in the plane of the patch. | Finite and greater than 0. |
| `b` | number | length, one unit for all lengths | Height of the rectangle, away from the plane of the patch. | Finite and greater than 0. |
| `c` | number | length, one unit for all lengths | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_perpendicular_rectangle element_to_perpendicular_rectangle_f32);

printf "f64: %.6f\n", element_to_perpendicular_rectangle(1, 1, 1);
printf "f32: %.4f\n", element_to_perpendicular_rectangle_f32(1, 1, 1);
```

```text
f64: 0.055734
f32: 0.0557
```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### `element_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** `Math::RiceMath::Viewfactor::element_to_coaxial_disk($r, $h)`, or `element_to_coaxial_disk($r, $h)` after `use Math::RiceMath::Viewfactor qw(element_to_coaxial_disk);`. For single precision, call `element_to_coaxial_disk_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Distance from the patch to the disk. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_coaxial_disk element_to_coaxial_disk_f32);

printf "f64: %.6f\n", element_to_coaxial_disk(1, 1);
printf "f32: %.4f\n", element_to_coaxial_disk_f32(1, 1);
```

```text
f64: 0.500000
f32: 0.5000
```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### `element_to_sphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** `Math::RiceMath::Viewfactor::element_to_sphere($r, $d)`, or `element_to_sphere($r, $d)` after `use Math::RiceMath::Viewfactor qw(element_to_sphere);`. For single precision, call `element_to_sphere_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the sphere. | Finite and greater than 0. |
| `d` | number | length, one unit for all lengths | Distance from the patch to the centre of the sphere. | Finite and greater than `r` (the patch is outside the ball). |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_sphere element_to_sphere_f32);

printf "f64: %.6f\n", element_to_sphere(1, 2);
printf "f32: %.4f\n", element_to_sphere_f32(1, 2);
```

```text
f64: 0.250000
f32: 0.2500
```

- **Method:** It uses the closed form: the square of the ratio r over d.

### `element_to_parallel_rectangle_offset`

- **In plain words:** A very small patch faces a rectangle on a parallel plane, and the rectangle is not straight above the patch. How much of the radiation that leaves the patch lands on the rectangle?
- **Call:** `Math::RiceMath::Viewfactor::element_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $c)`, or `element_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $c)` after `use Math::RiceMath::Viewfactor qw(element_to_parallel_rectangle_offset);`. For single precision, call `element_to_parallel_rectangle_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x0` | number | length | Left edge of the rectangle, measured from the point above the patch. | Finite; signed. |
| `x1` | number | length | Right edge of the rectangle. | Finite and greater than `x0`. |
| `y0` | number | length | Near edge of the rectangle. | Finite; signed. |
| `y1` | number | length | Far edge of the rectangle. | Finite and greater than `y0`. |
| `c` | number | length | Distance between the patch and the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_parallel_rectangle_offset element_to_parallel_rectangle_offset_f32);

printf "f64: %.6f\n", element_to_parallel_rectangle_offset(0, 1, 0, 1, 1);
printf "f32: %.4f\n", element_to_parallel_rectangle_offset_f32(0, 1, 0, 1, 1);
```

```text
f64: 0.138532
f32: 0.1385
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `element_to_perpendicular_rectangle_offset`

- **In plain words:** A very small patch faces a rectangle on a plane at a right angle to the patch, and the rectangle can be shifted. How much of the radiation that leaves the patch lands on the rectangle?
- **Call:** `Math::RiceMath::Viewfactor::element_to_perpendicular_rectangle_offset($d, $y0, $y1, $z0, $z1)`, or `element_to_perpendicular_rectangle_offset($d, $y0, $y1, $z0, $z1)` after `use Math::RiceMath::Viewfactor qw(element_to_perpendicular_rectangle_offset);`. For single precision, call `element_to_perpendicular_rectangle_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number | length | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `y0` | number | length | Near edge of the rectangle along the first direction. | Finite; signed. |
| `y1` | number | length | Far edge of the rectangle along the first direction. | Finite and greater than `y0`. |
| `z0` | number | length | Near edge of the rectangle along the second direction. | Finite and 0 or more. |
| `z1` | number | length | Far edge of the rectangle along the second direction. | Finite and greater than `z0`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_perpendicular_rectangle_offset element_to_perpendicular_rectangle_offset_f32);

printf "f64: %.6f\n", element_to_perpendicular_rectangle_offset(1, 0, 1, 0.5, 1.5);
printf "f32: %.4f\n", element_to_perpendicular_rectangle_offset_f32(1, 0, 1, 0.5, 1.5);
```

```text
f64: 0.059168
f32: 0.0592
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `element_to_parallel_disk_offset`

- **In plain words:** A very small patch faces a round plate on a parallel plane, and the centre of the plate is not straight above the patch. How much of the radiation that leaves the patch lands on the plate?
- **Call:** `Math::RiceMath::Viewfactor::element_to_parallel_disk_offset($r, $h, $e)`, or `element_to_parallel_disk_offset($r, $h, $e)` after `use Math::RiceMath::Viewfactor qw(element_to_parallel_disk_offset);`. For single precision, call `element_to_parallel_disk_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length | Radius of the plate. | Finite and greater than 0. |
| `h` | number | length | Distance between the patch and the plane of the plate. | Finite and greater than 0. |
| `e` | number | length | Sideways distance from the point above the patch to the centre of the plate. | Finite and 0 or more. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_parallel_disk_offset element_to_parallel_disk_offset_f32);

printf "f64: %.6f\n", element_to_parallel_disk_offset(1, 1, 0.5);
printf "f32: %.4f\n", element_to_parallel_disk_offset_f32(1, 1, 0.5);
```

```text
f64: 0.437983
f32: 0.4380
```

- **Method:** It uses the closed form for a small element and an offset disk.

### `element_to_parallel_annulus_offset`

- **In plain words:** A very small patch faces a flat ring on a parallel plane, and the centre of the ring is not straight above the patch. How much of the radiation that leaves the patch lands on the ring?
- **Call:** `Math::RiceMath::Viewfactor::element_to_parallel_annulus_offset($r_inner, $r_outer, $h, $e)`, or `element_to_parallel_annulus_offset($r_inner, $r_outer, $h, $e)` after `use Math::RiceMath::Viewfactor qw(element_to_parallel_annulus_offset);`. For single precision, call `element_to_parallel_annulus_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the hole of the ring. | Finite, greater than 0, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `h` | number | length | Distance between the patch and the plane of the ring. | Finite and greater than 0. |
| `e` | number | length | Sideways distance from the point above the patch to the centre of the ring. | Finite and 0 or more. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(element_to_parallel_annulus_offset element_to_parallel_annulus_offset_f32);

printf "f64: %.6f\n", element_to_parallel_annulus_offset(0.5, 1, 1, 0.5);
printf "f32: %.4f\n", element_to_parallel_annulus_offset_f32(0.5, 1, 1, 0.5);
```

```text
f64: 0.291536
f32: 0.2915
```

- **Method:** It takes the offset-disk closed form for the outer edge and subtracts the one for the hole.

### `parallel_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** `Math::RiceMath::Viewfactor::parallel_rectangles_offset($r1, $r2, $z)`, or `parallel_rectangles_offset($r1, $r2, $z)` after `use Math::RiceMath::Viewfactor qw(parallel_rectangles_offset);`. For single precision, call `parallel_rectangles_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | hash ref (x0, x1, y0, y1) | `Rect`, lengths in one unit | First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. | All four are finite, with `x0 < x1` and `y0 < y1`. |
| `r2` | hash ref (x0, x1, y0, y1) | `Rect` | Second rectangle, with the same rules as `r1`. | It lies in a plane parallel to the first. |
| `z` | number | length, one unit for all lengths | Distance between the two planes. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_rectangles_offset parallel_rectangles_offset_f32);

printf "f64: %.6f\n", parallel_rectangles_offset({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 1, x1 => 2, y0 => 0, y1 => 1 }, 1);
printf "f32: %.4f\n", parallel_rectangles_offset_f32({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 1, x1 => 2, y0 => 0, y1 => 1 }, 1);
```

```text
f64: 0.086050
f32: 0.0861
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `perpendicular_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that is at a right angle to it and can be shifted or have another size?
- **Call:** `Math::RiceMath::Viewfactor::perpendicular_rectangles_offset($r1, $r2)`, or `perpendicular_rectangles_offset($r1, $r2)` after `use Math::RiceMath::Viewfactor qw(perpendicular_rectangles_offset);`. For single precision, call `perpendicular_rectangles_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | hash ref (x0, x1, y0, y1) | `Rect`, lengths in one unit | First rectangle, in the plane z = 0, given by the corners `x0`, `x1`, `y0`, `y1`. | All four finite, with `x0 < x1` and `y0 < y1`. |
| `r2` | hash ref (x0, x1, y0, y1) | `Rect` | Second rectangle, in the plane x = 0. Its `x0` and `x1` are positions along z. | Same rules as `r1`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(perpendicular_rectangles_offset perpendicular_rectangles_offset_f32);

printf "f64: %.6f\n", perpendicular_rectangles_offset({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 0, x1 => 1, y0 => 0, y1 => 1 });
printf "f32: %.4f\n", perpendicular_rectangles_offset_f32({ x0 => 0, x1 => 1, y0 => 0, y1 => 1 }, { x0 => 0, x1 => 1, y0 => 0, y1 => 1 });
```

```text
f64: 0.200044
f32: 0.2000
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `parallel_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** `Math::RiceMath::Viewfactor::parallel_rectangles($a, $b, $c)`, or `parallel_rectangles($a, $b, $c)` after `use Math::RiceMath::Viewfactor qw(parallel_rectangles);`. For single precision, call `parallel_rectangles_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | length, one unit for all lengths | First side of both rectangles. | Finite and greater than 0. |
| `b` | number | length, one unit for all lengths | Second side of both rectangles. | Finite and greater than 0. |
| `c` | number | length, one unit for all lengths | Distance between the two rectangles. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_rectangles parallel_rectangles_f32);

printf "f64: %.6f\n", parallel_rectangles(1, 1, 1);
printf "f32: %.4f\n", parallel_rectangles_f32(1, 1, 1);
```

```text
f64: 0.199825
f32: 0.1998
```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### `perpendicular_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** `Math::RiceMath::Viewfactor::perpendicular_rectangles($w, $h, $l)`, or `perpendicular_rectangles($w, $h, $l)` after `use Math::RiceMath::Viewfactor qw(perpendicular_rectangles);`. For single precision, call `perpendicular_rectangles_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | number | length, one unit for all lengths | Width of the first rectangle, across the shared edge. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Height of the second rectangle, away from the shared edge. | Finite and greater than 0. |
| `l` | number | length, one unit for all lengths | Length of the shared edge. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(perpendicular_rectangles perpendicular_rectangles_f32);

printf "f64: %.6f\n", perpendicular_rectangles(1, 1, 1);
printf "f32: %.4f\n", perpendicular_rectangles_f32(1, 1, 1);
```

```text
f64: 0.200044
f32: 0.2000
```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### `reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** `Math::RiceMath::Viewfactor::reciprocity($f12, $a1, $a2)`, or `reciprocity($f12, $a1, $a2)` after `use Math::RiceMath::Viewfactor qw(reciprocity);`. For single precision, call `reciprocity_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f12` | number | no unit | View factor from surface 1 to surface 2. | Finite number from 0 to 1. |
| `a1` | number | area, any unit; same unit as `a2` | Area of surface 1. | Finite and greater than 0. |
| `a2` | number | area | Area of surface 2. | Finite and greater than 0. |

- **Result:** The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the result is greater than 1, because the three inputs do not fit one real shape. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(reciprocity reciprocity_f32);

printf "f64: %.6f\n", reciprocity(0.2, 1, 2);
printf "f32: %.4f\n", reciprocity_f32(0.2, 1, 2);
```

```text
f64: 0.100000
f32: 0.1000
```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### `summation_remainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** `Math::RiceMath::Viewfactor::summation_remainder($known)`, or `summation_remainder($known)` after `use Math::RiceMath::Viewfactor qw(summation_remainder);`. For single precision, call `summation_remainder_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `known` | array ref of numbers | list of numbers, no unit | View factors from one surface to the other surfaces, one for each surface that you know. | Each is finite and from 0 to 1. The list can be empty. |

- **Result:** The view factor that is left: one minus the sum of the list, as a number from 0 to 1. A sum that is above 1 only by rounding gives 0. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when a value in the list is outside 0 to 1. `Math::RiceMath::Viewfactor::Error::NoValue` when the sum is clearly greater than 1. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(summation_remainder summation_remainder_f32);

printf "f64: %.6f\n", summation_remainder([ 0.2, 0.3 ]);
printf "f32: %.4f\n", summation_remainder_f32([ 0.2, 0.3 ]);
```

```text
f64: 0.500000
f32: 0.5000
```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### `two_surface_exchange`

- **In plain words:** Two grey surfaces exchange heat by radiation and see only each other. This function gives one number that links their temperatures to the heat flow, with the emissivity of both surfaces taken into account.
- **Call:** `Math::RiceMath::Viewfactor::two_surface_exchange($e1, $e2, $a1, $a2, $f12)`, or `two_surface_exchange($e1, $e2, $a1, $a2, $f12)` after `use Math::RiceMath::Viewfactor qw(two_surface_exchange);`. For single precision, call `two_surface_exchange_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | number | no unit | Emissivity of surface 1. | Finite, greater than 0 and at most 1. |
| `e2` | number | no unit | Emissivity of surface 2. | Finite, greater than 0 and at most 1. |
| `a1` | number | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | number | area, same unit as `a1` | Area of surface 2. | Finite and greater than 0. |
| `f12` | number | no unit | View factor from surface 1 to surface 2. | Finite, greater than 0 and at most 1. |

- **Result:** The exchange factor: a number with no unit. Heat flow is sigma times `a1` times this factor times (T1 to the power 4 minus T2 to the power 4). The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. `Math::RiceMath::Viewfactor::Error::NoValue` also when the reverse view factor would be greater than 1. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(two_surface_exchange two_surface_exchange_f32);

printf "f64: %.6f\n", two_surface_exchange(0.8, 0.5, 1, 1, 0.2);
printf "f32: %.4f\n", two_surface_exchange_f32(0.8, 0.5, 1, 1, 0.2);
```

```text
f64: 0.160000
f32: 0.1600
```

- **Method:** It uses the grey-surface resistance formula: 1 over the sum of the surface resistances and the space resistance.

### `reradiating_exchange`

- **In plain words:** Two grey surfaces exchange heat by radiation, and a third surface in the same space gives back all it receives (it neither gains nor loses heat). This function gives the exchange factor of the pair.
- **Call:** `Math::RiceMath::Viewfactor::reradiating_exchange($e1, $e2, $a1, $a2, $f12)`, or `reradiating_exchange($e1, $e2, $a1, $a2, $f12)` after `use Math::RiceMath::Viewfactor qw(reradiating_exchange);`. For single precision, call `reradiating_exchange_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | number | no unit | Emissivity of surface 1. | Finite, greater than 0 and at most 1. |
| `e2` | number | no unit | Emissivity of surface 2. | Finite, greater than 0 and at most 1. |
| `a1` | number | area | Area of surface 1. | Finite and greater than 0. |
| `a2` | number | area, same unit as `a1` | Area of surface 2. | Finite and greater than 0. |
| `f12` | number | no unit | View factor from surface 1 to surface 2. | Finite, greater than 0 and at most 1. |

- **Result:** The exchange factor: a number with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. `Math::RiceMath::Viewfactor::Error::NoValue` also when the reverse view factor would be greater than 1. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(reradiating_exchange reradiating_exchange_f32);

printf "f64: %.6f\n", reradiating_exchange(0.8, 0.5, 1, 1, 0.2);
printf "f32: %.4f\n", reradiating_exchange_f32(0.8, 0.5, 1, 1, 0.2);
```

```text
f64: 0.342857
f32: 0.3429
```

- **Method:** It adds the path through the re-radiating surface to the direct path, then uses the grey-surface resistance formula.

### `shielded_plates_exchange`

- **In plain words:** Two very large parallel grey plates exchange heat, and thin shields stand between them. This function gives the exchange factor with the shields.
- **Call:** `Math::RiceMath::Viewfactor::shielded_plates_exchange($e1, $e2, $e_shield, $shields)`, or `shielded_plates_exchange($e1, $e2, $e_shield, $shields)` after `use Math::RiceMath::Viewfactor qw(shielded_plates_exchange);`. For single precision, call `shielded_plates_exchange_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e1` | number | no unit | Emissivity of plate 1. | Finite, greater than 0 and at most 1. |
| `e2` | number | no unit | Emissivity of plate 2. | Finite, greater than 0 and at most 1. |
| `e_shield` | number | no unit | Emissivity of each shield (the same for all). | Finite, greater than 0 and at most 1. |
| `shields` | integer | count | Number of shields. | Whole number from 0 to 4,294,967,295. |

- **Result:** The exchange factor: a number with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(shielded_plates_exchange shielded_plates_exchange_f32);

printf "f64: %.6f\n", shielded_plates_exchange(0.8, 0.5, 0.1, 2);
printf "f32: %.4f\n", shielded_plates_exchange_f32(0.8, 0.5, 0.1, 2);
```

```text
f64: 0.024845
f32: 0.0248
```

- **Method:** It adds one resistance for each plate and each shield surface.

### `gray_enclosure_heat_flows`

- **In plain words:** A closed space has n grey walls. You know the view factors, areas, emissivities and the emissive power of each wall. This function gives the heat flow that leaves each wall.
- **Call:** `Math::RiceMath::Viewfactor::gray_enclosure_heat_flows($n, $f, $area, $emissivity, $eb, $work, $q)`, or `gray_enclosure_heat_flows($n, $f, $area, $emissivity, $eb, $work, $q)` after `use Math::RiceMath::Viewfactor qw(gray_enclosure_heat_flows);`. For single precision, call `gray_enclosure_heat_flows_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | integer | count | Number of walls. | Whole number greater than 0. |
| `f` | array ref of numbers | no unit | View factors, row by row: `n` times `n` numbers. | Each row sums to 1 within 2^-10. You must give values that obey reciprocity. |
| `area` | array ref of numbers | area | Area of each wall: `n` numbers. | Finite and greater than 0. |
| `emissivity` | array ref of numbers | no unit | Emissivity of each wall: `n` numbers. | Finite, greater than 0 and at most 1. |
| `eb` | array ref of numbers | power per area | Emissive power (blackbody) of each wall: `n` numbers. | Finite and 0 or more. |
| `work` | array ref of numbers | scratch space | Work area. The function writes it. | At least `n*(n+1)` numbers. It must not overlap another argument. |
| `q` | array ref of numbers | power | Output: the heat flow that leaves each wall. The function writes it. | Exactly `n` numbers. |

- **Result:** Nothing. The heat flows are written into `q`. The call returns `undef`.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when a count, an array length or a value is outside its range (the first bad argument in the order of the call is named). `Math::RiceMath::Viewfactor::Error::NoValue` when a pivot is zero or a result is not a finite number. The function may have changed `work` and `q` before it failed. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(gray_enclosure_heat_flows);

my @f    = ( 0, 1, 1, 0 );
my @work = (0) x 6;
my @q    = ( 0, 0 );
gray_enclosure_heat_flows( 2, \@f, [ 1, 1 ], [ 0.8, 0.8 ], [ 100, 50 ], \@work, \@q );
printf "%.4f %.4f\n", @q;
```

```text
33.3333 -33.3333
```

- **Method:** It solves the radiosity equations of a grey enclosure by Gauss elimination.

### `sphere_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** `Math::RiceMath::Viewfactor::sphere_to_coaxial_disk($r, $h)`, or `sphere_to_coaxial_disk($r, $h)` after `use Math::RiceMath::Viewfactor qw(sphere_to_coaxial_disk);`. For single precision, call `sphere_to_coaxial_disk_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the disk. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Distance from the centre of the sphere to the plane of the disk. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(sphere_to_coaxial_disk sphere_to_coaxial_disk_f32);

printf "f64: %.6f\n", sphere_to_coaxial_disk(1, 2);
printf "f32: %.4f\n", sphere_to_coaxial_disk_f32(1, 2);
```

```text
f64: 0.052786
f32: 0.0528
```

- **Method:** It uses the closed form for a sphere and a coaxial disk.

### `sphere_to_rectangle_corner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** `Math::RiceMath::Viewfactor::sphere_to_rectangle_corner($a, $b, $h)`, or `sphere_to_rectangle_corner($a, $b, $h)` after `use Math::RiceMath::Viewfactor qw(sphere_to_rectangle_corner);`. For single precision, call `sphere_to_rectangle_corner_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | length, one unit for all lengths | First side of the rectangle. | Finite and greater than 0. |
| `b` | number | length, one unit for all lengths | Second side of the rectangle. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Distance from the centre of the sphere to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(sphere_to_rectangle_corner sphere_to_rectangle_corner_f32);

printf "f64: %.6f\n", sphere_to_rectangle_corner(1, 1, 1);
printf "f32: %.4f\n", sphere_to_rectangle_corner_f32(1, 1, 1);
```

```text
f64: 0.041667
f32: 0.0417
```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### `concentric_spheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** `Math::RiceMath::Viewfactor::concentric_spheres($r_inner, $r_outer)`, or `concentric_spheres($r_inner, $r_outer)` after `use Math::RiceMath::Viewfactor qw(concentric_spheres);`. For single precision, call `concentric_spheres_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length, one unit for all lengths | Radius of the inner sphere. | Finite and greater than 0. |
| `r_outer` | number | length, one unit for all lengths | Radius of the outer sphere. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(concentric_spheres concentric_spheres_f32);

printf "f64: %.6f\n", concentric_spheres(1, 2);
printf "f32: %.4f\n", concentric_spheres_f32(1, 2);
```

```text
f64: 0.250000
f32: 0.2500
```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### `sphere_to_parallel_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a small ball lands on a rectangle in a plane at some distance from the ball, where the rectangle can be shifted sideways?
- **Call:** `Math::RiceMath::Viewfactor::sphere_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $h)`, or `sphere_to_parallel_rectangle_offset($x0, $x1, $y0, $y1, $h)` after `use Math::RiceMath::Viewfactor qw(sphere_to_parallel_rectangle_offset);`. For single precision, call `sphere_to_parallel_rectangle_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x0` | number | length | Left edge of the rectangle, measured from the point nearest to the ball centre. | Finite; signed. |
| `x1` | number | length | Right edge of the rectangle. | Finite and greater than `x0`. |
| `y0` | number | length | Near edge of the rectangle. | Finite; signed. |
| `y1` | number | length | Far edge of the rectangle. | Finite and greater than `y0`. |
| `h` | number | length | Distance from the ball centre to the plane of the rectangle. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(sphere_to_parallel_rectangle_offset sphere_to_parallel_rectangle_offset_f32);

printf "f64: %.6f\n", sphere_to_parallel_rectangle_offset(0, 1, 0, 1, 1);
printf "f32: %.4f\n", sphere_to_parallel_rectangle_offset_f32(0, 1, 0, 1, 1);
```

```text
f64: 0.041667
f32: 0.0417
```

- **Method:** It adds and subtracts four signed corner terms of the closed form.

### `sphere_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring whose centre line goes through the centre of the ball?
- **Call:** `Math::RiceMath::Viewfactor::sphere_to_coaxial_annulus($r_inner, $r_outer, $h)`, or `sphere_to_coaxial_annulus($r_inner, $r_outer, $h)` after `use Math::RiceMath::Viewfactor qw(sphere_to_coaxial_annulus);`. For single precision, call `sphere_to_coaxial_annulus_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length | Radius of the hole of the ring. | Finite, 0 or more, and less than `r_outer`. |
| `r_outer` | number | length | Radius of the outside of the ring. | Finite and greater than `r_inner`. |
| `h` | number | length | Distance from the ball centre to the plane of the ring. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(sphere_to_coaxial_annulus sphere_to_coaxial_annulus_f32);

printf "f64: %.6f\n", sphere_to_coaxial_annulus(0.5, 1, 2);
printf "f32: %.4f\n", sphere_to_coaxial_annulus_f32(0.5, 1, 2);
```

```text
f64: 0.037858
f32: 0.0379
```

- **Method:** It uses the closed form for the difference of two coaxial disks.

### `sphere_to_triangle`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle, measured from the centre of the ball.
- **Call:** `Math::RiceMath::Viewfactor::sphere_to_triangle($p0, $p1, $p2)`, or `sphere_to_triangle($p0, $p1, $p2)` after `use Math::RiceMath::Viewfactor qw(sphere_to_triangle);`. For single precision, call `sphere_to_triangle_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p0` | array ref of 3 numbers | array of 3 lengths | First corner of the triangle (x, y, z). | Finite numbers. The centre of the ball must not be in the plane of the triangle. |
| `p1` | array ref of 3 numbers | array of 3 lengths | Second corner. | Finite numbers. |
| `p2` | array ref of 3 numbers | array of 3 lengths | Third corner. | Finite numbers. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(sphere_to_triangle sphere_to_triangle_f32);

printf "f64: %.6f\n", sphere_to_triangle([ 0, 0, 1 ], [ 1, 0, 1 ], [ 0, 1, 1 ]);
printf "f32: %.4f\n", sphere_to_triangle_f32([ 0, 0, 1 ], [ 1, 0, 1 ], [ 0, 1, 1 ]);
```

```text
f64: 0.027043
f32: 0.0270
```

- **Method:** It uses the closed form for a spherical triangle, from the triple product and the dot products of the corner vectors.

### `crossed_strings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** `Math::RiceMath::Viewfactor::crossed_strings($crossed, $uncrossed, $w1)`, or `crossed_strings($crossed, $uncrossed, $w1)` after `use Math::RiceMath::Viewfactor qw(crossed_strings);`. For single precision, call `crossed_strings_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `crossed` | number | length, one unit for all lengths | Sum of the lengths of the two crossed strings. | Finite and greater than 0. |
| `uncrossed` | number | length, one unit for all lengths | Sum of the lengths of the two uncrossed strings. | Finite and greater than 0. |
| `w1` | number | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number greater than 0. `Math::RiceMath::Viewfactor::Error::NoValue` when the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(crossed_strings crossed_strings_f32);

printf "f64: %.6f\n", crossed_strings(2.8284, 2, 1);
printf "f32: %.4f\n", crossed_strings_f32(2.8284, 2, 1);
```

```text
f64: 0.414200
f32: 0.4142
```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### `parallel_strips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** `Math::RiceMath::Viewfactor::parallel_strips($w, $h)`, or `parallel_strips($w, $h)` after `use Math::RiceMath::Viewfactor qw(parallel_strips);`. For single precision, call `parallel_strips_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w` | number | length, one unit for all lengths | Width of both strips. | Finite and greater than 0. |
| `h` | number | length, one unit for all lengths | Distance between the strips. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_strips parallel_strips_f32);

printf "f64: %.6f\n", parallel_strips(1, 1);
printf "f32: %.4f\n", parallel_strips_f32(1, 1);
```

```text
f64: 0.414214
f32: 0.4142
```

- **Method:** It uses the closed form for two equal, directly opposed strips.

### `strips_common_edge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** `Math::RiceMath::Viewfactor::strips_common_edge($w1, $w2, $angle)`, or `strips_common_edge($w1, $w2, $angle)` after `use Math::RiceMath::Viewfactor qw(strips_common_edge);`. For single precision, call `strips_common_edge_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w1` | number | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |
| `w2` | number | length, one unit for all lengths | Width of the second strip. | Finite and greater than 0. |
| `angle` | number | radian | Angle between the two strips. | Finite, greater than 0 and less than pi. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(strips_common_edge strips_common_edge_f32);

printf "f64: %.6f\n", strips_common_edge(1, 1, 1.5708);
printf "f32: %.4f\n", strips_common_edge_f32(1, 1, 1.5708);
```

```text
f64: 0.292892
f32: 0.2929
```

- **Method:** It uses the closed form for two strips with a common edge.

### `parallel_strips_offset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** `Math::RiceMath::Viewfactor::parallel_strips_offset($w1, $w2, $s, $h)`, or `parallel_strips_offset($w1, $w2, $s, $h)` after `use Math::RiceMath::Viewfactor qw(parallel_strips_offset);`. For single precision, call `parallel_strips_offset_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `w1` | number | length, one unit for all lengths | Width of the first strip. | Finite and greater than 0. |
| `w2` | number | length, one unit for all lengths | Width of the second strip. | Finite and greater than 0. |
| `s` | number | length, same unit as the other lengths | Sideways shift of the start of the second strip; it can be negative. | Finite number, any sign. |
| `h` | number | length, one unit for all lengths | Distance between the strips. | Finite and greater than 0. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_strips_offset parallel_strips_offset_f32);

printf "f64: %.6f\n", parallel_strips_offset(1, 1, 0.5, 1);
printf "f32: %.4f\n", parallel_strips_offset_f32(1, 1, 0.5, 1);
```

```text
f64: 0.342371
f32: 0.3424
```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### `parallel_cylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** `Math::RiceMath::Viewfactor::parallel_cylinders($r, $d)`, or `parallel_cylinders($r, $d)` after `use Math::RiceMath::Viewfactor qw(parallel_cylinders);`. For single precision, call `parallel_cylinders_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of both cylinders. | Finite and greater than 0. |
| `d` | number | length, one unit for all lengths | Distance between the two axes. | Finite and at least `2 r` (the pipes may touch, but not overlap). |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_cylinders parallel_cylinders_f32);

printf "f64: %.6f\n", parallel_cylinders(1, 3);
printf "f32: %.4f\n", parallel_cylinders_f32(1, 3);
```

```text
f64: 0.110696
f32: 0.1107
```

- **Method:** It uses the closed form for two equal cylinders.

### `concentric_cylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** `Math::RiceMath::Viewfactor::concentric_cylinders($r_inner, $r_outer)`, or `concentric_cylinders($r_inner, $r_outer)` after `use Math::RiceMath::Viewfactor qw(concentric_cylinders);`. For single precision, call `concentric_cylinders_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r_inner` | number | length, one unit for all lengths | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | number | length, one unit for all lengths | Radius of the outer cylinder. | Finite, greater than 0 and greater than `r_inner`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(concentric_cylinders concentric_cylinders_f32);

printf "f64: %.6f\n", concentric_cylinders(1, 2);
printf "f32: %.4f\n", concentric_cylinders_f32(1, 2);
```

```text
f64: 0.500000
f32: 0.5000
```

- **Method:** It is the ratio of the two radii.

### `plane_to_tube_row`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** `Math::RiceMath::Viewfactor::plane_to_tube_row($d, $s)`, or `plane_to_tube_row($d, $s)` after `use Math::RiceMath::Viewfactor qw(plane_to_tube_row);`. For single precision, call `plane_to_tube_row_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | number | length, one unit for all lengths | Outer diameter of one tube. | Finite and greater than 0. |
| `s` | number | length, one unit for all lengths | Distance between the centres of two next tubes (the pitch). | Finite and at least `d`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(plane_to_tube_row plane_to_tube_row_f32);

printf "f64: %.6f\n", plane_to_tube_row(1, 2);
printf "f32: %.4f\n", plane_to_tube_row_f32(1, 2);
```

```text
f64: 0.657573
f32: 0.6576
```

- **Method:** It uses the closed form for one pitch of a tube row.

### `strip_to_cylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** `Math::RiceMath::Viewfactor::strip_to_cylinder($r, $b1, $b2, $c)`, or `strip_to_cylinder($r, $b1, $b2, $c)` after `use Math::RiceMath::Viewfactor qw(strip_to_cylinder);`. For single precision, call `strip_to_cylinder_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | length, one unit for all lengths | Radius of the cylinder. | Finite and greater than 0. |
| `b1` | number | length, same unit as the other lengths | Start of the strip, measured on the plane from the foot of the pipe axis. | Finite number, any sign. |
| `b2` | number | length, same unit as the other lengths | End of the strip. | Finite and greater than `b1`. |
| `c` | number | length, one unit for all lengths | Distance from the pipe axis to the plane. | Finite and greater than `r`. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` (its `field` gives the first bad input) when an input is not a finite number or is outside the range above. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(strip_to_cylinder strip_to_cylinder_f32);

printf "f64: %.6f\n", strip_to_cylinder(1, 0, 1, 2);
printf "f32: %.4f\n", strip_to_cylinder_f32(1, 0, 1, 2);
```

```text
f64: 0.463648
f32: 0.4636
```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### `parallel_cylinders_unequal`

- **In plain words:** Two long parallel round rods have different radii. How much of the radiation that leaves the first rod lands on the second rod?
- **Call:** `Math::RiceMath::Viewfactor::parallel_cylinders_unequal($r1, $r2, $d)`, or `parallel_cylinders_unequal($r1, $r2, $d)` after `use Math::RiceMath::Viewfactor qw(parallel_cylinders_unequal);`. For single precision, call `parallel_cylinders_unequal_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1` | number | length | Radius of rod 1. | Finite and greater than 0. |
| `r2` | number | length | Radius of rod 2. | Finite and greater than 0. |
| `d` | number | length | Distance between the two centre lines. | Finite, greater than 0 and at least `r1 + r2`. The rods may touch. |

- **Result:** The view factor: a number from 0 to 1 with no unit. The call returns a plain Perl number.
- **Errors:** `Math::RiceMath::Viewfactor::Error::InvalidInput` when an input is not a finite number or is outside its range. `Math::RiceMath::Viewfactor::Error::NoValue` when the numbers are valid but the result is not a finite number. Catch it with `eval` and read `field` and `reason`. Correct the input that the error names.
- **Example:**

```perl
use Math::RiceMath::Viewfactor qw(parallel_cylinders_unequal parallel_cylinders_unequal_f32);

printf "f64: %.6f\n", parallel_cylinders_unequal(1, 2, 4);
printf "f32: %.4f\n", parallel_cylinders_unequal_f32(1, 2, 4);
```

```text
f64: 0.169384
f32: 0.1694
```

- **Method:** It uses a closed form for two cylinders of different radius.

### Cones and frusta

Views from the inside of a closed cone or conical frustum. The half angle is in radians, above 0 and below pi/2; the radii and height are above 0 in one length unit. These functions need a C library newer than v0.1.2; with an older one they throw `Math::RiceMath::Viewfactor::Error::LibraryNotFound`.

- `cone_lateral_to_base` / `cone_lateral_to_base_f32` `($half_angle)`: From the side wall of a closed cone to its base disk.
- `cone_lateral_to_lateral` / `cone_lateral_to_lateral_f32` `($half_angle)`: From the side wall of a closed cone to itself.
- `frustum_end_to_lateral` / `frustum_end_to_lateral_f32` `($r_end, $r_other, $h)`: From one end disk of a closed frustum to its side wall.
- `frustum_lateral_to_end` / `frustum_lateral_to_end_f32` `($r_end, $r_other, $h)`: From the side wall of a closed frustum to one end disk.
- `frustum_lateral_to_lateral` / `frustum_lateral_to_lateral_f32` `($r1, $r2, $h)`: From the side wall of a closed frustum to itself.

## Numbers with an uncertainty

Plain calls do not change: the same arguments, the same return type, the same result bits and the same errors. Use this section only when you measured an input and want its uncertainty in the result.

To change a plain call into an uncertain call, replace a number with a record `{ value => ..., std_dev => ... }`. Give one record for each measured number, in the order of the plain call. A plain number in the same call counts as exact.

```perl
use Math::RiceMath::Viewfactor qw(cylinder_end_to_end);

# Plain call: a number.
my $f = cylinder_end_to_end( 1, 2 );

# Uncertain call: the same call, with a record for each measured number.
my $r = cylinder_end_to_end( { value => 1, std_dev => 0.01 }, { value => 2, std_dev => 0.02 } );
printf "%.6f +/- %.6f\n", $r->{value}, $r->{std_dev};
```

The result is a hash reference with `value` (the bits of the plain result), `std_dev`, `gradient` (the partial derivatives, one for each input in the order of the plain call; a rectangle gives `x0 x1 y0 y1`) and `unavailable` (output name to reason). The inputs count as independent. If they are not, use the gradient: the variance is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, where `g` is the gradient, `u` the standard deviations and `r` your correlation matrix. For two inputs: `sqrt( ($g->[0]*$u0)**2 + ($g->[1]*$u1)**2 + 2*$rho*$g->[0]*$g->[1]*$u0*$u1 )`.

A `std_dev` that is negative, infinite or NaN dies with an error that names `std_dev`. A nominal value outside the range dies as in the plain call. A call that is within 2 standard deviations of a limit gives the full result and calls `carp` with a message that contains `near_limit` and the name of the input. A point near a jump of the formula makes the output unavailable; every function has one output, so the call dies with the reason. An `Uncertain` object of the RiceMath uncertain library dies with an error, because its correlations would be lost. The function `perpendicular_rectangles_offset` has no uncertain form yet in the C library.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

### polygon_view_factor

`polygon_view_factor` and `polygon_view_factor_f32` take two array references
of packed `x, y, z` coordinates, a scratch array reference, two relative tolerances,
and the maximum depth and accepted intervals per edge. Use one length unit.
The scratch array needs at least `@a + @b + 6` numbers and is changed in place.
The result is an array reference containing `f_ab`, `f_ba`, `area_a`, `area_b`,
`error_estimate`, with areas in squared length units. Complete triples are required.
The normal error classes report invalid geometry, controls and scratch size.
The functions require native polygon entry points.


## Errors

A call that fails throws an exception. Catch it with `eval`, save `$@` at once, and use `->isa` to find the kind:

- `Math::RiceMath::Viewfactor::Error::InvalidInput`: an input is outside its range.
- `Math::RiceMath::Viewfactor::Error::NoValue`: each input is valid, but the inputs together give no number (for example a sum of view factors above 1, or an overflow).
- `Math::RiceMath::Viewfactor::Error::NullPointer`, `Math::RiceMath::Viewfactor::Error::Panic` and `Math::RiceMath::Viewfactor::Error::UnknownError`: faults of the C library. They should not occur with valid use.
- `Math::RiceMath::Viewfactor::Error::LibraryNotFound`: the loader did not find the C library. It gives a text and no C fields.

A C error has these accessors: `status`, `kind`, `kind_name`, `position`, `field` and `reason`. `position` is the position of the C argument, counted from 0, or `undef`. `field` is the name of the input. The accessors `expected`, `found`, `index`, `expected_value` and `found_value` give `undef` when the C library gives no such detail. An exception turns into a readable text when you print it.

Checks on the Perl side (the number of arguments, array references, the length of a point, whole numbers) throw plain text before the C library runs. If you catch one kind, pass on every other exception.

## Number types

- Each number that you give is a Perl number. The `f64` functions calculate in `double`. The `_f32` functions round the inputs to `float`, calculate in `float` and return a Perl number.
- Whole numbers (`n`, `shields`) must be integers from 0 up to 4,294,967,295. The value `n` must be 1 or more.
- Lengths and areas must be positive, unless the section of the function says that 0 is allowed. Signed coordinates and offsets are allowed.
- The radius of a hole (`r_inner`) must be below `r_outer`. The value 0 is allowed for rings.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json) covers the functions of the Rust core that have reference rows, not all functions. The 26 functions of the first release have 1,063 reference rows for each precision: 765 values and 298 error cases; the later functions have their own rows in the report. The reference values are closed forms that the Python library mpmath calculates with 70 digits. A result passes when `|y - o| <= 16 * eps * scale`, where `y` is the result, `o` is the reference value and `eps` is the size of one step of the number type. The `scale` term accounts for cancellation, so the bound is not a relative error for all inputs. The Perl module adds no arithmetic: the results have the same bits as the C library and the Rust core.

## Release notes

- Perl install command: `cpanm Math::RiceMath::Viewfactor`. If the registry does not have this version, build it from the source using the steps above.
- `Math::RiceMath::Viewfactor` gives all 45 functions for `f64` and `f32`. It calls the Rust core through the C library.
- The Rust crate `ricemath-viewfactor` is on crates.io. The Perl module follows its functions.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

## Technical notes

These notes are for people who work on the binding.

### Status

`Math::RiceMath::Viewfactor` version 0.1.2 is in `perl/`. Install with `cpanm Math::RiceMath::Viewfactor`. If the registry does not have this version, build and use a local checkout;
the distribution tarball contains Perl sources and requires a separately built C library.

### Why this route

FFI::Platypus calls the shared [C library](c-api.md) from Perl. The binding contains
no view-factor formulas: calculations run in the Rust core through the C interface.
FFI::Platypus 2.00 or newer is the only runtime dependency outside the Perl core.
The tests use Test2::V0. Each call has its own error-detail record.

### Lint and tests

Run the full repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

Its Perl steps compile each `.pm`, `.t`, `.pl` and `Makefile.PL` with
`perl -Iperl/lib -c`, check module POD with `podchecker -warnings -warnings`, run
`perlcritic --profile perl/.perlcriticrc` at severity 3, and compare
`perltidy --profile=perl/.perltidyrc -st` output with each original file.
A lint exception must name a specific policy and a reason:
`## no critic (Policy::Name) -- reason`.

The prove step runs `prove -I perl/lib -r perl/t` after building the release C
library and generating native Rust results. It sets `RICEMATH_VIEWFACTOR_LIB`
and `RICEMATH_VIEWFACTOR_RESULTS` for fixture replay. The gate reports a skip
when an optional tool or the Perl test dependencies are unavailable.

`perl/t/20-docs.t` checks the API export names, exact example source, exit status,
and each output line below. `perl/t/21-dist.t` copies the distribution to a
system temporary directory, runs `perl Makefile.PL`, `make distcheck` and
`make dist`, and checks the tarball includes the example. Its temporary files
are cleaned up; it skips with a reason if `make` is missing. This packaging
check creates no build products inside the checkout and uploads nothing.

To run only these checks after building the C library:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
