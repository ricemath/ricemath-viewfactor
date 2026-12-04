# MATLAB and Octave

The folder `matlab/` binds every function of the C library (`docs/c-api.md`) to MATLAB and Octave
through one MEX gateway. The results have the bits of the Rust core.

## Status

Not published. There is no File Exchange upload and no package registry entry. The gate builds and
tests the binding with Octave only.

## Build with Octave

From the repository root:

```sh
cargo build --release -p ricemath-viewfactor-capi
mkdir -p target/matlab
mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_viewfactor_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_viewfactor_mex.mex
```

Then, in Octave, use the folders directly:

```sh
octave --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab')"
```

Or build and install the package. `build_pkg(out_dir, mex_file)` writes
`ricemath-viewfactor-<version>.tar.gz` under `out_dir` and writes nothing into the tree:

```sh
octave --eval "addpath('matlab/pkg'); a = build_pkg('target/pkg', 'target/matlab/ricemath_viewfactor_mex.mex'); pkg('install', '-local', a); pkg('load', 'ricemath-viewfactor')"
```

## Build with MATLAB

```sh
mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_viewfactor_capi.a -output ricemath_viewfactor_mex
```

The gate does not run this step: it needs a MATLAB licence. Running `checkcode` is an owner step (D54).

## API

Call a function as `ricemath.viewfactor.<name>(...)`. Inputs are real dense numeric arrays and are
broadcast. The result is `double`, or `single` if any input is `single`; the `single` call uses the
`_f32` export of the C library. Rectangle inputs are scalar structs with the fields `x0`, `x1`,
`y0`, `y1`. `ricemath.viewfactor.version()` returns the C library version string.

Two output forms:

- One output: a C error throws an error with the identifier `ricemath:viewfactor:<kind>`, for
  example `ricemath:viewfactor:invalid_input`. The message is the Rust `Display` text.
- Two outputs, `[out, err] = ...`: on error `out` is empty and `err` is a struct with the fields
  `kind_name`, `status`, `code`, `set`, `message`, `field` and `reason`, plus the detail fields
  `expected`, `found`, `index`, `expected_value`, `found_value` where the kind has them. On success
  `err` is empty.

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
| `rm_viewfactor_gray_enclosure_heat_flows` | `gray_enclosure_heat_flows` | `n, f, area, emissivity, eb` | heat flow vector |
| `rm_viewfactor_parallel_cylinders` | `parallel_cylinders` | `r, d` | view factor |
| `rm_viewfactor_parallel_cylinders_unequal` | `parallel_cylinders_unequal` | `r1, r2, d` | view factor |
| `rm_viewfactor_parallel_rectangles` | `parallel_rectangles` | `a, b, c` | view factor |
| `rm_viewfactor_parallel_rectangles_offset` | `parallel_rectangles_offset` | `r1, r2, z` (rectangle structs) | view factor |
| `rm_viewfactor_parallel_strips` | `parallel_strips` | `w, h` | view factor |
| `rm_viewfactor_parallel_strips_offset` | `parallel_strips_offset` | `w1, w2, s, h` | view factor |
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

## Bits

Each call returns the bits that the Rust core returns for the same inputs, for `double` and for
`single`. The replay test compares the bits of every fixture row.

## Lint and tests

The gate runs these steps:

- `miss_hit` (`mh_style`, `mh_lint`, `mh_metric --ci`) on `matlab/`.
- The C lint of the gateway `matlab/src/mex_core.c`.
- `python3 -I tools/matlab/gen_mex.py --check`: the generated files match the C header.
- Every `matlab/tests/test_*.m` through `matlab/tests/run_tests.m`: the replay of the fixture rows,
  the error forms, the document and the package.

An exception to a style rule is the comment `mh:ignore_style -- <reason>`, and an exception to a
metric is `pragma Justify(mh_metric, "<metric>", "<reason>");`. The reason is required.

## Example

The script `matlab/examples/example.m`:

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
