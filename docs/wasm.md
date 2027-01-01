# WebAssembly module and JavaScript wrapper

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


The workspace member `wasm/` builds a `WebAssembly` module with a plain C ABI (no wasm-bindgen).
It has no import. It is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, functions of `cylinder_enclosure`, `disk_pairs`, `element_views`, `offset_rectangles` | done |
| 2 | The other function numbers | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate step: types check and fixture replay | done |
| 5 | This document in full, and the example | done |

## Install from npm

```sh
npm install @ricemath/viewfactor
```

Use Node 22 or later. The package is an ES module only.
The npm page is https://www.npmjs.com/package/@ricemath/viewfactor.
The source is at https://github.com/ricemath/ricemath-viewfactor.

## Build

To build from source, the owner installs the target once: `rustup target add wasm32-unknown-unknown`. Then:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm`.

## Module ABI

Exports (all names start with `rm_viewfactor_wasm_`):

| Export | Meaning |
| --- | --- |
| `args(count) -> u32` | Size the argument list to `count` f64 values; return its address (0 if `count` is above 16777216). |
| `call(function) -> i32` | Call function number `function` in f64; return the status. |
| `call_f32(function) -> i32` | Same, but each argument is rounded to f32 first. |
| `result_ptr() -> u32`, `result_len() -> u32` | Address and length (f64 values) of the result list. |
| `error_ptr() -> u32` | Address of the detail record of the last call. |
| `function_count() -> u32` | Number of functions (51). |
| `function_name(function) -> u32` | Address of the NUL-terminated name; 0 for an unknown number. |
| `status_name(status) -> u32` | Address of the NUL-terminated status name. |
| `version() -> u32` | Address of the NUL-terminated version text. |

Call order: `args(n)`, write `n` f64 values at the address (read the address again after any call
that can grow the memory), `call(function)`, then read the status, the result list and, if the
status is not 0, the detail record. An address is valid until the next `args` call.

Record layout: the detail record is `RmViewfactorErrorDetail` of the C library (`docs/c-api.md`):
`code` i32, `set` u32, `expected` u64, `found` u64, `index` u64, `expected_value` f64,
`found_value` f64, `field` 32 bytes, `reason` 128 bytes. An integer wider than 53 bits travels as
its bit pattern in an f64 slot.

Status codes: 0 is success; 1 to 5 with the argument position in the upper bits are the C codes of a
core error; 100 (`bad_call`) is a wrong argument count, an unknown function number, a number that a
later part adds, or a list above 16777216 values. After a status other than 0 the result list is empty.

Function numbers: 0 to 25 retain the original C export order; 26 to 44 retain the
later core-function order. These functions now also have C exports. All 51 numbers are called (number 50 is the polygon function, see Polygon view factor). A number above 50 gives status 100.

| No. | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `reciprocity` | f12, a1, a2 | factor |
| 1 | `parallel_rectangles` | a, b, c | factor |
| 2 | `perpendicular_rectangles` | w, h, l | factor |
| 3 | `coaxial_disks` | r1, r2, h | factor |
| 4 | `disk_to_coaxial_annulus` | r1, r_inner, r_outer, h | factor |
| 5 | `cylinder_end_to_end` | r, h | factor |
| 6 | `cylinder_end_to_side` | r, h | factor |
| 7 | `cylinder_side_to_end` | r, h | factor |
| 8 | `cylinder_side_to_self` | r, h | factor |
| 9 | `sphere_to_coaxial_disk` | r, h | factor |
| 10 | `sphere_to_rectangle_corner` | a, b, h | factor |
| 11 | `concentric_spheres` | r_inner, r_outer | factor |
| 12 | `crossed_strings` | crossed, uncrossed, w1 | factor |
| 13 | `parallel_strips` | w, h | factor |
| 14 | `strips_common_edge` | w1, w2, angle | factor |
| 15 | `parallel_strips_offset` | w1, w2, s, h | factor |
| 16 | `parallel_cylinders` | r, d | factor |
| 17 | `concentric_cylinders` | r_inner, r_outer | factor |
| 18 | `plane_to_tube_row` | d, s | factor |
| 19 | `strip_to_cylinder` | r, b1, b2, c | factor |
| 20 | `element_to_parallel_rectangle` | a, b, c | factor |
| 21 | `element_to_perpendicular_rectangle` | a, b, c | factor |
| 22 | `element_to_coaxial_disk` | r, h | factor |
| 23 | `element_to_sphere` | r, d | factor |
| 24 | `parallel_rectangles_offset` | r1 (x0, x1, y0, y1), r2 (x0, x1, y0, y1), z | factor |
| 25 | `summation_remainder` | known (any number of f64 values) | remainder |
| 26 | `coaxial_cylinders_outer_to_inner` | r_inner, r_outer, l | factor |
| 27 | `coaxial_cylinders_inner_to_outer` | r_inner, r_outer, l | factor |
| 28 | `coaxial_cylinders_outer_to_self` | r_inner, r_outer, l | factor |
| 29 | `coaxial_cylinders_outer_to_end` | r_inner, r_outer, l | factor |
| 30 | `annulus_to_coaxial_disk` | r_inner, r_outer, r2, h | factor |
| 31 | `annulus_to_coaxial_annulus` | r1_inner, r1_outer, r2_inner, r2_outer, h | factor |
| 32 | `element_to_parallel_rectangle_offset` | x0, x1, y0, y1, c | factor |
| 33 | `element_to_perpendicular_rectangle_offset` | d, y0, y1, z0, z1 | factor |
| 34 | `element_to_parallel_disk_offset` | r, h, e | factor |
| 35 | `element_to_parallel_annulus_offset` | r_inner, r_outer, h, e | factor |
| 36 | `perpendicular_rectangles_offset` | r1 (4 values), r2 (4 values) | factor |
| 37 | `two_surface_exchange` | e1, e2, a1, a2, f12 | factor |
| 38 | `reradiating_exchange` | e1, e2, a1, a2, f12 | factor |
| 39 | `shielded_plates_exchange` | e1, e2, e_shield, shields (whole number 0 to 65535) | factor |
| 40 | `gray_enclosure_heat_flows` | n, f (n*n), area (n), emissivity (n), eb (n) | q (n values) |
| 41 | `sphere_to_parallel_rectangle_offset` | x0, x1, y0, y1, h | factor |
| 42 | `sphere_to_coaxial_annulus` | r_inner, r_outer, h | factor |
| 43 | `sphere_to_triangle` | p0, p1, p2 (3 values each) | factor |
| 44 | `parallel_cylinders_unequal` | r1, r2, d | factor |

## JavaScript wrapper

`wasm/js/viewfactor.js` is an ES module for Node 22 and browsers. It has no import and no network
use, and it computes nothing: every number comes from the module. Types are in
`wasm/js/viewfactor.d.ts` (hand-written) and in JSDoc.

Exports:

- `STATUS`: frozen object with the C kinds (`OK` 0 to `UNKNOWN_ERROR` 5) and `BAD_CALL: 100`.
- `ViewfactorError`: extends `Error`; members `status`, `code` (name of the kind), `input` (the
  `field` of the detail record), `reason`, and `detail` (a frozen object with the field names of the
  detail struct).
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns
  `version`, `exports`, `functionNames`, `f64` and `f32`. A function number is found by its name in
  `functionNames`.

Each of `f64` and `f32` has `call(name, args)` and one camelCase member per function, made from one
table of (member, function name, argument names). The views of the memory are made again after each
export call, because the memory can grow. An unknown name throws status 100 and no call is made.
A call that fails throws `ViewfactorError`. A result of one value is a number; a longer result
(`gray_enclosure_heat_flows`) is a frozen array. Array arguments are flattened in order.

The member of a function is its name in camelCase: `parallel_rectangles` is `parallelRectangles`,
`gray_enclosure_heat_flows` is `grayEnclosureHeatFlows`, and so on for all 45 functions.

```js
import { readFile } from 'node:fs/promises';
import { load, ViewfactorError } from './wasm/js/viewfactor.js';

const m = await load(await readFile('ricemath_viewfactor_wasm.wasm'));
console.log(m.f64.parallelRectangles(1, 2, 3));
try {
  m.f64.coaxialDisks(-1, 2, 1.5);
} catch (e) {
  if (e instanceof ViewfactorError) console.log(e.status, e.code, e.input);
}
```

## Polygon view factor

`polygonViewFactor(a, b, options)` gives the view factor between two flat polygons in any position, by
contour integration. It is a member of `f64` and of `f32`. Nothing between the two polygons is taken into
account.

- **Inputs:** `a` and `b` are arrays of corner points `[x, y, z]` in order, in one length unit. The front side is the side from which the corners run counterclockwise. `options` is optional: `flatTol`, `relTol`, `maxDepth` (1 to 48) and `maxLeaves`. The defaults are 1e-8, 1e-10, 40 and 2048 (`f32`: 1e-4, 1e-5, 40 and 2048).
- **Result:** a frozen object with `fAb` (from `a` to `b`), `fBa`, `areaA`, `areaB` (square of the length unit) and `errorEstimate` (absolute, for `fAb`). The view factors have no unit.
- **Errors:** `ViewfactorError` with code `invalid_input` and the input `a`, `b` or `options` for fewer than 3 corners, a value that is not finite, no area, a polygon that is not flat, or a non-convex polygon that crosses the plane of the other. Code `no_value` marks a sum that is not finite. Code `bad_call` marks an argument that is not an array.
- **Module:** the function has number 50 in the module. The call takes `n_a`, `n_b`, the four options, then the `3 n_a` and `3 n_b` coordinates, and gives five numbers. It has no `{ value, stdDev }` form (the `_u` call gives status 100). `polygon_work_len` has no export: the module makes the work memory.
- **Example:** two unit squares at distance 1 that face each other, `f64.polygonViewFactor([[0,0,0],[1,0,0],[1,1,0],[0,1,0]], [[0,0,1],[0,1,1],[1,1,1],[1,0,1]]).fAb`, give 0.19982489569838738. `wasm/tests/polygon.mjs` checks this call and the 22 rows of `tests/fixtures/polygon.tsv`; the gate runs it.

## Use from Node

Build the module (see Build), read the `.wasm` file, and pass its bytes to `load`. Then call a
member of `f64` or `f32`. A call that fails throws `ViewfactorError`. The code above shows both
cases; the full program is in the Example section.

## Rules

- One instance per thread. An instance holds one argument list and one result list; it is not safe to share.
- The module has no import. Its import list is empty.
- `f32` rounds each argument to f32 before the call; the result is the f32 value widened to a number.
- A list is at most 16777216 values; a longer list gives status 100 (`bad_call`).
- A panic in the module is a `WebAssembly.RuntimeError`, not a `ViewfactorError`.
- The package `wasm/js/package.json` is private. It is not published.

## Numbers with an uncertainty

Plain calls do not change: the same arguments, the same return type, the same result bits and the
same error messages. This section is only for readers who want to carry a standard deviation.

To change a plain call into an uncertain call, replace a number with a record `{ value, stdDev }`.
You can mix records and plain numbers; a plain number counts as exact (`stdDev` 0). The record has
the unit of its number; for a temperature, `stdDev` is a difference.

```js
// Plain call: a number.
const f = f64.parallelRectangles(1, 2, 3);
// Uncertain call: the same call, with a record for each measured number.
const g = f64.parallelRectangles({ value: 1, stdDev: 0.01 }, 2, { value: 3, stdDev: 0.03 });
// g.value is the same number as f. g.stdDev is the standard deviation of the result.
// g.gradient has one partial derivative for each input, in the order of the plain call.
```

The inputs count as independent. If two inputs are not independent, use the gradient `g.gradient`
and calculate the variance yourself: the sum over `i` and `j` of
`gradient[i] * gradient[j] * stdDev[i] * stdDev[j] * r[i][j]`, where `r` is your correlation matrix
(the identity matrix when the inputs are independent).

The result has these fields: `value`, `stdDev`, `gradient`, `warnings` (an array) and `unavailable`
(an object that maps the name of an unavailable output to the reason). When a value plus or minus 2
standard deviations leaves the range of an input, the result is complete and `warnings` holds
`near_limit: <input>`; the function also calls `console.warn`. A `stdDev` that is negative,
infinite or NaN throws an error that names `std_dev`. An output that has no correct standard
deviation throws an error with the reason, because every function has one output. An `Uncertain`
object of another library is refused, because its correlations would be lost.

## Example

`wasm/js/example.mjs` takes the path of the `.wasm` file. The gate runs it and compares its output
with the block below.

<!-- expected output of wasm/js/example.mjs -->
```text
version 0.1.2
parallelRectangles(1, 2, 3) = 0.06033138536995367
coaxialDisks(1, 1, 1) = 0.38196601125010515
cylinderEndToSide(1, 2) = 0.8284271247461901
concentricSpheres(1, 2) = 0.25
parallelStrips(1, 1) = 0.4142135623730951
error status=257 code=invalid_input input=r1 reason=must be at least 0
```
