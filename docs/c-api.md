# ricemath-viewfactor, for C

## Units, domains and method basis

Every mapped view-factor function uses its Rust mathematical contract: all lengths
in one call use one unit, areas use its square, and 2D areas mean cross-section
lengths per unit axial length. Angles are radians; view factors, exchange factors
and emissivities are dimensionless. `gray_enclosure_heat_flows` takes emissive
power per area and returns outward heat flow in that unit times the area unit.

The [public-item audit](sverif/report.md) records each of the original 45 functions'
geometry constraints and spec/test mapping. Finite-input and argument-order rules
apply to both precisions. Invalid inputs and arithmetic failures follow this
binding's error representation described below. Exact geometric forms have no
empirical validity interval. Methods use local derivations and spec provenance;
original sources marked unread remain unread. Names, records, statuses, counts,
indices, addresses and version strings are unitless API contracts. `Rect`
coordinates use the call's length unit and require finite ordered bounds.

The 45-function audit is historical. Later cone/frustum and polygon exports,
number forms, uncertainty and batch APIs are additions where listed in this guide
and its declarations. Installation examples describe interfaces, not evidence
of publication or upstream numerical verification.


**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-viewfactor/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-viewfactor/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-viewfactor/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-viewfactor/blob/main/vb/README.md)

When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

**Words to know:**

- **Radiation:** Heat that travels as light does, with no air or contact needed. A hot oven wall warms a pot this way.
- **Surface:** One part of the boundary of a space, such as a wall, a plate or a pipe.
- **View factor:** The share of the radiation that leaves one surface and lands straight on another surface. It is a number from 0 to 1. Other names are configuration factor and shape factor.
- **Enclosure:** A closed space whose walls all see each other. The view factors from one wall to all walls add up to 1.
- **Summation rule:** The rule that all view factors from one surface of an enclosure add up to 1.
- **Reciprocity:** The rule that links the two directions between two surfaces: area 1 times F12 equals area 2 times F21.
- **Differential element:** A very small flat patch of a surface, so small that you can treat it as a point.
- **Coaxial:** Having the same centre line (axis).
- **Disk:** A flat round plate.
- **Annulus:** A flat ring: a disk with a round hole in the middle.
- **Cylinder:** A round tube or can. A closed cylinder has a flat end at each side.
- **Concentric:** Having the same centre.
- **Strip:** A flat surface that is very long in one direction, so its ends do not matter.
- **2D (two-dimensional):** A shape that has the same cross-section along its whole length, so you can draw it as a flat picture.
- **Crossed strings:** A method of Hottel. You stretch strings between the ends of two strips and use their lengths to find the view factor.
- **Pitch:** The distance between the centres of two next tubes in a row.
- **Radian:** A unit of angle. A half turn is about 3.14159 radian (pi).
- **Closed form:** A formula that gives the answer in one step, with no repeat loop.

`capi/` is a thin C layer over the Rust library. Its original verification scope has 45 functions for `double` and for `float`;
cone/frustum and polygon functions are later additions. It allocates no memory and keeps no state. The header also works in C++.

## Install

To build it from a checkout:

```sh
cargo build --release -p ricemath-viewfactor-capi
```

- Needs a Rust toolchain (1.85 or later) and a C99 compiler. It is built and tested on Linux.
- The build gives `target/release/libricemath_viewfactor_capi.a` (static) and `target/release/libricemath_viewfactor_capi.so` (shared, on Linux).
- The header is `capi/include/ricemath_viewfactor.h`. It has `extern "C"` guards, so a C++ program can include it too.

Include line:

```c
#include "ricemath_viewfactor.h"
```

Link a program `prog.c` with the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_viewfactor_capi.a -lm -o prog
```

Or with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_viewfactor_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Prebuilt archives

Get release archives from <https://github.com/ricemath/ricemath-viewfactor/releases>.
Tags `v<version>` and `c-v<version>` build the C archives.
A manual workflow run builds archives for inspection only.

The shared library names itself by its file name (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program finds it through an rpath or a standard folder, not through the build folder.

The archive name is `ricemath-viewfactor-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-viewfactor-capi-<version>-<target>.zip`.

| Archive | Target | System | Processor |
| --- | --- | --- | --- |
| `ricemath-viewfactor-capi-<version>-x86_64-unknown-linux-gnu` (normal, recommended) | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | any x86-64 |
| `ricemath-viewfactor-capi-<version>-aarch64-unknown-linux-gnu` | `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | any ARM64 |
| `ricemath-viewfactor-capi-<version>-x86_64-apple-darwin` | `x86_64-apple-darwin` | macOS, Intel | any x86-64 |
| `ricemath-viewfactor-capi-<version>-aarch64-apple-darwin` | `aarch64-apple-darwin` | macOS, Apple silicon | any Apple silicon |
| `ricemath-viewfactor-capi-<version>-x86_64-pc-windows-msvc` | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | any x86-64 |
| `ricemath-viewfactor-capi-<version>-aarch64-pc-windows-msvc` | `aarch64-pc-windows-msvc` | Windows on ARM64, MSVC | any ARM64 |
| `ricemath-viewfactor-capi-<version>-<target>-x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Linux or Windows, x86-64 | level x86-64-v3 |
| `ricemath-viewfactor-capi-<version>-<target>-x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Linux or Windows, x86-64 | level x86-64-v4 |

Use the normal archive of your target unless you need a fixed processor level.
The archives with `x86-64-v3` or `x86-64-v4` in the name are built for that level.
They use no fused multiply-add, so a result has the same bits as in the normal archive.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`.
The end of the output lists the levels, such as `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.
Do not use a level archive on a processor that does not list that level.
A release text can say that a level archive was built and not run; the build machine had no processor of that level.

Each archive has one folder with the same base name.
The folder contains `include/ricemath_viewfactor.h`, the shared and static libraries
in `lib/`, and `LICENSE-MIT`, `LICENSE-APACHE`, and `NOTICE`.
The Windows archive also contains the DLL import library.
Use the libraries for your target system.
The Linux libraries need glibc from Ubuntu 24.04 or a compatible system.

Download `SHA256SUMS.txt` and all the archives to one folder.
Run this command in that folder before you extract an archive:

```sh
sha256sum -c SHA256SUMS.txt
```

Each archive must show `OK`.
On macOS, use `shasum -a 256 -c SHA256SUMS.txt` if `sha256sum` is not installed.
On Windows, run the command in a shell that has `sha256sum`, such as Git Bash.
The checksums detect file changes during download.

## Quick start

### Get a result

```c
#include <stdio.h>
#include "ricemath_viewfactor.h"

int main(void) {
  double out;
  int32_t status = rm_viewfactor_parallel_rectangles(1.0, 2.0, 3.0, &out, NULL);
  printf("status %d, result %.15g\n", (int)status, out);
  return status;
}
```

Printed:

```text
status 0, result 0.0603313853699537
```

### Show an error

The call below gives an inner radius that is larger than the outer radius. The detail struct tells which argument is wrong.

```c
#include <stdio.h>
#include "ricemath_viewfactor.h"

int main(void) {
  double out = 0.0;
  rm_viewfactor_error_detail detail;
  int32_t status = rm_viewfactor_concentric_spheres(2.0, 1.0, &out, &detail);
  if (status != RM_VIEWFACTOR_OK) {
    printf("status %d kind %s position %d field %s\n", (int)status,
           rm_viewfactor_error_kind_name(status), (int)(status / 256 - 1), detail.field);
    printf("reason: %s\n", detail.reason);
  }
  return 0;
}
```

Printed:

```text
status 513 kind invalid_input position 1 field r_outer
reason: must be greater than r_inner
```

## Functions

For a function named `function` in the table, the C name is `rm_viewfactor_function` for `double` and `rm_viewfactor_function_f32` for `float`.
The arguments are the arguments of the table, then `out` (one result), then `detail` (error detail, may be NULL).
The function returns an `int32_t` status. A slice of numbers is a pointer and a `size_t` count.
The example of each function is the body of `main`. The page test adds the includes, runs each example and compares its output with the block that follows it.


| Function | Question it answers |
| --- | --- |
| [`reciprocity`](#reciprocity) | You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas. |
| [`parallel_rectangles`](#parallel_rectangles) | How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? |
| [`perpendicular_rectangles`](#perpendicular_rectangles) | How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? |
| [`coaxial_disks`](#coaxial_disks) | How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? |
| [`disk_to_coaxial_annulus`](#disk_to_coaxial_annulus) | How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? |
| [`cylinder_end_to_end`](#cylinder_end_to_end) | How much of the radiation that leaves one flat end of a can lands on the other flat end? |
| [`cylinder_end_to_side`](#cylinder_end_to_side) | How much of the radiation that leaves one flat end of a can lands on the curved side wall? |
| [`cylinder_side_to_end`](#cylinder_side_to_end) | How much of the radiation that leaves the curved side wall lands on one flat end? |
| [`cylinder_side_to_self`](#cylinder_side_to_self) | How much of the radiation that leaves the curved side wall lands on the side wall itself? |
| [`sphere_to_coaxial_disk`](#sphere_to_coaxial_disk) | How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? |
| [`sphere_to_rectangle_corner`](#sphere_to_rectangle_corner) | How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? |
| [`concentric_spheres`](#concentric_spheres) | How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? |
| [`crossed_strings`](#crossed_strings) | How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? |
| [`parallel_strips`](#parallel_strips) | How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? |
| [`strips_common_edge`](#strips_common_edge) | How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? |
| [`parallel_strips_offset`](#parallel_strips_offset) | How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? |
| [`parallel_cylinders`](#parallel_cylinders) | How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? |
| [`concentric_cylinders`](#concentric_cylinders) | How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? |
| [`plane_to_tube_row`](#plane_to_tube_row) | How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? |
| [`strip_to_cylinder`](#strip_to_cylinder) | How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? |
| [`element_to_parallel_rectangle`](#element_to_parallel_rectangle) | How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? |
| [`element_to_perpendicular_rectangle`](#element_to_perpendicular_rectangle) | How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? |
| [`element_to_coaxial_disk`](#element_to_coaxial_disk) | How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? |
| [`element_to_sphere`](#element_to_sphere) | How much of the radiation that leaves a small patch lands on a ball in front of it? |
| [`parallel_rectangles_offset`](#parallel_rectangles_offset) | How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? |
| [`summation_remainder`](#summation_remainder) | You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left. |
| [`coaxial_cylinders_outer_to_inner`](#coaxial_cylinders_outer_to_inner) | How much of the radiation that leaves the inside wall of the outer tube lands on the inner tube? |
| [`coaxial_cylinders_inner_to_outer`](#coaxial_cylinders_inner_to_outer) | How much of the radiation that leaves the inner tube lands on the inside wall of the outer tube? |
| [`coaxial_cylinders_outer_to_self`](#coaxial_cylinders_outer_to_self) | How much of the radiation that leaves the inside wall of the outer tube lands on the same wall? |
| [`coaxial_cylinders_outer_to_end`](#coaxial_cylinders_outer_to_end) | How much of the radiation that leaves the inside wall of the outer tube lands on one flat ring at an end? |
| [`annulus_to_coaxial_disk`](#annulus_to_coaxial_disk) | How much of the radiation that leaves a flat ring lands on a round plate on the same axis? |
| [`annulus_to_coaxial_annulus`](#annulus_to_coaxial_annulus) | How much of the radiation that leaves one flat ring lands on a second flat ring on the same axis? |
| [`element_to_parallel_rectangle_offset`](#element_to_parallel_rectangle_offset) | How much of the radiation that leaves a tiny patch lands on a parallel rectangle that is not over the patch? |
| [`element_to_perpendicular_rectangle_offset`](#element_to_perpendicular_rectangle_offset) | How much of the radiation that leaves a tiny patch lands on a rectangle in a plane at a right angle, when the rectangle is not at the foot of the patch? |
| [`element_to_parallel_disk_offset`](#element_to_parallel_disk_offset) | How much of the radiation that leaves a tiny patch lands on a parallel disk whose axis is not through the patch? |
| [`element_to_parallel_annulus_offset`](#element_to_parallel_annulus_offset) | How much of the radiation that leaves a tiny patch lands on a parallel flat ring whose axis is not through the patch? |
| [`perpendicular_rectangles_offset`](#perpendicular_rectangles_offset) | How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle, when the sides are parallel but not aligned? |
| [`two_surface_exchange`](#two_surface_exchange) | What share of the black-body heat flow is exchanged between two gray surfaces that see only each other? |
| [`reradiating_exchange`](#reradiating_exchange) | What share of the black-body heat flow is exchanged between two gray surfaces when a third surface re-emits all the heat it gets? |
| [`sphere_to_parallel_rectangle_offset`](#sphere_to_parallel_rectangle_offset) | How much of the radiation that leaves a ball lands on a parallel rectangle that is not under the ball? |
| [`sphere_to_coaxial_annulus`](#sphere_to_coaxial_annulus) | How much of the radiation that leaves a ball lands on a flat ring on the same axis? |
| [`parallel_cylinders_unequal`](#parallel_cylinders_unequal) | How much of the radiation that leaves one long round rod lands on a second parallel rod that has another radius? |
| [`shielded_plates_exchange`](#shielded_plates_exchange) | What share of the black-body heat flow gets through two big parallel plates that have thin gray shields between them? |
| [`sphere_to_triangle`](#sphere_to_triangle) | How much of the radiation that leaves a ball lands on a flat triangle? |
| [`gray_enclosure_heat_flows`](#gray_enclosure_heat_flows) | What is the net heat flow out of each surface of a closed space whose walls are gray, when you know the view factors, the areas, the emissivities and the black-body emissive powers? |


### `reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** Single precision: `rm_viewfactor_reciprocity_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_reciprocity(double f12, double a1, double a2, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `f12` | `double` | no unit | View factor from surface 1 to surface 2. | Finite number from 0 to 1. |
| `a1` | `double` | area, any unit; same unit as `a2` | Area of surface 1. | Finite and greater than 0. |
| `a2` | `double` | area | Area of surface 2. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor from surface 2 to surface 1: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is greater than 1, because the three inputs do not fit one real shape. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_reciprocity(0.2, 1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.1
```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.


### `parallel_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** Single precision: `rm_viewfactor_parallel_rectangles_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_rectangles(double a, double b, double c, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `a` | `double` | length (one unit for all) | First side of both rectangles. | Finite and greater than 0. |
| `b` | `double` | length (one unit for all) | Second side of both rectangles. | Finite and greater than 0. |
| `c` | `double` | length (one unit for all) | Distance between the two rectangles. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_parallel_rectangles(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0603313853699537
```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.


### `perpendicular_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** Single precision: `rm_viewfactor_perpendicular_rectangles_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_perpendicular_rectangles(double w, double h, double l, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `w` | `double` | length (one unit for all) | Width of the first rectangle, across the shared edge. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Height of the second rectangle, away from the shared edge. | Finite and greater than 0. |
| `l` | `double` | length (one unit for all) | Length of the shared edge. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_perpendicular_rectangles(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.31899670147905
```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.


### `coaxial_disks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** Single precision: `rm_viewfactor_coaxial_disks_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_coaxial_disks(double r1, double r2, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1` | `double` | length (one unit for all) | Radius of the first disk. | Finite and greater than 0. |
| `r2` | `double` | length (one unit for all) | Radius of the second disk. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance between the two disks. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_coaxial_disks(1.0, 1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.381966011250105
```

- **Method:** It uses the closed form for two coaxial disks.


### `disk_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** Single precision: `rm_viewfactor_disk_to_coaxial_annulus_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_disk_to_coaxial_annulus(double r1, double r_inner, double r_outer, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1` | `double` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `r_inner` | `double` | length, same unit | Inner radius of the ring. | Finite and at least 0. |
| `r_outer` | `double` | length (one unit for all) | Outer radius of the ring. | Finite, greater than 0 and greater than `r_inner`. |
| `h` | `double` | length (one unit for all) | Distance between the disk and the ring. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_disk_to_coaxial_annulus(1.0, 0.5, 1.5, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.276846320400016
```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.


### `cylinder_end_to_end`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** Single precision: `rm_viewfactor_cylinder_end_to_end_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_cylinder_end_to_end(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_cylinder_end_to_end(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.17157287525381
```

- **Method:** It uses the closed form for two coaxial disks of the same radius.


### `cylinder_end_to_side`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** Single precision: `rm_viewfactor_cylinder_end_to_side_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_cylinder_end_to_side(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_cylinder_end_to_side(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.82842712474619
```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.


### `cylinder_side_to_end`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** Single precision: `rm_viewfactor_cylinder_side_to_end_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_cylinder_side_to_end(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_cylinder_side_to_end(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.207106781186548
```

- **Method:** It uses reciprocity with the area of the side and the area of the end.


### `cylinder_side_to_self`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** Single precision: `rm_viewfactor_cylinder_side_to_self_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_cylinder_side_to_self(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Height of the cylinder (distance between the two end disks). | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_cylinder_side_to_self(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.585786437626905
```

- **Method:** It uses the summation rule: the side sees itself and the two ends.


### `sphere_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** Single precision: `rm_viewfactor_sphere_to_coaxial_disk_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_sphere_to_coaxial_disk(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance from the centre of the sphere to the plane of the disk. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_sphere_to_coaxial_disk(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0527864045000421
```

- **Method:** It uses the closed form for a sphere and a coaxial disk.


### `sphere_to_rectangle_corner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** Single precision: `rm_viewfactor_sphere_to_rectangle_corner_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_sphere_to_rectangle_corner(double a, double b, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `a` | `double` | length (one unit for all) | First side of the rectangle. | Finite and greater than 0. |
| `b` | `double` | length (one unit for all) | Second side of the rectangle. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance from the centre of the sphere to the plane of the rectangle. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_sphere_to_rectangle_corner(1.0, 1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0416666666666667
```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.


### `concentric_spheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** Single precision: `rm_viewfactor_concentric_spheres_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_concentric_spheres(double r_inner, double r_outer, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner sphere. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer sphere. | Finite, greater than 0 and greater than `r_inner`. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. It is the share of the outer sphere that the inner sphere takes. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_concentric_spheres(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.25
```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.


### `crossed_strings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** Single precision: `rm_viewfactor_crossed_strings_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_crossed_strings(double crossed, double uncrossed, double w1, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `crossed` | `double` | length (one unit for all) | Sum of the lengths of the two crossed strings. | Finite and greater than 0. |
| `uncrossed` | `double` | length (one unit for all) | Sum of the lengths of the two uncrossed strings. | Finite and greater than 0. |
| `w1` | `double` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is outside the range 0 to 1 (the lengths do not fit one real shape), or is not finite. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_crossed_strings(5.0, 3.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.5
```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.


### `parallel_strips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** Single precision: `rm_viewfactor_parallel_strips_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_strips(double w, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `w` | `double` | length (one unit for all) | Width of both strips. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance between the strips. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_parallel_strips(1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.414213562373095
```

- **Method:** It uses the closed form for two equal, directly opposed strips.


### `strips_common_edge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** Single precision: `rm_viewfactor_strips_common_edge_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_strips_common_edge(double w1, double w2, double angle, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `w1` | `double` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |
| `w2` | `double` | length (one unit for all) | Width of the second strip. | Finite and greater than 0. |
| `angle` | `double` | radian | Angle between the two strips. | Finite, greater than 0 and less than pi. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_strips_common_edge(1.0, 1.0, 1.5707963267948966, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.292893218813453
```

- **Method:** It uses the closed form for two strips with a common edge.


### `parallel_strips_offset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** Single precision: `rm_viewfactor_parallel_strips_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_strips_offset(double w1, double w2, double s, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `w1` | `double` | length (one unit for all) | Width of the first strip. | Finite and greater than 0. |
| `w2` | `double` | length (one unit for all) | Width of the second strip. | Finite and greater than 0. |
| `s` | `double` | length, same unit as the other lengths | Sideways shift of the start of the second strip; it can be negative. | Finite number, any sign. |
| `h` | `double` | length (one unit for all) | Distance between the strips. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_parallel_strips_offset(1.0, 1.0, 0.5, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.34237082449105
```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.


### `parallel_cylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** Single precision: `rm_viewfactor_parallel_cylinders_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_cylinders(double r, double d, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of both cylinders. | Finite and greater than 0. |
| `d` | `double` | length (one unit for all) | Distance between the two axes. | Finite and at least `2 r` (the pipes may touch, but not overlap). |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_parallel_cylinders(1.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.110695969631673
```

- **Method:** It uses the closed form for two equal cylinders.


### `concentric_cylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** Single precision: `rm_viewfactor_concentric_cylinders_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_concentric_cylinders(double r_inner, double r_outer, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer cylinder. | Finite, greater than 0 and greater than `r_inner`. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_concentric_cylinders(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.5
```

- **Method:** It is the ratio of the two radii.


### `plane_to_tube_row`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** Single precision: `rm_viewfactor_plane_to_tube_row_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_plane_to_tube_row(double d, double s, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `d` | `double` | length (one unit for all) | Outer diameter of one tube. | Finite and greater than 0. |
| `s` | `double` | length (one unit for all) | Distance between the centres of two next tubes (the pitch). | Finite and at least `d`. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_plane_to_tube_row(1.0, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.65757337181386
```

- **Method:** It uses the closed form for one pitch of a tube row.


### `strip_to_cylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** Single precision: `rm_viewfactor_strip_to_cylinder_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_strip_to_cylinder(double r, double b1, double b2, double c, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the cylinder. | Finite and greater than 0. |
| `b1` | `double` | length, same unit as the other lengths | Start of the strip, measured on the plane from the foot of the pipe axis. | Finite number, any sign. |
| `b2` | `double` | length, same unit as the other lengths | End of the strip. | Finite and greater than `b1`. |
| `c` | `double` | length (one unit for all) | Distance from the pipe axis to the plane. | Finite and greater than `r`. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_strip_to_cylinder(1.0, -1.0, 1.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.321750554396642
```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.


### `element_to_parallel_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** Single precision: `rm_viewfactor_element_to_parallel_rectangle_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_parallel_rectangle(double a, double b, double c, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `a` | `double` | length (one unit for all) | First side of the rectangle. | Finite and greater than 0. |
| `b` | `double` | length (one unit for all) | Second side of the rectangle. | Finite and greater than 0. |
| `c` | `double` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_parallel_rectangle(1.0, 2.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.167375009914384
```

- **Method:** It uses the closed form for a small element and a parallel rectangle.


### `element_to_perpendicular_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** Single precision: `rm_viewfactor_element_to_perpendicular_rectangle_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_perpendicular_rectangle(double a, double b, double c, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `a` | `double` | length (one unit for all) | Length of the rectangle side that lies in the plane of the patch. | Finite and greater than 0. |
| `b` | `double` | length (one unit for all) | Height of the rectangle, away from the plane of the patch. | Finite and greater than 0. |
| `c` | `double` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_perpendicular_rectangle(1.0, 2.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0950679411924033
```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.


### `element_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** Single precision: `rm_viewfactor_element_to_coaxial_disk_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_coaxial_disk(double r, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance from the patch to the disk. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_coaxial_disk(1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.5
```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.


### `element_to_sphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** Single precision: `rm_viewfactor_element_to_sphere_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_sphere(double r, double d, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the sphere. | Finite and greater than 0. |
| `d` | `double` | length (one unit for all) | Distance from the patch to the centre of the sphere. | Finite and greater than |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_sphere(1.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.111111111111111
```

- **Method:** It uses the closed form: the square of the ratio r over d.


### `parallel_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** Single precision: `rm_viewfactor_parallel_rectangles_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_rectangles_offset(const rm_viewfactor_rect *r1, const rm_viewfactor_rect *r2, double z, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1` | `const rm_viewfactor_rect` | `Rect`, lengths in one unit | First rectangle, given by the corners `x0`, `x1`, `y0`, `y1`. | Not NULL. All four are finite, with `x0 < x1` and `y0 < y1`. The caller owns the memory; the library only reads it during the call. |
| `r2` | `const rm_viewfactor_rect` | `Rect` | Second rectangle, with the same rules as `r1`. | Not NULL. It lies in a plane parallel to the first. The caller owns the memory; the library only reads it during the call. |
| `z` | `double` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` or another required pointer is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
rm_viewfactor_rect r1 = {0.0, 1.0, 0.0, 1.0};
rm_viewfactor_rect r2 = {1.0, 2.0, 0.0, 1.0};
double out;
int32_t status = rm_viewfactor_parallel_rectangles_offset(&r1, &r2, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0860504891523272
```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.


### `summation_remainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** Single precision: `rm_viewfactor_summation_remainder_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_summation_remainder(const double *known, size_t known_len, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `known` | `const double` | list of numbers, no unit | View factors from one surface to the other surfaces, one for each surface that you know. | Each is finite and from 0 to 1. The list can be empty. |
| `known_len` | `size_t` | count | Number of values in `known`. | Must be the real number of values. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor that is left: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the sum is clearly greater than 1. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` or another required pointer is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double known[] = {0.2, 0.3};
double out;
int32_t status = rm_viewfactor_summation_remainder(known, 2, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.5
```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.


### `coaxial_cylinders_outer_to_inner`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on the inner tube? Use it for two tubes that share one axis and have the same length.
- **Call:** Single precision: `rm_viewfactor_coaxial_cylinders_outer_to_inner_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_coaxial_cylinders_outer_to_inner(double r_inner, double r_outer, double l, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `double` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_coaxial_cylinders_outer_to_inner(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.385759490506001
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the reciprocity and summation rules.


### `coaxial_cylinders_inner_to_outer`

- **In plain words:** How much of the radiation that leaves the inner tube lands on the inside wall of the outer tube? Use it for two tubes that share one axis and have the same length.
- **Call:** Single precision: `rm_viewfactor_coaxial_cylinders_inner_to_outer_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_coaxial_cylinders_inner_to_outer(double r_inner, double r_outer, double l, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `double` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_coaxial_cylinders_inner_to_outer(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.771518981012001
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the reciprocity rule.


### `coaxial_cylinders_outer_to_self`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on the same wall? Use it to find how much the outer wall sees of itself.
- **Call:** Single precision: `rm_viewfactor_coaxial_cylinders_outer_to_self_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_coaxial_cylinders_outer_to_self(double r_inner, double r_outer, double l, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `double` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_coaxial_cylinders_outer_to_self(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.288183992933566
```

- **Method:** It uses the closed form for equal-length coaxial cylinders, with the summation rule.


### `coaxial_cylinders_outer_to_end`

- **In plain words:** How much of the radiation that leaves the inside wall of the outer tube lands on one flat ring at an end? Use it to find the loss through one end of a tube pair.
- **Call:** Single precision: `rm_viewfactor_coaxial_cylinders_outer_to_end_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_coaxial_cylinders_outer_to_end(double r_inner, double r_outer, double l, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Radius of the inner cylinder. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Radius of the outer cylinder. | Finite and greater than r_inner. |
| `l` | `double` | length (one unit for all) | Length of both cylinders. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_coaxial_cylinders_outer_to_end(1.0, 2.0, 3.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.163028258280217
```

- **Method:** It uses the summation rule: what does not reach the inner tube or the outer wall goes to the two ends, half to each.


### `annulus_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate on the same axis? Use it for a ring heater that faces a disk.
- **Call:** Single precision: `rm_viewfactor_annulus_to_coaxial_disk_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_annulus_to_coaxial_disk(double r_inner, double r_outer, double r2, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Inner radius of the ring (the source). | Finite and 0 or more. |
| `r_outer` | `double` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `r2` | `double` | length (one unit for all) | Radius of the disk (the target). | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_annulus_to_coaxial_disk(0.5, 1.0, 1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.352997639716565
```

- **Method:** It takes the weighted difference of the view factors of two disks to the target disk.


### `annulus_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring on the same axis? Use it for two ring-shaped surfaces that face each other.
- **Call:** Single precision: `rm_viewfactor_annulus_to_coaxial_annulus_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_annulus_to_coaxial_annulus(double r1_inner, double r1_outer, double r2_inner, double r2_outer, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1_inner` | `double` | length (one unit for all) | Inner radius of the first ring (the source). | Finite and 0 or more. |
| `r1_outer` | `double` | length (one unit for all) | Outer radius of the first ring. | Finite and greater than r1_inner. |
| `r2_inner` | `double` | length (one unit for all) | Inner radius of the second ring (the target). | Finite and 0 or more. |
| `r2_outer` | `double` | length (one unit for all) | Outer radius of the second ring. | Finite and greater than r2_inner. |
| `h` | `double` | length (one unit for all) | Distance between the two planes. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_annulus_to_coaxial_annulus(0.5, 1.0, 0.5, 1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.253898222850927
```

- **Method:** It takes the weighted difference of the view factors of disks to the target ring.


### `element_to_parallel_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel rectangle that is not over the patch? Use it for a sensor that looks at a plate placed to one side.
- **Call:** Single precision: `rm_viewfactor_element_to_parallel_rectangle_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_parallel_rectangle_offset(double x0, double x1, double y0, double y1, double c, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `x0` | `double` | length (one unit for all) | Lower x bound of the rectangle. | Finite; less than x1. |
| `x1` | `double` | length (one unit for all) | Upper x bound of the rectangle. | Finite. |
| `y0` | `double` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `double` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `c` | `double` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_parallel_rectangle_offset(0.0, 1.0, 0.0,
                                                                    1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.138531605994893
```

- **Method:** It adds and subtracts the corner form of the parallel rectangle at the four corners.


### `element_to_perpendicular_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a rectangle in a plane at a right angle, when the rectangle is not at the foot of the patch? Use it for a wall that stands to one side of a small surface.
- **Call:** Single precision: `rm_viewfactor_element_to_perpendicular_rectangle_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_perpendicular_rectangle_offset(double d, double y0, double y1, double z0, double z1, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `d` | `double` | length (one unit for all) | Distance from the patch to the plane of the rectangle. | Finite and greater than 0. |
| `y0` | `double` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `double` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `z0` | `double` | length (one unit for all) | Lower z bound of the rectangle. | Finite; 0 or more; less than z1. |
| `z1` | `double` | length (one unit for all) | Upper z bound of the rectangle. | Finite. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_perpendicular_rectangle_offset(1.0, 0.0, 1.0,
                                                                         0.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0557341970025535
```

- **Method:** It adds and subtracts the corner form of the perpendicular rectangle at the four corners.


### `element_to_parallel_disk_offset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel disk whose axis is not through the patch? Use it for a sensor that is off the axis of a round plate.
- **Call:** Single precision: `rm_viewfactor_element_to_parallel_disk_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_parallel_disk_offset(double r, double h, double e, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r` | `double` | length (one unit for all) | Radius of the disk. | Finite and greater than 0. |
| `h` | `double` | length (one unit for all) | Distance from the patch to the plane of the disk. | Finite and greater than 0. |
| `e` | `double` | length (one unit for all) | Distance from the patch to the axis of the disk. | Finite and 0 or more. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_parallel_disk_offset(1.0, 1.0, 0.5, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.437982632705396
```

- **Method:** It uses a closed form for a disk seen from a point off its axis.


### `element_to_parallel_annulus_offset`

- **In plain words:** How much of the radiation that leaves a tiny patch lands on a parallel flat ring whose axis is not through the patch?
- **Call:** Single precision: `rm_viewfactor_element_to_parallel_annulus_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_element_to_parallel_annulus_offset(double r_inner, double r_outer, double h, double e, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Inner radius of the ring. | Finite and greater than 0. |
| `r_outer` | `double` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `h` | `double` | length (one unit for all) | Distance from the patch to the plane of the ring. | Finite and greater than 0. |
| `e` | `double` | length (one unit for all) | Distance from the patch to the axis of the ring. | Finite and 0 or more. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_element_to_parallel_annulus_offset(0.5, 1.0, 1.0, 0.5, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.29153602329867
```

- **Method:** It takes the difference of the offset-disk view factors of the outer and the inner radius.


### `perpendicular_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle, when the sides are parallel but not aligned?
- **Call:** Single precision: `rm_viewfactor_perpendicular_rectangles_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_perpendicular_rectangles_offset(const rm_viewfactor_rect *r1, const rm_viewfactor_rect *r2, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1` | `const rm_viewfactor_rect` | none | First rectangle: x0, x1, y0, y1 (the bounds of its sides). | Not NULL. Finite; x0 less than x1; y0 less than y1. The caller owns the memory; the library only reads it during the call. |
| `r2` | `const rm_viewfactor_rect` | none | Second rectangle: x0, x1, y0, y1. | Not NULL. Finite; x0 less than x1; y0 less than y1. The caller owns the memory; the library only reads it during the call. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` or another required pointer is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
rm_viewfactor_rect r1 = {0.0, 1.0, 0.0, 1.0};
rm_viewfactor_rect r2 = {0.0, 1.0, 0.0, 1.0};
double out;
int32_t status = rm_viewfactor_perpendicular_rectangles_offset(&r1, &r2, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.200043776075403
```

- **Method:** It sums a corner function over the corners of the two rectangles with alternating signs.


### `two_surface_exchange`

- **In plain words:** What share of the black-body heat flow is exchanged between two gray surfaces that see only each other? Use it for an oven wall and a load, or for two plates.
- **Call:** Single precision: `rm_viewfactor_two_surface_exchange_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_two_surface_exchange(double e1, double e2, double a1, double a2, double f12, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `e1` | `double` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `double` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `a1` | `double` | area (length squared) | Area of surface 1. | Finite and greater than 0. |
| `a2` | `double` | area (length squared) | Area of surface 2. | Finite and greater than 0. |
| `f12` | `double` | none | View factor from surface 1 to surface 2. | Finite, greater than 0, at most 1. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The exchange factor: a number greater than 0 and at most 1, with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: `no_value` also when the view factor from surface 2 to surface 1 is above 1. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_two_surface_exchange(0.8, 0.6, 1.0, 1.0, 0.5, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.342857142857143
```

- **Method:** It uses the series of resistances of two gray surfaces.


### `reradiating_exchange`

- **In plain words:** What share of the black-body heat flow is exchanged between two gray surfaces when a third surface re-emits all the heat it gets? Use it for two surfaces in a furnace with an insulated wall.
- **Call:** Single precision: `rm_viewfactor_reradiating_exchange_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_reradiating_exchange(double e1, double e2, double a1, double a2, double f12, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `e1` | `double` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `double` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `a1` | `double` | area (length squared) | Area of surface 1. | Finite and greater than 0. |
| `a2` | `double` | area (length squared) | Area of surface 2. | Finite and greater than 0. |
| `f12` | `double` | none | View factor from surface 1 to surface 2. | Finite, greater than 0, at most 1. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The exchange factor: a number greater than 0 and at most 1, with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: `no_value` also when the view factor from surface 2 to surface 1 is above 1. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_reradiating_exchange(0.8, 0.6, 1.0, 1.0, 0.5, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.444444444444444
```

- **Method:** It adds the path through the re-radiating surface to the direct path, then uses the series of resistances.


### `sphere_to_parallel_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a ball lands on a parallel rectangle that is not under the ball? Use it for a ball-shaped source and a plate to one side.
- **Call:** Single precision: `rm_viewfactor_sphere_to_parallel_rectangle_offset_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_sphere_to_parallel_rectangle_offset(double x0, double x1, double y0, double y1, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `x0` | `double` | length (one unit for all) | Lower x bound of the rectangle. | Finite; less than x1. |
| `x1` | `double` | length (one unit for all) | Upper x bound of the rectangle. | Finite. |
| `y0` | `double` | length (one unit for all) | Lower y bound of the rectangle. | Finite; less than y1. |
| `y1` | `double` | length (one unit for all) | Upper y bound of the rectangle. | Finite. |
| `h` | `double` | length (one unit for all) | Distance from the centre of the ball to the plane of the rectangle. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_sphere_to_parallel_rectangle_offset(0.0, 1.0, 0.0,
                                                                   1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0416666666666667
```

- **Method:** It uses the solid-angle corner form of the rectangle, summed over the four corners.


### `sphere_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring on the same axis?
- **Call:** Single precision: `rm_viewfactor_sphere_to_coaxial_annulus_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_sphere_to_coaxial_annulus(double r_inner, double r_outer, double h, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r_inner` | `double` | length (one unit for all) | Inner radius of the ring. | Finite and 0 or more. |
| `r_outer` | `double` | length (one unit for all) | Outer radius of the ring. | Finite and greater than r_inner. |
| `h` | `double` | length (one unit for all) | Distance from the centre of the ball to the plane of the ring. | Finite and greater than 0. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_sphere_to_coaxial_annulus(0.5, 1.0, 1.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0936602049066842
```

- **Method:** It uses the closed form of the solid angle of a ring.


### `parallel_cylinders_unequal`

- **In plain words:** How much of the radiation that leaves one long round rod lands on a second parallel rod that has another radius?
- **Call:** Single precision: `rm_viewfactor_parallel_cylinders_unequal_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_parallel_cylinders_unequal(double r1, double r2, double d, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `r1` | `double` | length (one unit for all) | Radius of rod 1. | Finite and greater than 0. |
| `r2` | `double` | length (one unit for all) | Radius of rod 2. | Finite and greater than 0. |
| `d` | `double` | length (one unit for all) | Distance between the two axes. | Finite and at least r1 + r2. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_parallel_cylinders_unequal(1.0, 2.0, 5.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.132125009758118
```

- **Method:** It uses the crossed-strings method with belts around the two rods.


### `shielded_plates_exchange`

- **In plain words:** What share of the black-body heat flow gets through two big parallel plates that have thin gray shields between them?
- **Call:** Single precision: `rm_viewfactor_shielded_plates_exchange_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_shielded_plates_exchange(double e1, double e2, double e_shield, uint32_t shields, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `e1` | `double` | none | Emissivity of surface 1 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e2` | `double` | none | Emissivity of surface 2 (how well it radiates). | Finite, greater than 0, at most 1. |
| `e_shield` | `double` | none | Emissivity of each shield. | Finite, greater than 0, at most 1. |
| `shields` | `uint32_t` | none | Number of shields. | A whole number, 0 or more. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The exchange factor: a number greater than 0 and at most 1, with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double out;
int32_t status = rm_viewfactor_shielded_plates_exchange(0.8, 0.6, 0.1, 2.0, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.0250521920668058
```

- **Method:** It uses the series of resistances of two plates and n equal shields.


### `sphere_to_triangle`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? The ball has its centre at the origin, and the triangle must not cut the ball.
- **Call:** Single precision: `rm_viewfactor_sphere_to_triangle_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_sphere_to_triangle(const double *p0, const double *p1, const double *p2, double *out, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `p0` | `const double` | none | Corner 0 of the triangle: x, y, z. | Not NULL. Points to 3 values. Three finite numbers. The caller owns the memory; the library only reads it during the call. |
| `p1` | `const double` | none | Corner 1 of the triangle: x, y, z. | Not NULL. Points to 3 values. Three finite numbers. The caller owns the memory; the library only reads it during the call. |
| `p2` | `const double` | none | Corner 2 of the triangle: x, y, z. | Not NULL. Points to 3 values. Three finite numbers. The three corners must not be on one line. The caller owns the memory; the library only reads it during the call. |
| `out` | `double` | see Result | Where the result is written. | Not NULL. Written only when the status is 0. The caller owns the memory. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** One `double` that `out` points to. The view factor: a number from 0 to 1 with no unit. Only status 0 writes it. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: the arguments are valid, but the result is not a finite number. Use less extreme values.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` or another required pointer is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double p0[3] = {2.0, 0.0, 0.0};
double p1[3] = {2.0, 1.0, 0.0};
double p2[3] = {2.0, 0.0, 1.0};
double out;
int32_t status = rm_viewfactor_sphere_to_triangle(p0, p1, p2, &out, NULL);
printf("status %d, result %.15g\n", (int)status, out);
```

Printed:

```text
status 0, result 0.00886023640061501
```

- **Method:** It uses the solid angle of a triangle (the formula of Van Oosterom and Strackee).


### `gray_enclosure_heat_flows`

- **In plain words:** What is the net heat flow out of each surface of a closed space whose walls are gray, when you know the view factors, the areas, the emissivities and the black-body emissive powers?
- **Call:** Single precision: `rm_viewfactor_gray_enclosure_heat_flows_f32` has the same arguments with `float` in place of `double`.

```c
int32_t rm_viewfactor_gray_enclosure_heat_flows(size_t n, const double *f, size_t f_len, const double *area, size_t area_len, const double *emissivity, size_t emissivity_len, const double *eb, size_t eb_len, double *work, size_t work_len, double *q, size_t q_len, rm_viewfactor_error_detail *detail);
```

- **Inputs:**

| Name | C type | Unit | Meaning | Limits and memory |
| --- | --- | --- | --- | --- |
| `n` | `size_t` | none | Number of surfaces. | 1 or more. |
| `f` | `const double` | none | The n by n matrix of view factors, row by row (n*n values). | Not NULL, even for a list with no value. Each value finite, 0 to 1; each row sums to 1 within 2^-10. It holds n*n values. The caller owns the memory; the library only reads it during the call. |
| `f_len` | `size_t` | count | Number of values in `f`. | Must be the real number of values. |
| `area` | `const double` | none | The n areas. | Not NULL, even for a list with no value. Finite and greater than 0. It holds n values. The caller owns the memory; the library only reads it during the call. |
| `area_len` | `size_t` | count | Number of values in `area`. | Must be the real number of values. |
| `emissivity` | `const double` | none | The n emissivities. | Not NULL, even for a list with no value. Finite, greater than 0, at most 1. It holds n values. The caller owns the memory; the library only reads it during the call. |
| `emissivity_len` | `size_t` | count | Number of values in `emissivity`. | Must be the real number of values. |
| `eb` | `const double` | none | The n black-body emissive powers (power for each area). | Not NULL, even for a list with no value. Finite and 0 or more. It holds n values. The caller owns the memory; the library only reads it during the call. |
| `eb_len` | `size_t` | count | Number of values in `eb`. | Must be the real number of values. |
| `work` | `double` | none | Scratch memory for the solver. | Not NULL. At least n*(n+1) values. The library may change it. The caller owns the memory. |
| `work_len` | `size_t` | count | Number of values in `work`. | At least n*(n+1). |
| `q` | `double` | see Result | Where the heat flows are written. | Not NULL. Room for n values. The caller owns the memory. |
| `q_len` | `size_t` | count | Number of values in `q`. | At least n. |
| `detail` | `rm_viewfactor_error_detail` | none | Error detail that the library fills. | May be NULL. If not NULL, it must be writable and aligned. The library writes it on every call. The caller owns the memory. |

- **Result:** No `out`. The function writes the net heat flow out of each surface into `q`, in area unit times the unit of `eb`. A positive value means the surface loses heat. The function returns an `int32_t` status; 0 means success.
- **Errors:**

- Status 1, `RM_VIEWFACTOR_INVALID_INPUT`: an argument is not a finite number, or it is outside its limits. The code carries the C argument position (see Errors). Correct that argument.
- Status 2, `RM_VIEWFACTOR_NO_VALUE`: `no_value` also when a pivot is zero. Change the arguments so that the result can be found.
- Status 3, `RM_VIEWFACTOR_NULL_POINTER`: `out` or another required pointer is NULL. Give a valid pointer.

- **Example:** (the block is the body of `main`; the page test adds the includes)

```c
double f[] = {0.0, 1.0, 1.0, 0.0};
double area[] = {1.0, 1.0};
double emissivity[] = {0.8, 0.8};
double eb[] = {5.67, 0.567};
double work[6];
double q[2];
int32_t status = rm_viewfactor_gray_enclosure_heat_flows(2, f, 4, area, 2, emissivity, 2, eb, 2,
                                                         work, 6, q, 2, NULL);
printf("status %d, heat flows %.15g %.15g\n", (int)status, q[0], q[1]);
```

Printed:

```text
status 0, heat flows 3.402 -3.402
```

- **Method:** It solves the radiosity equations by Gaussian elimination with partial pivoting.


## Errors

Each function returns a status, an `int32_t`. Only status 0 writes `*out`. On failure `*out` keeps its old value.

| Kind | Constant | Name | Meaning |
| --- | --- | --- | --- |
| 0 | `RM_VIEWFACTOR_OK` | `ok` | Success. |
| 1 | `RM_VIEWFACTOR_INVALID_INPUT` | `invalid_input` | An argument is invalid. |
| 2 | `RM_VIEWFACTOR_NO_VALUE` | `no_value` | The arguments are valid, but the result is not a finite number. |
| 3 | `RM_VIEWFACTOR_NULL_POINTER` | `null_pointer` | A required pointer is null. |
| 4 | `RM_VIEWFACTOR_PANIC` | `panic` | The library caught an internal panic (only with the `std` feature). |
| 5 | `RM_VIEWFACTOR_UNKNOWN_ERROR` | `unknown_error` | The core library gave an error that the C layer does not know. |

When an argument position is known, the status is `kind + 256 * (position + 1)`. The position is the zero-based position of the C argument. Without a position the status is the kind alone.
For example, 513 is kind 1 (invalid input) at position 1: `1 + 256 * (1 + 1)`.

- `rm_viewfactor_error_kind(status)` gives `status & 255`.
- `rm_viewfactor_error_kind_name(status)` gives the name as a static string (`unknown` for an unknown kind). Do not free it.
- Read the position as `status / 256 - 1` only when `status >= 256`.

To read the error detail, give a pointer to an `rm_viewfactor_error_detail` as `detail`. It has the fields `code` (the status again), `set`, `expected`, `found`, `index`, `expected_value`, `found_value` (numbers that no error sets today), `field` (the name of the bad argument, `char[32]`) and `reason` (a text, `char[128]`).
Both texts are NUL-terminated UTF-8 and belong to your struct. Use one struct for each call that runs at the same time.

## Number types

Plain calls take `double`. Calls ending in `_f32` take and return `float`.
Calls ending in `_ratio` take `rm_ratio { int64_t num; int64_t den; }` for
each real input. Calls ending in `_i64` take `int64_t` for each real input.
An `int32_t` converts to `_i64` without loss. C converts an `int64_t` to
`double` silently, including integers above 2^53; `_i64` refuses a value
that `double` cannot hold exactly. Integral ratios follow the same rule.
A zero denominator is an error. Nonintegral ratios round once to `double`.

The current index marks every ratio result as rounded, so these forms return
`double` through `out`. There are no exact-result formulas in the current index.
An exact-result form must return `rm_ratio` and report an error when its result
cannot fit. A new exact formula requires generator support before generation passes.

```c
double out;
float single;
rm_ratio one = {1, 1}, four = {4, 1};
rm_viewfactor_reciprocity(1.0, 1.0, 4.0, &out, NULL); /* 0.25 */
rm_viewfactor_reciprocity_f32(1.0f, 1.0f, 4.0f, &single, NULL); /* 0.25f */
rm_viewfactor_reciprocity_ratio(one, one, four, &out, NULL); /* 0.25 */
rm_viewfactor_reciprocity_i64(1, 1, 4, &out, NULL); /* 0.25 */
```

`summation_remainder` and `parallel_rectangles_offset` retain their existing
floating forms. Their ratio and integer forms need caller workspace for buffer
or structure conversion and are absent. [Generated exclusions](c-number-form-exclusions.md)
track these against `docs/number-forms.tsv`. A dash in the index never creates a form.

## Accuracy

Each result was compared with two checks that do not use this library: a calculation with 70 digits (mpmath) and, for seven functions, a numeric integral (scipy). All 26 base functions were compared, for `f32` and `f64`, in 2126 test rows (answers and error cases). The largest error found was 1.831 times `eps * scale`, where `eps` is the rounding unit of the number type and `scale` allows for lost digits when numbers nearly cancel. The allowed error is 16 times `eps * scale`. The report is [docs/validation-report.json](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json). These checks are for the Rust functions. The C numbers are the same as the Rust numbers (checked bit for bit by a replay test).

## Numbers with an uncertainty

This section is optional. The plain calls above do not change, and you need none of it for them. Include `ricemath_viewfactor_measured.h` (it includes `ricemath_viewfactor_uncertain.h` for the types) to give each real input a standard deviation.

Each plain function has two measured forms: `rm_viewfactor_<name>_u` for `double` and `rm_viewfactor_<name>_f32_u` for `float`. The parameters keep the plain order. Each real input becomes an `rm_measured` (`rm_measured_f32`), a pair `{value, std_dev}`. A rectangle becomes a pointer to `rm_viewfactor_rect_measured` (`rm_viewfactor_rect_measured_f32`), with one measured pair for each field. The number of shields stays `uint32_t`. The result is one `rm_measured_out` (`rm_measured_out_f32`): `value`, `std_dev` and `note`. The last argument is the optional error detail, as for the plain call.

Side by side:

```c
/* plain */
double f = 0;
int32_t status = rm_viewfactor_coaxial_disks(1.0, 2.0, 1.5, &f, NULL);

/* with an uncertainty */
rm_measured r1 = {1.0, 0.01}, r2 = {2.0, 0.02}, h = {1.5, 0.03};
rm_measured_out g;
status = rm_viewfactor_coaxial_disks_u(r1, r2, h, &g, NULL);
if (status == 0 && g.note != 0) {
  puts(rm_viewfactor_note_text(g.note)); /* for example "near_limit: input 0" */
}
```

`g.value` is equal to `f` bit for bit. For an input that is exact, give `std_dev` 0; when all inputs are exact, `g.std_dev` is 0.

Read `note` after each call, also when the status is 0. A note is not an error:

- `note` 0: nothing to report.
- Otherwise `note = kind + 256 * (input position + 1)`. Kind 1 is `near_limit`: the input is less than two standard deviations from a limit or corner of the valid range, and the result may be less exact than `std_dev` says. Kind 2 is `unavailable`: `value` and `std_dev` are NaN.
- `rm_viewfactor_note_text(note)` gives static text. Do not free it.

When the status is not 0, `*out` is not changed. A `std_dev` that is negative, infinite or NaN gives `invalid_input` at the argument of that input, with the field `std_dev`. A nominal value that the plain call refuses gives the same status as the plain call. A null `out` gives `null_pointer` at the position of `out`. The calls keep no state, so four threads can call them at the same time.

The lower-level form is `rm_viewfactor_<name>_propagate` (and `_propagate_f32`), in `ricemath_viewfactor_propagate.h`. It takes arrays `value[N]` and `std_dev[N]`, an optional row-major correlation matrix `corr` (NULL means no correlation), `out_value`, `out_std_dev`, `out_note`, an optional `out_grad` with the N partial derivatives, and the optional detail. Use it when inputs are correlated or when you need the gradient.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

- **Unreleased:** no change for users after the last release.
- Build the C library from a checkout of this repository.


## Help

To ask a question or report a fault, open an issue: [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).


Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

## Technical notes

- `capi/` has no formula of its own. Each successful result has the bits of the Rust result.
- Without the default feature `std`, the library is `no_std`. Unsafe code is only at its C boundary; the core Rust crate forbids unsafe code.

### Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-viewfactor-capi
```

Build a `no_std` static library for a microcontroller target (the Rust target
must already be installed):

```sh
cargo rustc --release -p ricemath-viewfactor-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The firmware links one Rust static library, which supplies the panic handler.
On Linux, include `ricemath_viewfactor.h` in `prog.c` and link statically:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_viewfactor_capi.a -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_viewfactor_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

The header `capi/include/ricemath_viewfactor.h` is generated with
`python3 -I tools/gen_capi.py`; the gate checks it with `--check`.

### Names, arguments and units

For a Rust function named `function`, the C name is `rm_viewfactor_function`
for `f64` (`double`), and `rm_viewfactor_function_f32` for `f32` (`float`).
The arguments are the Rust function's arguments in order, then `out`, then
`detail`. A slice becomes a pointer followed by a `size_t` element count.
All these functions return an `int32_t` status; `out` points to one result
of the matching floating type. The optional last argument is always an
`rm_viewfactor_error_detail *`, for both precisions.

View factors have no unit. Give every length of a call in one unit and
areas in its square; for 2D configurations, areas are lengths of emitting
segments. Angles are in radians.

`rm_viewfactor_rect` has four consecutive `double` fields, in this order:
`x0`, `x1`, `y0`, `y1`. They describe `[x0,x1]` by `[y0,y1]`, with
`x0 < x1` and `y0 < y1`. `rm_viewfactor_rect_f32` has the same fields as
`float`. Pass pointers to these structs to the offset-rectangle functions.

The table of functions is in the section Functions.

The enclosure solver has no scalar `out`: it writes caller-owned `work` and `q`.
Buffers must be non-null, aligned, valid for their counts, and must not overlap mutable storage or detail. Core errors identify the corresponding C argument.
As in the core solver, work and q may be partly modified on arithmetic failure.

### Status codes and outputs

| Kind | Constant | Meaning / name |
|---|---|---|
| 0 | `RM_VIEWFACTOR_OK` | Success, `ok` |
| 1 | `RM_VIEWFACTOR_INVALID_INPUT` | Invalid argument, `invalid_input` |
| 2 | `RM_VIEWFACTOR_NO_VALUE` | No computable value, `no_value` |
| 3 | `RM_VIEWFACTOR_NULL_POINTER` | Required pointer is null, `null_pointer` |
| 4 | `RM_VIEWFACTOR_PANIC` | Caught internal panic, `panic` |
| 5 | `RM_VIEWFACTOR_UNKNOWN_ERROR` | Unknown core error variant, `unknown_error` |

With an argument position, the code is `kind + 256 * (position + 1)`;
positions are zero-based C argument positions. Otherwise the code is the kind
alone. For example, 769 is invalid input at argument 2: `1 + 256 * (2 + 1)`.
`rm_viewfactor_error_kind(code)` gives `code & 255`, and
`rm_viewfactor_error_kind_name(code)` gives the static NUL-terminated name
(`unknown` for an unrecognized kind). Only decode `code / 256 - 1` as a
position when `code >= 256`.

Only code 0 writes `*out`. On failure the result storage stays unchanged.
Required pointers (`out`, rectangles, and `known`) cannot be null; even an
empty slice needs a non-null pointer. A null required pointer returns kind 3
with its C argument position. Non-null pointers must be valid and aligned:
rectangle pointers permit one read, and `out` permits one write. `known` must
permit reads of `known_len` contiguous elements in one allocation, totaling
at most `isize::MAX` bytes. Invalid non-null pointers are caller errors;
the library cannot validate them.

With `std`, an unwinding internal panic is caught and returns kind 4 without
writing the result. There is no panic catching without `std`; the firmware
panic handler loops. The core functions normally return errors rather than
panic.

### Caller-owned error details

`detail` may be `NULL`. Otherwise it must point to one aligned, writable
`rm_viewfactor_error_detail`, with no overlap with any other argument.
The library does not check overlap. It writes the whole struct on every
outcome, including all zero bytes on success; no initialization is needed.
Use one separate struct for each call in progress, including concurrent calls.

The struct is 208 bytes on every supported target, with this layout:

| Field | C type | Byte offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` repeats the returned status. `set` marks valid numeric fields using
`RM_VIEWFACTOR_DETAIL_EXPECTED` (1), `RM_VIEWFACTOR_DETAIL_FOUND` (2),
`RM_VIEWFACTOR_DETAIL_INDEX` (4), `RM_VIEWFACTOR_DETAIL_EXPECTED_VALUE` (8),
and `RM_VIEWFACTOR_DETAIL_FOUND_VALUE` (16). No error in this version sets
any of these bits: `set` and all five numeric value fields are zero.

`field` preserves the core argument name, whereas the status code identifies
the C argument position. `reason` preserves the core error text; null pointer
errors use `the pointer is null`, and caught panics use
`the library had an internal error`. Errors without a field use an empty
string. Both arrays contain NUL-terminated UTF-8, truncated at character
boundaries if necessary. They belong to the caller's struct.

### Threads and version

Calls keep no shared error state and may run concurrently without locks.
Callers provide suitable storage and synchronize any shared input or output
memory. `rm_viewfactor_version(void)` returns the core version as a static
NUL-terminated string. Its pointer and the pointer returned by
`rm_viewfactor_error_kind_name` must not be freed. These two functions and
`rm_viewfactor_error_kind` take no `detail` argument.

### Example

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-viewfactor/blob/main/capi/examples/example.c) prints
a cube enclosure, reciprocity, offset rectangles, an f32 disk calculation,
and an invalid sphere call with its caller-owned error detail. The gate builds
it against both static and shared libraries and compares their output below.

<!-- expected output of capi/examples/example.c -->
```text
opposite: 0.199824895698387
four sides: 0.800175104301613
cube remainder: 1.11022302462516e-16
reciprocity: 0.05
offset rectangles: 0.167210696884375
disks f32: 0.381966
error: 513 kind: 1 position: 1 name: invalid_input field: r_outer reason: must be greater than r_inner
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
