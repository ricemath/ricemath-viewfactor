# ricemath.viewfactor, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

`ricemath.viewfactor` is the MATLAB and Octave package of the library `ricemath-viewfactor`. When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

## Install

The package is **not in a package registry** and has no File Exchange upload. Build it from a checkout of the repository. You need Rust (`cargo`) and either Octave (`mkoctfile`) or MATLAB (`mex`) with a C compiler.

From the repository root, build the C library and the MEX file for Octave:

```sh
cargo build --release -p ricemath-viewfactor-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_viewfactor_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_viewfactor_mex.mex
```

For MATLAB, replace the last command with:

```sh
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_viewfactor_capi.a -output ricemath_viewfactor_mex
```

Supported systems: the tests run with GNU Octave on Linux. No MATLAB release is tested in this repository: the MATLAB build needs a MATLAB licence.

The package has no `import` line. Add the folders to the path, then call the functions with the prefix `ricemath.viewfactor.`:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab')
```

Octave can also install the package. `build_pkg(out_dir, mex_file)` writes the file `ricemath-viewfactor-<version>.tar.gz` under `out_dir`:

```matlab
addpath('matlab/pkg');
a = build_pkg('target/pkg', 'target/matlab/ricemath_viewfactor_mex.mex');
pkg('install', '-local', a);
pkg('load', 'ricemath-viewfactor');
```

## Quick start

The next program gets four results. It then makes an error on purpose, and it reads the error from the second output.

```matlab
% EXAMPLE Typical calls of the ricemath view factor functions; output is kept in docs/matlab.md.
% Copyright (c) 2026 Kevin J. Rice
f = ricemath.viewfactor.parallel_rectangles(1, 1, 1);
fprintf('parallel_rectangles(1, 1, 1) = %.12g\n', f);
f = ricemath.viewfactor.coaxial_disks(1, 1, 1);
fprintf('coaxial_disks(1, 1, 1) = %.12g\n', f);
f = ricemath.viewfactor.concentric_spheres(1, 2);
fprintf('concentric_spheres(1, 2) = %.12g\n', f);
f = ricemath.viewfactor.cylinder_end_to_end(1, 2);
fprintf('cylinder_end_to_end(1, 2) = %.12g\n', f);
[f, err] = ricemath.viewfactor.coaxial_disks(-1, 1, 1);
fprintf('error: isempty(f) = %d, kind = %s\n', isempty(f), err.kind_name);
fprintf('error: message = %s\n', err.message);
```

<!-- expected output of matlab/examples/example.m -->

```text
parallel_rectangles(1, 1, 1) = 0.199824895698
coaxial_disks(1, 1, 1) = 0.38196601125
concentric_spheres(1, 2) = 0.25
cylinder_end_to_end(1, 2) = 0.171572875254
error: isempty(f) = 1, kind = invalid_input
error: message = invalid input r1: must be at least 0
```


## Functions

Call each function as `ricemath.viewfactor.<name>(...)`. The package has 45 functions and the function `ricemath.viewfactor.version()`, which returns the version text of the C library. Words used on this page: a *view factor* is the share of the radiation that leaves one surface and lands on another. It is a number from 0 to 1. A *length unit* L is one unit that you choose (for example metre) and use for all lengths of one call. Angles are in radian.

`polygon_view_factor` is offered in MATLAB and Octave as `ricemath.viewfactor.polygon_view_factor(a, b, flat_tol, rel_tol, max_depth, max_leaves)`. `a` and `b` are 3-by-N lists of corner points, double input only; it returns `[f_ab; f_ba; area_a; area_b; error_estimate]`.

| Function | Section |
| --- | --- |

| `cylinder_end_to_end` | [cylinder_end_to_end](#cylinder_end_to_end) |
| `cylinder_end_to_side` | [cylinder_end_to_side](#cylinder_end_to_side) |
| `cylinder_side_to_end` | [cylinder_side_to_end](#cylinder_side_to_end) |
| `cylinder_side_to_self` | [cylinder_side_to_self](#cylinder_side_to_self) |
| `coaxial_cylinders_outer_to_inner` | [coaxial_cylinders_outer_to_inner](#coaxial_cylinders_outer_to_inner) |
| `coaxial_cylinders_inner_to_outer` | [coaxial_cylinders_inner_to_outer](#coaxial_cylinders_inner_to_outer) |
| `coaxial_cylinders_outer_to_self` | [coaxial_cylinders_outer_to_self](#coaxial_cylinders_outer_to_self) |
| `coaxial_cylinders_outer_to_end` | [coaxial_cylinders_outer_to_end](#coaxial_cylinders_outer_to_end) |
| `coaxial_disks` | [coaxial_disks](#coaxial_disks) |
| `disk_to_coaxial_annulus` | [disk_to_coaxial_annulus](#disk_to_coaxial_annulus) |
| `annulus_to_coaxial_disk` | [annulus_to_coaxial_disk](#annulus_to_coaxial_disk) |
| `annulus_to_coaxial_annulus` | [annulus_to_coaxial_annulus](#annulus_to_coaxial_annulus) |
| `element_to_parallel_rectangle` | [element_to_parallel_rectangle](#element_to_parallel_rectangle) |
| `element_to_perpendicular_rectangle` | [element_to_perpendicular_rectangle](#element_to_perpendicular_rectangle) |
| `element_to_coaxial_disk` | [element_to_coaxial_disk](#element_to_coaxial_disk) |
| `element_to_sphere` | [element_to_sphere](#element_to_sphere) |
| `element_to_parallel_rectangle_offset` | [element_to_parallel_rectangle_offset](#element_to_parallel_rectangle_offset) |
| `element_to_perpendicular_rectangle_offset` | [element_to_perpendicular_rectangle_offset](#element_to_perpendicular_rectangle_offset) |
| `element_to_parallel_disk_offset` | [element_to_parallel_disk_offset](#element_to_parallel_disk_offset) |
| `element_to_parallel_annulus_offset` | [element_to_parallel_annulus_offset](#element_to_parallel_annulus_offset) |
| `parallel_rectangles_offset` | [parallel_rectangles_offset](#parallel_rectangles_offset) |
| `perpendicular_rectangles_offset` | [perpendicular_rectangles_offset](#perpendicular_rectangles_offset) |
| `parallel_rectangles` | [parallel_rectangles](#parallel_rectangles) |
| `perpendicular_rectangles` | [perpendicular_rectangles](#perpendicular_rectangles) |
| `reciprocity` | [reciprocity](#reciprocity) |
| `summation_remainder` | [summation_remainder](#summation_remainder) |
| `two_surface_exchange` | [two_surface_exchange](#two_surface_exchange) |
| `reradiating_exchange` | [reradiating_exchange](#reradiating_exchange) |
| `shielded_plates_exchange` | [shielded_plates_exchange](#shielded_plates_exchange) |
| `gray_enclosure_heat_flows` | [gray_enclosure_heat_flows](#gray_enclosure_heat_flows) |
| `sphere_to_coaxial_disk` | [sphere_to_coaxial_disk](#sphere_to_coaxial_disk) |
| `sphere_to_rectangle_corner` | [sphere_to_rectangle_corner](#sphere_to_rectangle_corner) |
| `concentric_spheres` | [concentric_spheres](#concentric_spheres) |
| `sphere_to_parallel_rectangle_offset` | [sphere_to_parallel_rectangle_offset](#sphere_to_parallel_rectangle_offset) |
| `sphere_to_coaxial_annulus` | [sphere_to_coaxial_annulus](#sphere_to_coaxial_annulus) |
| `sphere_to_triangle` | [sphere_to_triangle](#sphere_to_triangle) |
| `crossed_strings` | [crossed_strings](#crossed_strings) |
| `parallel_strips` | [parallel_strips](#parallel_strips) |
| `strips_common_edge` | [strips_common_edge](#strips_common_edge) |
| `parallel_strips_offset` | [parallel_strips_offset](#parallel_strips_offset) |
| `parallel_cylinders` | [parallel_cylinders](#parallel_cylinders) |
| `concentric_cylinders` | [concentric_cylinders](#concentric_cylinders) |
| `plane_to_tube_row` | [plane_to_tube_row](#plane_to_tube_row) |
| `strip_to_cylinder` | [strip_to_cylinder](#strip_to_cylinder) |
| `parallel_cylinders_unequal` | [parallel_cylinders_unequal](#parallel_cylinders_unequal) |

### `cylinder_end_to_end`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** `[f, err] = ricemath.viewfactor.cylinder_end_to_end(r, h)`. With one output, `f = ricemath.viewfactor.cylinder_end_to_end(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and greater than zero |
  | `h` | real scalar or array (`double` or `single`) | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and greater than zero); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.cylinder_end_to_end(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.171572875254
  ```

- **Method:** It uses the closed form for two coaxial disks of the same radius.

### `cylinder_end_to_side`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** `[f, err] = ricemath.viewfactor.cylinder_end_to_side(r, h)`. With one output, `f = ricemath.viewfactor.cylinder_end_to_side(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and greater than zero |
  | `h` | real scalar or array (`double` or `single`) | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and greater than zero); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.cylinder_end_to_side(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.828427124746
  ```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.

### `cylinder_side_to_end`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** `[f, err] = ricemath.viewfactor.cylinder_side_to_end(r, h)`. With one output, `f = ricemath.viewfactor.cylinder_side_to_end(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and greater than zero |
  | `h` | real scalar or array (`double` or `single`) | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and greater than zero); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.cylinder_side_to_end(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.207106781187
  ```

- **Method:** It uses reciprocity with the area of the side and the area of the end.

### `cylinder_side_to_self`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** `[f, err] = ricemath.viewfactor.cylinder_side_to_self(r, h)`. With one output, `f = ricemath.viewfactor.cylinder_side_to_self(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and greater than zero |
  | `h` | real scalar or array (`double` or `single`) | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and greater than zero); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.cylinder_side_to_self(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.585786437627
  ```

- **Method:** It uses the summation rule: the side sees itself and the two ends.

### `coaxial_cylinders_outer_to_inner`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the outer wall of the inner tube? The two tubes share one centre line and have the same length.
- **Call:** `[f, err] = ricemath.viewfactor.coaxial_cylinders_outer_to_inner(r_inner, r_outer, l)`. With one output, `f = ricemath.viewfactor.coaxial_cylinders_outer_to_inner(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `l` | real scalar or array (`double` or `single`) | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.coaxial_cylinders_outer_to_inner(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.385759490506
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `coaxial_cylinders_inner_to_outer`

- **In plain words:** How much of the radiation that leaves the outer wall of the inner tube lands on the inner wall of the outer tube? The two tubes share one centre line and have the same length.
- **Call:** `[f, err] = ricemath.viewfactor.coaxial_cylinders_inner_to_outer(r_inner, r_outer, l)`. With one output, `f = ricemath.viewfactor.coaxial_cylinders_inner_to_outer(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `l` | real scalar or array (`double` or `single`) | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.coaxial_cylinders_inner_to_outer(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.771518981012
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `coaxial_cylinders_outer_to_self`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the same wall again? The two tubes share one centre line.
- **Call:** `[f, err] = ricemath.viewfactor.coaxial_cylinders_outer_to_self(r_inner, r_outer, l)`. With one output, `f = ricemath.viewfactor.coaxial_cylinders_outer_to_self(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `l` | real scalar or array (`double` or `single`) | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.coaxial_cylinders_outer_to_self(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.288183992934
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `coaxial_cylinders_outer_to_end`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the flat ring at its end? The two tubes share one centre line.
- **Call:** `[f, err] = ricemath.viewfactor.coaxial_cylinders_outer_to_end(r_inner, r_outer, l)`. With one output, `f = ricemath.viewfactor.coaxial_cylinders_outer_to_end(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `l` | real scalar or array (`double` or `single`) | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.coaxial_cylinders_outer_to_end(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.16302825828
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `coaxial_disks`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** `[f, err] = ricemath.viewfactor.coaxial_disks(r1, r2, h)`. With one output, `f = ricemath.viewfactor.coaxial_disks(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | real scalar or array (`double` or `single`) | L | Source radius in L | finite and positive |
  | `r2` | real scalar or array (`double` or `single`) | L | Target radius in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.coaxial_disks(1, 1, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.38196601125
  ```

- **Method:** It uses the closed form for two coaxial disks.

### `disk_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** `[f, err] = ricemath.viewfactor.disk_to_coaxial_annulus(r1, r_inner, r_outer, h)`. With one output, `f = ricemath.viewfactor.disk_to_coaxial_annulus(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | real scalar or array (`double` or `single`) | L | Source radius in L | finite and positive |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `h` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.disk_to_coaxial_annulus(1, 0.5, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.123513891265
  ```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### `annulus_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate that faces it, with the same centre line? Use it when the source has a hole in the middle.
- **Call:** `[f, err] = ricemath.viewfactor.annulus_to_coaxial_disk(r_inner, r_outer, r2, h)`. With one output, `f = ricemath.viewfactor.annulus_to_coaxial_disk(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `r2` | real scalar or array (`double` or `single`) | L | Target radius in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and nonnegative); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.annulus_to_coaxial_disk(0.5, 1, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.164685188353
  ```

- **Method:** It combines the closed forms for coaxial disks, with the difference of two disks.

### `annulus_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring that faces it, with the same centre line? Use it for two rings in a furnace or a heater.
- **Call:** `[f, err] = ricemath.viewfactor.annulus_to_coaxial_annulus(r1_inner, r1_outer, r2_inner, r2_outer, h)`. With one output, `f = ricemath.viewfactor.annulus_to_coaxial_annulus(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1_inner` | real scalar or array (`double` or `single`) | L | Source inner radius in L | finite and nonnegative |
  | `r1_outer` | real scalar or array (`double` or `single`) | L | Source outer radius in L | finite and greater than r1_inner |
  | `r2_inner` | real scalar or array (`double` or `single`) | L | Target inner radius in L | finite and nonnegative |
  | `r2_outer` | real scalar or array (`double` or `single`) | L | Target outer radius in L | finite and greater than r2_inner |
  | `h` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1_inner`: finite and nonnegative); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.annulus_to_coaxial_annulus(0.5, 1, 0.5, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.119182573035
  ```

- **Method:** It combines the closed forms for coaxial disks, with the sum and difference of the four disks.

### `element_to_parallel_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** `[f, err] = ricemath.viewfactor.element_to_parallel_rectangle(a, b, c)`. With one output, `f = ricemath.viewfactor.element_to_parallel_rectangle(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | real scalar or array (`double` or `single`) | L | Target width in L | finite and positive |
  | `b` | real scalar or array (`double` or `single`) | L | Target height in L | finite and positive |
  | `c` | real scalar or array (`double` or `single`) | L | Plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `a`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_parallel_rectangle(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0522678087939
  ```

- **Method:** It uses the closed form for a small element and a parallel rectangle.

### `element_to_perpendicular_rectangle`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** `[f, err] = ricemath.viewfactor.element_to_perpendicular_rectangle(a, b, c)`. With one output, `f = ricemath.viewfactor.element_to_perpendicular_rectangle(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | real scalar or array (`double` or `single`) | L | Target width in L | finite and positive |
  | `b` | real scalar or array (`double` or `single`) | L | Target height in L | finite and positive |
  | `c` | real scalar or array (`double` or `single`) | L | Plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `a`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_perpendicular_rectangle(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0153806612017
  ```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### `element_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** `[f, err] = ricemath.viewfactor.element_to_coaxial_disk(r, h)`. With one output, `f = ricemath.viewfactor.element_to_coaxial_disk(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Disk radius in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Normal distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_coaxial_disk(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.2
  ```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### `element_to_sphere`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** `[f, err] = ricemath.viewfactor.element_to_sphere(r, d)`. With one output, `f = ricemath.viewfactor.element_to_sphere(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Sphere radius in L | finite and positive |
  | `d` | real scalar or array (`double` or `single`) | L | Center distance in L | finite and greater than r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_sphere(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.25
  ```

- **Method:** It uses the closed form: the square of the ratio r over d.

### `element_to_parallel_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a rectangle in a parallel plane, when the rectangle is not above the patch?
- **Call:** `[f, err] = ricemath.viewfactor.element_to_parallel_rectangle_offset(x0, x1, y0, y1, c)`. With one output, `f = ricemath.viewfactor.element_to_parallel_rectangle_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x0` | real scalar or array (`double` or `single`) | L | Lower x bound in L | finite |
  | `x1` | real scalar or array (`double` or `single`) | L | Upper x bound, greater than x0 in L | finite |
  | `y0` | real scalar or array (`double` or `single`) | L | Lower y bound in L | finite |
  | `y1` | real scalar or array (`double` or `single`) | L | Upper y bound, greater than y0 in L | finite |
  | `c` | real scalar or array (`double` or `single`) | L | Plane height in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `x0`: finite); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_parallel_rectangle_offset(0, 1, 0, 1, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.138531605995
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `element_to_perpendicular_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a rectangle in a plane at a right angle to the patch, when you give the corners of the rectangle?
- **Call:** `[f, err] = ricemath.viewfactor.element_to_perpendicular_rectangle_offset(d, y0, y1, z0, z1)`. With one output, `f = ricemath.viewfactor.element_to_perpendicular_rectangle_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | real scalar or array (`double` or `single`) | L | Plane distance in L | finite and positive |
  | `y0` | real scalar or array (`double` or `single`) | L | Lower y bound in L | finite |
  | `y1` | real scalar or array (`double` or `single`) | L | Upper y bound, greater than y0 in L | finite |
  | `z0` | real scalar or array (`double` or `single`) | L | Lower z bound in L | finite and nonnegative |
  | `z1` | real scalar or array (`double` or `single`) | L | Upper z bound, greater than z0 in L | finite |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `d`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_perpendicular_rectangle_offset(1, 0, 1, 0, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0557341970026
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `element_to_parallel_disk_offset`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a round plate in a parallel plane, when the patch is not under the centre of the plate?
- **Call:** `[f, err] = ricemath.viewfactor.element_to_parallel_disk_offset(r, h, e)`. With one output, `f = ricemath.viewfactor.element_to_parallel_disk_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Disk radius in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Plane height in L | finite and positive |
  | `e` | real scalar or array (`double` or `single`) | L | Axis offset in L | finite and nonnegative |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_parallel_disk_offset(1, 1, 0.5);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.437982632705
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `element_to_parallel_annulus_offset`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a flat ring in a parallel plane, when the patch is not under the centre of the ring?
- **Call:** `[f, err] = ricemath.viewfactor.element_to_parallel_annulus_offset(r_inner, r_outer, h, e)`. With one output, `f = ricemath.viewfactor.element_to_parallel_annulus_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `h` | real scalar or array (`double` or `single`) | L | Plane height in L | finite and positive |
  | `e` | real scalar or array (`double` or `single`) | L | Axis offset in L | finite and nonnegative |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.element_to_parallel_annulus_offset(0.5, 1, 1, 0.5);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.291536023299
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `parallel_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** `[f, err] = ricemath.viewfactor.parallel_rectangles_offset(r1, r2, z)`. With one output, `f = ricemath.viewfactor.parallel_rectangles_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | scalar struct with the fields `x0`, `x1`, `y0`, `y1` | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1 |
  | `r2` | scalar struct with the fields `x0`, `x1`, `y0`, `y1` | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1 |
  | `z` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1`: finite, x0<x1, y0<y1); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  r1 = struct('x0', 0, 'x1', 1, 'y0', 0, 'y1', 1);
  r2 = struct('x0', 0, 'x1', 1, 'y0', 0, 'y1', 1);
  f = ricemath.viewfactor.parallel_rectangles_offset(r1, r2, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.199824895698
  ```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `perpendicular_rectangles_offset`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle to it? You give the corners of both rectangles.
- **Call:** `[f, err] = ricemath.viewfactor.perpendicular_rectangles_offset(r1, r2)`. With one output, `f = ricemath.viewfactor.perpendicular_rectangles_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | scalar struct with the fields `x0`, `x1`, `y0`, `y1` | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1. x0>=0; r2 x denotes z |
  | `r2` | scalar struct with the fields `x0`, `x1`, `y0`, `y1` | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1. x0>=0; r2 x denotes z |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1`: finite, x0<x1, y0<y1. x0>=0; r2 x denotes z); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  r1 = struct('x0', 0, 'x1', 1, 'y0', 0, 'y1', 1);
  r2 = struct('x0', 0, 'x1', 1, 'y0', 0, 'y1', 1);
  f = ricemath.viewfactor.perpendicular_rectangles_offset(r1, r2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.200043776075
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `parallel_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** `[f, err] = ricemath.viewfactor.parallel_rectangles(a, b, c)`. With one output, `f = ricemath.viewfactor.parallel_rectangles(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | real scalar or array (`double` or `single`) | L | Width in L | finite and positive |
  | `b` | real scalar or array (`double` or `single`) | L | Height in L | finite and positive |
  | `c` | real scalar or array (`double` or `single`) | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `a`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.parallel_rectangles(1, 2, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.06033138537
  ```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### `perpendicular_rectangles`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** `[f, err] = ricemath.viewfactor.perpendicular_rectangles(w, h, l)`. With one output, `f = ricemath.viewfactor.perpendicular_rectangles(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | real scalar or array (`double` or `single`) | L | Source width in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Target height in L | finite and positive |
  | `l` | real scalar or array (`double` or `single`) | L | Common edge length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `w`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.perpendicular_rectangles(1, 1, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.200043776075
  ```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### `reciprocity`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** `[f, err] = ricemath.viewfactor.reciprocity(f12, a1, a2)`. With one output, `f = ricemath.viewfactor.reciprocity(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f12` | real scalar or array (`double` or `single`) | none | Dimensionless forward factor | finite in [0,1] |
  | `a1` | real scalar or array (`double` or `single`) | L² | Source area in L² (length for 2D) | finite and positive |
  | `a2` | real scalar or array (`double` or `single`) | L² | Target area in L² | finite and positive |

- **Result:** number, unit: none. The reverse view factor F21, from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `f12`: finite in [0,1]); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.reciprocity(0.2, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.1
  ```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### `summation_remainder`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** `[f, err] = ricemath.viewfactor.summation_remainder(known)`. With one output, `f = ricemath.viewfactor.summation_remainder(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `known` | real vector | none | Dimensionless factors | finite in [0,1], sum at most 1 |

- **Result:** number, unit: none. The view factor that remains so that all view factors add up to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `known`: finite in [0,1], sum at most 1); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  known = [0.2 0.3];
  f = ricemath.viewfactor.summation_remainder(known);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.5
  ```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### `two_surface_exchange`

- **In plain words:** How much heat do two grey surfaces exchange when they see only each other? The result is an exchange factor.
- **Call:** `[f, err] = ricemath.viewfactor.two_surface_exchange(e1, e2, a1, a2, f12)`. With one output, `f = ricemath.viewfactor.two_surface_exchange(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `a1` | real scalar or array (`double` or `single`) | L² | Area in L² | finite and positive |
  | `a2` | real scalar or array (`double` or `single`) | L² | Area in L² | finite and positive |
  | `f12` | real scalar or array (`double` or `single`) | none | Dimensionless factor | finite in (0,1], f12*a1/a2<=1 |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `e1`: finite in (0,1]); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.two_surface_exchange(0.8, 0.6, 1, 2, 0.5);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.387096774194
  ```

- **Method:** It uses the grey diffuse formula for two surfaces that see only each other.

### `reradiating_exchange`

- **In plain words:** How much heat do two grey surfaces exchange when a third wall is perfectly insulated and gives back all the heat it gets? The result is an exchange factor.
- **Call:** `[f, err] = ricemath.viewfactor.reradiating_exchange(e1, e2, a1, a2, f12)`. With one output, `f = ricemath.viewfactor.reradiating_exchange(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `a1` | real scalar or array (`double` or `single`) | L² | Area in L² | finite and positive |
  | `a2` | real scalar or array (`double` or `single`) | L² | Area in L² | finite and positive |
  | `f12` | real scalar or array (`double` or `single`) | none | Dimensionless factor | finite in (0,1], f12*a1/a2<=1 |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `e1`: finite in (0,1]); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.reradiating_exchange(0.8, 0.6, 1, 2, 0.5);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.579310344828
  ```

- **Method:** It uses the grey diffuse formula with a re-radiating wall.

### `shielded_plates_exchange`

- **In plain words:** How much heat do two large parallel grey plates exchange when you put thin radiation shields between them? The result is an exchange factor.
- **Call:** `[f, err] = ricemath.viewfactor.shielded_plates_exchange(e1, e2, e_shield, shields)`. With one output, `f = ricemath.viewfactor.shielded_plates_exchange(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | real scalar or array (`double` or `single`) | none | Dimensionless emissivity | finite in (0,1] |
  | `e_shield` | real scalar or array (`double` or `single`) | none | Dimensionless shield emissivity | finite in (0,1], even for zero shields |
  | `shields` | real scalar (whole number) | none | Dimensionless count | finite whole number in [0,65535] (wrapper limit) |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `e1`: finite in (0,1]); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.shielded_plates_exchange(0.8, 0.6, 0.1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0250521920668
  ```

- **Method:** It uses the grey diffuse formula for parallel plates with shields in series.

### `gray_enclosure_heat_flows`

- **In plain words:** What is the net heat flow out of each wall of a closed space? Give the view factors, the areas, the emissivities and the emissive power of each wall.
- **Call:** `[f, err] = ricemath.viewfactor.gray_enclosure_heat_flows(n, f, area, emissivity, eb)`. With one output, `f = ricemath.viewfactor.gray_enclosure_heat_flows(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | real scalar (whole number) | none | Dimensionless surface count | finite whole number in [1,4096] (wrapper limit) |
  | `f` | real vector of n*n numbers, row by row | none | Dimensionless n-by-n factors | finite in [0,1], row sums within 2^-10 of 1 |
  | `area` | real vector of n numbers | L² | n areas | finite and positive in L² |
  | `emissivity` | real vector of n numbers | none | n dimensionless emissivities | finite in (0,1] |
  | `eb` | real vector of n numbers | power per area | n emissive powers per area | finite and nonnegative |

- **Result:** column vector of n numbers, unit: area times emissive power per area (W when area is m² and `eb` is W/m²). The net heat flow out of each surface. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `n`: finite whole number in [1,4096] (wrapper limit)); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number; for a singular system of equations also. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = [0.2 0.8 0.8 0.2];
  area = [1 1];
  emissivity = [0.8 0.8];
  eb = [100 200];
  f = ricemath.viewfactor.gray_enclosure_heat_flows(2, f, area, emissivity, eb);
  fprintf('%.12g\n', f);
  ```

  ```text
  -57.1428571429
  57.1428571429
  ```

- **Method:** It solves the linear equations of the net radiation method for a grey diffuse enclosure.

### `sphere_to_coaxial_disk`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** `[f, err] = ricemath.viewfactor.sphere_to_coaxial_disk(r, h)`. With one output, `f = ricemath.viewfactor.sphere_to_coaxial_disk(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Disk radius in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.sphere_to_coaxial_disk(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0527864045
  ```

- **Method:** It uses the closed form for a sphere and a coaxial disk.

### `sphere_to_rectangle_corner`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** `[f, err] = ricemath.viewfactor.sphere_to_rectangle_corner(a, b, h)`. With one output, `f = ricemath.viewfactor.sphere_to_rectangle_corner(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | real scalar or array (`double` or `single`) | L | Rectangle width in L | finite and positive |
  | `b` | real scalar or array (`double` or `single`) | L | Rectangle height in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `a`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.sphere_to_rectangle_corner(1, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0160235542122
  ```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### `concentric_spheres`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** `[f, err] = ricemath.viewfactor.concentric_spheres(r_inner, r_outer)`. With one output, `f = ricemath.viewfactor.concentric_spheres(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.concentric_spheres(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.25
  ```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### `sphere_to_parallel_rectangle_offset`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle in a plane below it, when you give the corners of the rectangle?
- **Call:** `[f, err] = ricemath.viewfactor.sphere_to_parallel_rectangle_offset(x0, x1, y0, y1, h)`. With one output, `f = ricemath.viewfactor.sphere_to_parallel_rectangle_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x0` | real scalar or array (`double` or `single`) | L | Lower x bound in L | finite |
  | `x1` | real scalar or array (`double` or `single`) | L | Upper x bound in L | finite and greater than x0 |
  | `y0` | real scalar or array (`double` or `single`) | L | Lower y bound in L | finite |
  | `y1` | real scalar or array (`double` or `single`) | L | Upper y bound in L | finite and greater than y0 |
  | `h` | real scalar or array (`double` or `single`) | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `x0`: finite); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.sphere_to_parallel_rectangle_offset(0, 1, 0, 1, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0416666666667
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `sphere_to_coaxial_annulus`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring that faces it, with the same centre line?
- **Call:** `[f, err] = ricemath.viewfactor.sphere_to_coaxial_annulus(r_inner, r_outer, h)`. With one output, `f = ricemath.viewfactor.sphere_to_coaxial_annulus(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |
  | `h` | real scalar or array (`double` or `single`) | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and nonnegative); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.sphere_to_coaxial_annulus(0.5, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0378576545727
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `sphere_to_triangle`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle.
- **Call:** `[f, err] = ricemath.viewfactor.sphere_to_triangle(p0, p1, p2)`. With one output, `f = ricemath.viewfactor.sphere_to_triangle(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p0` | real vector of 3 numbers | L | Three finite coordinates in L | nondegenerate plane clear of origin |
  | `p1` | real vector of 3 numbers | L | Three finite coordinates in L | nondegenerate plane clear of origin |
  | `p2` | real vector of 3 numbers | L | Three finite coordinates in L | nondegenerate plane clear of origin |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `p0`: nondegenerate plane clear of origin); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  p0 = [0 0 1];
  p1 = [1 0 1];
  p2 = [0 1 1];
  f = ricemath.viewfactor.sphere_to_triangle(p0, p1, p2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.0270433619923
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `crossed_strings`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** `[f, err] = ricemath.viewfactor.crossed_strings(crossed, uncrossed, w1)`. With one output, `f = ricemath.viewfactor.crossed_strings(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `crossed` | real scalar or array (`double` or `single`) | L | Crossed string length sum in L | finite and positive |
  | `uncrossed` | real scalar or array (`double` or `single`) | L | Uncrossed string length sum in L | finite and positive |
  | `w1` | real scalar or array (`double` or `single`) | L | Source width in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `crossed`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.crossed_strings(5, 3, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.5
  ```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### `parallel_strips`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** `[f, err] = ricemath.viewfactor.parallel_strips(w, h)`. With one output, `f = ricemath.viewfactor.parallel_strips(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | real scalar or array (`double` or `single`) | L | Width in L | finite and positive |
  | `h` | real scalar or array (`double` or `single`) | L | Perpendicular gap in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `w`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.parallel_strips(1, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.414213562373
  ```

- **Method:** It uses the closed form for two equal, directly opposed strips.

### `strips_common_edge`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** `[f, err] = ricemath.viewfactor.strips_common_edge(w1, w2, angle)`. With one output, `f = ricemath.viewfactor.strips_common_edge(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | real scalar or array (`double` or `single`) | L | Source width in L | finite and positive |
  | `w2` | real scalar or array (`double` or `single`) | L | Target width in L | finite and positive |
  | `angle` | real scalar or array (`double` or `single`) | radian | Included angle in radians | finite and strictly between 0 and pi |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `w1`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.strips_common_edge(1, 1, 1.5);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.318361239977
  ```

- **Method:** It uses the closed form for two strips with a common edge.

### `parallel_strips_offset`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** `[f, err] = ricemath.viewfactor.parallel_strips_offset(w1, w2, s, h)`. With one output, `f = ricemath.viewfactor.parallel_strips_offset(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | real scalar or array (`double` or `single`) | L | Source width in L | finite and positive |
  | `w2` | real scalar or array (`double` or `single`) | L | Target width in L | finite and positive |
  | `s` | real scalar or array (`double` or `single`) | L | Offset between strip starts in L | finite |
  | `h` | real scalar or array (`double` or `single`) | L | Perpendicular gap in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `w1`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.parallel_strips_offset(1, 1, 0.5, 1);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.342370824491
  ```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### `parallel_cylinders`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** `[f, err] = ricemath.viewfactor.parallel_cylinders(r, d)`. With one output, `f = ricemath.viewfactor.parallel_cylinders(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and positive |
  | `d` | real scalar or array (`double` or `single`) | L | Axis separation in L | finite and at least 2*r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.parallel_cylinders(1, 3);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.110695969632
  ```

- **Method:** It uses the closed form for two equal cylinders.

### `concentric_cylinders`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** `[f, err] = ricemath.viewfactor.concentric_cylinders(r_inner, r_outer)`. With one output, `f = ricemath.viewfactor.concentric_cylinders(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | real scalar or array (`double` or `single`) | L | Inner radius in L | finite and positive |
  | `r_outer` | real scalar or array (`double` or `single`) | L | Outer radius in L | finite and greater than r_inner |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r_inner`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.concentric_cylinders(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.5
  ```

- **Method:** It is the ratio of the two radii.

### `plane_to_tube_row`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** `[f, err] = ricemath.viewfactor.plane_to_tube_row(d, s)`. With one output, `f = ricemath.viewfactor.plane_to_tube_row(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | real scalar or array (`double` or `single`) | L | Tube diameter in L | finite and positive |
  | `s` | real scalar or array (`double` or `single`) | L | Center pitch in L | finite and at least d |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `d`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.plane_to_tube_row(1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.657573371814
  ```

- **Method:** It uses the closed form for one pitch of a tube row.

### `strip_to_cylinder`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** `[f, err] = ricemath.viewfactor.strip_to_cylinder(r, b1, b2, c)`. With one output, `f = ricemath.viewfactor.strip_to_cylinder(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | real scalar or array (`double` or `single`) | L | Radius in L | finite and positive |
  | `b1` | real scalar or array (`double` or `single`) | L | Start coordinate from axis projection in L | finite |
  | `b2` | real scalar or array (`double` or `single`) | L | End coordinate in L | finite and greater than b1 |
  | `c` | real scalar or array (`double` or `single`) | L | Axis-to-plane distance in L | finite and greater than r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.strip_to_cylinder(1, 0, 1, 2);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.463647609001
  ```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### `parallel_cylinders_unequal`

- **In plain words:** How much of the radiation that leaves one long round rod lands on a second long rod of a different radius, when the rods are parallel?
- **Call:** `[f, err] = ricemath.viewfactor.parallel_cylinders_unequal(r1, r2, d)`. With one output, `f = ricemath.viewfactor.parallel_cylinders_unequal(...)`.
- **Inputs:** real dense numeric arrays. Scalars are broadcast. The result is `single` if any input is `single`.

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | real scalar or array (`double` or `single`) | L | Source radius in L | finite and positive |
  | `r2` | real scalar or array (`double` or `single`) | L | Target radius in L | finite and positive |
  | `d` | real scalar or array (`double` or `single`) | L | Axis separation in L | finite and at least r1+r2 |

- **Result:** number, unit: none. The view factor: a number from 0 to 1. In `single` precision the result is `single`.
- **Errors:** `ricemath:viewfactor:invalid_input`: an input is not a finite number or breaks a limit in the table (for example `r1`: finite and positive); the message names the first bad input; correct that input. `ricemath:viewfactor:no_value`: the inputs are valid but the result is not a finite number. Catch it with `try`/`catch` and read `e.identifier`, or use the second output.
- **Example:**

  ```matlab
  f = ricemath.viewfactor.parallel_cylinders_unequal(1, 2, 4);
  fprintf('%.12g\n', f);
  ```

  ```text
  0.169384459415
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

## Errors

A call has two forms:

- One output: `f = ricemath.viewfactor.coaxial_disks(-1, 1, 1)`. A bad input throws an error. Its identifier is `ricemath:viewfactor:<kind>`, for example `ricemath:viewfactor:invalid_input`. The message says which input is bad and why.
- Two outputs: `[f, err] = ...`. On an error, `f` is empty and `err` is a struct. On success, `err` is empty. The fields of `err` are `kind_name`, `status`, `code`, `set`, `message`, `field` and `reason`. Some kinds add `expected`, `found`, `index`, `expected_value` and `found_value`.

The two kinds are:

| Identifier | Cause | What to correct |
| --- | --- | --- |
| `ricemath:viewfactor:invalid_input` | An input is not finite, is outside its limits, or has a wrong class or size (for example a complex array, or vectors of unequal length). | Read the message. Correct the input that it names. |
| `ricemath:viewfactor:no_value` | The inputs are valid but the result is not a finite number. | Change the geometry. |

Catch an error like this:

```matlab
try
    f = ricemath.viewfactor.coaxial_disks(-1, 1, 1);
catch e
    disp(e.identifier);
end
```

## Numbers with an uncertainty

Plain calls do not change: the same arguments, the same return type, the same result bits and the same errors. Use this section only when you measured an input and want its uncertainty in the result.

To change a plain call into an uncertain call, replace a number with a scalar struct that has the fields `value` and `std_dev`. Give one struct for each measured number, in the order of the plain call. A plain number in the same call counts as exact. The two calls side by side:

```matlab
% Plain call: a number.
f = ricemath.viewfactor.cylinder_end_to_end(1, 2);

% Uncertain call: the same call, with a struct for each measured number.
r = ricemath.viewfactor.cylinder_end_to_end(struct('value', 1, 'std_dev', 0.01), ...
                                            struct('value', 2, 'std_dev', 0.02));
printf('%.6f +/- %.6f\n', r.value, r.std_dev);
```

The result is a struct with `value` (the bits of the plain result), `std_dev`, `gradient` (the partial derivatives, one for each input in the order of the plain call; a rectangle gives `x0 x1 y0 y1`) and `unavailable` (a struct that maps an output name to its reason; it is empty when the call has one output, because an unavailable single output is an error). The inputs count as independent. If they are not, the variance is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i, j)`: take `g` from `gradient`, `u` from your `std_dev` values and `r` from your correlation matrix, and calculate it yourself.

A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`. An array of structs gives an error. A nominal value outside the range gives the error of the plain call. A call within 2 standard deviations of a limit gives the full result and a warning with the identifier `ricemath:viewfactor:near_limit` and the name of the input. A result that is not available gives the error `ricemath:viewfactor:no_value` with the reason. The function `perpendicular_rectangles_offset` has no uncertain form yet.

An `Uncertain` value of the RiceMath uncertain library is a handle in a plain double in MATLAB. The package cannot recognize it, and does not try to; give a struct with `value` and `std_dev` instead.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Number types

- Inputs are real dense numeric arrays. Scalars are broadcast against arrays.
- The result is `double`. It is `single` if any input is `single`. Then the library uses its single-precision code, and the result has about 7 digits.
- A rectangle is a scalar struct with the fields `x0`, `x1`, `y0` and `y1`.
- Complex, sparse and integer inputs are not accepted.

**MATLAB and Octave differ in these points:** the build command (`mex` for MATLAB, `mkoctfile --mex` for Octave); the Octave package install with `pkg`; and the test run (the repository runs its tests with Octave only).

## Accuracy

The validation report compares the functions of the Rust core that have reference rows with reference values that mpmath calculates with 70 digits. The 26 functions of the first release have 1,063 rows for each precision. The report is in [docs/validation-report.json](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json). Each MATLAB and Octave call returns the same bits as the Rust core for the same inputs, in `double` and in `single`. A replay test compares the bits of every test row.

## Release notes

No release of the MATLAB and Octave package exists. It is in this repository and in no package registry. The library releases below use the same core. Newest first:

- JavaScript and TypeScript 0.1.1 (2026-12-12): first release of the npm package `@ricemath/viewfactor`, with all 45 functions.
- Python 0.1.1 (2026-12-11): first release of the PyPI package `pyrmathviewfactor`.
- Rust 0.1.1 (2026-12-08): the README explains the library for a user. The functions are the same as in 0.1.0.
- Rust 0.1.0 (2026-12-08): first release of the crate `ricemath-viewfactor` on crates.io.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-viewfactor/blob/main/CHANGELOG.md).

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-viewfactor/issues).

Not in this language: concentric_spheres_batch, reciprocity_batch, two_surface_exchange_batch, batch_kernel

The batch functions are in the Rust library only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-viewfactor/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

This part is for maintainers.

The folder `matlab/` binds every function of the C library (`docs/c-api.md`) to MATLAB and Octave through one MEX gateway.

### Build checks

The gate does not run the MATLAB build, because it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

### C exports

| C export | MATLAB call | Arguments | Result |
| --- | --- | --- | --- |
| `rm_viewfactor_annulus_to_coaxial_annulus` | `annulus_to_coaxial_annulus` | `r1_inner, r1_outer, r2_inner, r2_outer, h` | view factor |
| `rm_viewfactor_annulus_to_coaxial_disk` | `annulus_to_coaxial_disk` | `r_inner, r_outer, r2, h` | view factor |
| `rm_viewfactor_coaxial_cylinders_inner_to_outer` | `coaxial_cylinders_inner_to_outer` | `r_inner, r_outer, l` | view factor |
| `rm_viewfactor_coaxial_cylinders_outer_to_end` | `coaxial_cylinders_outer_to_end` | `r_inner, r_outer, l` | view factor |
| `rm_viewfactor_coaxial_cylinders_outer_to_inner` | `coaxial_cylinders_outer_to_inner` | `r_inner, r_outer, l` | view factor |
| `rm_viewfactor_coaxial_cylinders_outer_to_self` | `coaxial_cylinders_outer_to_self` | `r_inner, r_outer, l` | view factor |
| `rm_viewfactor_coaxial_disks` | `coaxial_disks` | `r1, r2, h` | view factor |
| `rm_viewfactor_concentric_cylinders` | `concentric_cylinders` | `r_inner, r_outer` | view factor |
| `rm_viewfactor_concentric_spheres` | `concentric_spheres` | `r_inner, r_outer` | view factor |
| `rm_viewfactor_cone_lateral_to_base` | `cone_lateral_to_base` | `half_angle` | view factor |
| `rm_viewfactor_cone_lateral_to_lateral` | `cone_lateral_to_lateral` | `half_angle` | view factor |
| `rm_viewfactor_crossed_strings` | `crossed_strings` | `crossed, uncrossed, w1` | view factor |
| `rm_viewfactor_cylinder_end_to_end` | `cylinder_end_to_end` | `r, h` | view factor |
| `rm_viewfactor_cylinder_end_to_side` | `cylinder_end_to_side` | `r, h` | view factor |
| `rm_viewfactor_cylinder_side_to_end` | `cylinder_side_to_end` | `r, h` | view factor |
| `rm_viewfactor_cylinder_side_to_self` | `cylinder_side_to_self` | `r, h` | view factor |
| `rm_viewfactor_disk_to_coaxial_annulus` | `disk_to_coaxial_annulus` | `r1, r_inner, r_outer, h` | view factor |
| `rm_viewfactor_element_to_coaxial_disk` | `element_to_coaxial_disk` | `r, h` | view factor |
| `rm_viewfactor_element_to_parallel_annulus_offset` | `element_to_parallel_annulus_offset` | `r_inner, r_outer, h, e` | view factor |
| `rm_viewfactor_element_to_parallel_disk_offset` | `element_to_parallel_disk_offset` | `r, h, e` | view factor |
| `rm_viewfactor_element_to_parallel_rectangle` | `element_to_parallel_rectangle` | `a, b, c` | view factor |
| `rm_viewfactor_element_to_parallel_rectangle_offset` | `element_to_parallel_rectangle_offset` | `x0, x1, y0, y1, c` | view factor |
| `rm_viewfactor_element_to_perpendicular_rectangle` | `element_to_perpendicular_rectangle` | `a, b, c` | view factor |
| `rm_viewfactor_element_to_perpendicular_rectangle_offset` | `element_to_perpendicular_rectangle_offset` | `d, y0, y1, z0, z1` | view factor |
| `rm_viewfactor_element_to_sphere` | `element_to_sphere` | `r, d` | view factor |
| `rm_viewfactor_frustum_end_to_lateral` | `frustum_end_to_lateral` | `r_end, r_other, h` | view factor |
| `rm_viewfactor_frustum_lateral_to_end` | `frustum_lateral_to_end` | `r_end, r_other, h` | view factor |
| `rm_viewfactor_frustum_lateral_to_lateral` | `frustum_lateral_to_lateral` | `r1, r2, h` | view factor |
| `rm_viewfactor_gray_enclosure_heat_flows` | `gray_enclosure_heat_flows` | `n, f, area, emissivity, eb` | heat flow vector |
| `rm_viewfactor_parallel_cylinders` | `parallel_cylinders` | `r, d` | view factor |
| `rm_viewfactor_parallel_cylinders_unequal` | `parallel_cylinders_unequal` | `r1, r2, d` | view factor |
| `rm_viewfactor_parallel_rectangles` | `parallel_rectangles` | `a, b, c` | view factor |
| `rm_viewfactor_parallel_rectangles_offset` | `parallel_rectangles_offset` | `r1, r2, z` (rectangle structs) | view factor |
| `rm_viewfactor_parallel_strips` | `parallel_strips` | `w, h` | view factor |
| `rm_viewfactor_parallel_strips_offset` | `parallel_strips_offset` | `w1, w2, s, h` | view factor |
| `rm_viewfactor_polygon_view_factor` | `polygon_view_factor` | `a, b, flat_tol, rel_tol, max_depth, max_leaves` (3-by-N corner lists) | `[f_ab; f_ba; area_a; area_b; error_estimate]` |
| `rm_viewfactor_perpendicular_rectangles` | `perpendicular_rectangles` | `w, h, l` | view factor |
| `rm_viewfactor_perpendicular_rectangles_offset` | `perpendicular_rectangles_offset` | `r1, r2` (rectangle structs) | view factor |
| `rm_viewfactor_plane_to_tube_row` | `plane_to_tube_row` | `d, s` | view factor |
| `rm_viewfactor_reciprocity` | `reciprocity` | `f12, a1, a2` | view factor |
| `rm_viewfactor_reradiating_exchange` | `reradiating_exchange` | `e1, e2, a1, a2, f12` | exchange factor |
| `rm_viewfactor_shielded_plates_exchange` | `shielded_plates_exchange` | `e1, e2, e_shield, shields` | exchange factor |
| `rm_viewfactor_sphere_to_coaxial_annulus` | `sphere_to_coaxial_annulus` | `r_inner, r_outer, h` | view factor |
| `rm_viewfactor_sphere_to_coaxial_disk` | `sphere_to_coaxial_disk` | `r, h` | view factor |
| `rm_viewfactor_sphere_to_parallel_rectangle_offset` | `sphere_to_parallel_rectangle_offset` | `x0, x1, y0, y1, h` | view factor |
| `rm_viewfactor_sphere_to_rectangle_corner` | `sphere_to_rectangle_corner` | `a, b, h` | view factor |
| `rm_viewfactor_sphere_to_triangle` | `sphere_to_triangle` | `p0, p1, p2` (3-vectors) | view factor |
| `rm_viewfactor_strip_to_cylinder` | `strip_to_cylinder` | `r, b1, b2, c` | view factor |
| `rm_viewfactor_strips_common_edge` | `strips_common_edge` | `w1, w2, angle` | view factor |
| `rm_viewfactor_summation_remainder` | `summation_remainder` | `known` (vector) | remaining view factor |
| `rm_viewfactor_two_surface_exchange` | `two_surface_exchange` | `e1, e2, a1, a2, f12` | exchange factor |

### Lint and tests

The gate runs these steps:

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) on `matlab/`.
- The C lint of the gateway `matlab/src/mex_core.c`.
- `python3 -I tools/matlab/gen_mex.py --check`: the generated files match the C header.
- Every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`: the replay of the fixture rows,
  the error forms, the document and the package.

An exception to a style rule is the comment `mh:ignore_style -- <reason>`, and an exception to a
metric is `pragma Justify(mh_metric, "<metric>", "<reason>");`. The reason is required.


The test `matlab/tests/test_docs.m` runs the Quick start program and the example of each function section, and compares the output with the page.
