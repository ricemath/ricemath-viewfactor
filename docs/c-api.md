# C API

`capi/` is a thin C layer over the Rust crate: it has no formula of its own,
and each successful result has the bits of the corresponding Rust result.
It allocates nothing and keeps no state. Without the default feature `std`,
it is `no_std`. The C library is not published. Unsafe code is confined to
its C boundary; the core Rust crate forbids unsafe code.

## Build and link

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

## Names, arguments and units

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

The table lists all 45 functions exposed by this C interface. Names omit the
`rm_viewfactor_` prefix and optional `_f32` suffix; arguments omit `out` and
`detail`. Scalar arguments use the matching floating type.

| Rust module | Function | Arguments in order |
|---|---|---|
| `relations` | `reciprocity` | `f12, a1, a2` (view factor, source area, target area) |
| `relations` | `summation_remainder` | `known, known_len` (pointer, element count) |
| `rectangle_pairs` | `parallel_rectangles` | `a, b, c` (side lengths, separation) |
| `rectangle_pairs` | `perpendicular_rectangles` | `w, h, l` (widths, common edge) |
| `disk_pairs` | `coaxial_disks` | `r1, r2, h` (radii, separation) |
| `disk_pairs` | `disk_to_coaxial_annulus` | `r1, r_inner, r_outer, h` |
| `cylinder_enclosure` | `cylinder_end_to_end` | `r, h` (radius, height) |
| `cylinder_enclosure` | `cylinder_end_to_side` | `r, h` |
| `cylinder_enclosure` | `cylinder_side_to_end` | `r, h` |
| `cylinder_enclosure` | `cylinder_side_to_self` | `r, h` |
| `sphere_views` | `sphere_to_coaxial_disk` | `r, h` (disk radius, center distance) |
| `sphere_views` | `sphere_to_rectangle_corner` | `a, b, h` (sides, center height) |
| `sphere_views` | `concentric_spheres` | `r_inner, r_outer` |
| `strips_2d` | `crossed_strings` | `crossed, uncrossed, w1` (string sums, source width) |
| `strips_2d` | `parallel_strips` | `w, h` (width, separation) |
| `strips_2d` | `strips_common_edge` | `w1, w2, angle` |
| `strips_2d` | `parallel_strips_offset` | `w1, w2, s, h` (widths, offset, separation) |
| `tubes_2d` | `parallel_cylinders` | `r, d` (radius, axis distance) |
| `tubes_2d` | `concentric_cylinders` | `r_inner, r_outer` |
| `tubes_2d` | `plane_to_tube_row` | `d, s` (diameter, pitch) |
| `tubes_2d` | `strip_to_cylinder` | `r, b1, b2, c` (radius, strip bounds, axis distance) |
| `element_views` | `element_to_parallel_rectangle` | `a, b, c` (sides, separation) |
| `element_views` | `element_to_perpendicular_rectangle` | `a, b, c` |
| `element_views` | `element_to_coaxial_disk` | `r, h` (radius, separation) |
| `element_views` | `element_to_sphere` | `r, d` (radius, center distance) |
| `offset_rectangles` | `parallel_rectangles_offset` | `r1, r2, z` (rectangle pointers, separation) |
| `cylinder_enclosure` | `coaxial_cylinders_outer_to_inner`, `coaxial_cylinders_inner_to_outer`, `coaxial_cylinders_outer_to_self`, `coaxial_cylinders_outer_to_end` | `r_inner, r_outer, l` |
| `disk_pairs` | `annulus_to_coaxial_disk`; `annulus_to_coaxial_annulus` | `r_inner, r_outer, r2, h`; `r1_inner, r1_outer, r2_inner, r2_outer, h` |
| `element_views` | `element_to_parallel_rectangle_offset`, `element_to_perpendicular_rectangle_offset`, `element_to_parallel_disk_offset`, `element_to_parallel_annulus_offset` | `x0, x1, y0, y1, c`; `d, y0, y1, z0, z1`; `r, h, e`; `r_inner, r_outer, h, e` |
| `offset_rectangles` | `perpendicular_rectangles_offset` | `r1, r2` (rectangle pointers) |

| `relations` | `two_surface_exchange`, `reradiating_exchange` | `e1, e2, a1, a2, f12` |
| `relations` | `shielded_plates_exchange` | `e1, e2, e_shield, shields` (`uint32_t` count) |
| `relations` | `gray_enclosure_heat_flows` | `n, f, f_len, area, area_len, emissivity, emissivity_len, eb, eb_len, work, work_len, q, q_len` |
| `sphere_views` | `sphere_to_parallel_rectangle_offset`, `sphere_to_coaxial_annulus` | `x0, x1, y0, y1, h`; `r_inner, r_outer, h` |
| `sphere_views` | `sphere_to_triangle` | `p0, p1, p2` (each points to three coordinates) |
| `tubes_2d` | `parallel_cylinders_unequal` | `r1, r2, d` |

The enclosure solver has no scalar `out`: it writes caller-owned `work` and `q`.
Each buffer has its own element count; `n` and counts use `size_t`.
Work requires at least `n*(n+1)` elements, q exactly `n`.
Buffers must be non-null, aligned, valid for their counts, and must not overlap
mutable storage or detail. Core errors identify the corresponding C argument.
As in the core solver, work and q may be partly modified on arithmetic failure.
Triangle points need three readable elements each. Null points report their position.

## Status codes and outputs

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

## Caller-owned error details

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

## Threads and version

Calls keep no shared error state and may run concurrently without locks.
Callers provide suitable storage and synchronize any shared input or output
memory. `rm_viewfactor_version(void)` returns the core version as a static
NUL-terminated string. Its pointer and the pointer returned by
`rm_viewfactor_error_kind_name` must not be freed. These two functions and
`rm_viewfactor_error_kind` take no `detail` argument.

## Example

The C99 program [capi/examples/example.c](../capi/examples/example.c) prints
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
