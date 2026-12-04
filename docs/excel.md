# Excel add-in

The Office.js add-in calls the Rust WebAssembly module through the JavaScript wrapper.
It provides worksheet functions in the `VIEWFACTOR` namespace.

## Status

All five Office.js parts are present: bindings, error adaptation, fixture replay,
metadata and runtime build, and this document with its checked example. Nothing is published:
there is no AppSource listing or npm release. The XLL chain follows this Office.js chain.
The package is private. Sideloading and checks in a real Excel host remain owner steps.

## Functions

Use `=VIEWFACTOR.<ID>(...)`. All calculations use double precision (`f64`); there is no
single-precision worksheet interface. View factors and exchange factors are dimensionless.
`GRAY_ENCLOSURE_HEAT_FLOWS` returns a column of net outward heat flows, in area times
emissive-power-per-area units (for example W when area is m² and `eb` is W/m²).

In the table, L means one consistent length unit for the entire call; areas use L²
(length L for a 2D reciprocity call). Angles are radians. Every numeric input must be finite.
“Positive” means greater than zero and “nonnegative” includes zero. Arguments are in call order.
Ranges are Excel cell ranges read row by row, with the specified number of entries.
For example, `=VIEWFACTOR.SUMMATION_REMAINDER(A1:B1)` uses two known view factors.
The sphere-to-plane functions require the sphere to be clear of the target plane;
the sphere radius cancels and is not an argument.

| Excel name | Arguments, units and ranges | Rust function |
| --- | --- | --- |
| `VIEWFACTOR.CYLINDER_END_TO_END` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `cylinder_enclosure::cylinder_end_to_end` |
| `VIEWFACTOR.CYLINDER_END_TO_SIDE` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `cylinder_enclosure::cylinder_end_to_side` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_END` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `cylinder_enclosure::cylinder_side_to_end` |
| `VIEWFACTOR.CYLINDER_SIDE_TO_SELF` | `r`: Radius in L; finite and greater than zero.<br>`h`: Axial height in L; finite and greater than zero. | `cylinder_enclosure::cylinder_side_to_self` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `cylinder_enclosure::coaxial_cylinders_outer_to_inner` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `cylinder_enclosure::coaxial_cylinders_inner_to_outer` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `cylinder_enclosure::coaxial_cylinders_outer_to_self` |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`l`: Common axial length in L; finite and positive. | `cylinder_enclosure::coaxial_cylinders_outer_to_end` |
| `VIEWFACTOR.COAXIAL_DISKS` | `r1`: Source radius in L; finite and positive.<br>`r2`: Target radius in L; finite and positive.<br>`h`: Plane separation in L; finite and positive. | `disk_pairs::coaxial_disks` |
| `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS` | `r1`: Source radius in L; finite and positive.<br>`r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Plane separation in L; finite and positive. | `disk_pairs::disk_to_coaxial_annulus` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK` | `r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`r2`: Target radius in L; finite and positive.<br>`h`: Plane separation in L; finite and positive. | `disk_pairs::annulus_to_coaxial_disk` |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS` | `r1_inner`: Source inner radius in L; finite and nonnegative.<br>`r1_outer`: Source outer radius in L; finite and greater than r1_inner.<br>`r2_inner`: Target inner radius in L; finite and nonnegative.<br>`r2_outer`: Target outer radius in L; finite and greater than r2_inner.<br>`h`: Plane separation in L; finite and positive. | `disk_pairs::annulus_to_coaxial_annulus` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE` | `a`: Target width in L; finite and positive.<br>`b`: Target height in L; finite and positive.<br>`c`: Plane distance in L; finite and positive. | `element_views::element_to_parallel_rectangle` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE` | `a`: Target width in L; finite and positive.<br>`b`: Target height in L; finite and positive.<br>`c`: Plane distance in L; finite and positive. | `element_views::element_to_perpendicular_rectangle` |
| `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK` | `r`: Disk radius in L; finite and positive.<br>`h`: Normal distance in L; finite and positive. | `element_views::element_to_coaxial_disk` |
| `VIEWFACTOR.ELEMENT_TO_SPHERE` | `r`: Sphere radius in L; finite and positive.<br>`d`: Center distance in L; finite and greater than r. | `element_views::element_to_sphere` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET` | `x0`: Lower x bound in L; finite.<br>`x1`: Upper x bound, greater than x0 in L; finite.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound, greater than y0 in L; finite.<br>`c`: Plane height in L; finite and positive. | `element_views::element_to_parallel_rectangle_offset` |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET` | `d`: Plane distance in L; finite and positive.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound, greater than y0 in L; finite.<br>`z0`: Lower z bound in L; finite and nonnegative.<br>`z1`: Upper z bound, greater than z0 in L; finite. | `element_views::element_to_perpendicular_rectangle_offset` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET` | `r`: Disk radius in L; finite and positive.<br>`h`: Plane height in L; finite and positive.<br>`e`: Axis offset in L; finite and nonnegative. | `element_views::element_to_parallel_disk_offset` |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Plane height in L; finite and positive.<br>`e`: Axis offset in L; finite and nonnegative. | `element_views::element_to_parallel_annulus_offset` |
| `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET` | `r1`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1.<br>`r2`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1.<br>`z`: Plane separation in L; finite and positive. | `offset_rectangles::parallel_rectangles_offset` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET` | `r1`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z.<br>`r2`: Range read row by row: x0,x1,y0,y1 in L; finite, x0<x1, y0<y1. x0>=0; r2 x denotes z. | `offset_rectangles::perpendicular_rectangles_offset` |
| `VIEWFACTOR.PARALLEL_RECTANGLES` | `a`: Width in L; finite and positive.<br>`b`: Height in L; finite and positive.<br>`c`: Plane separation in L; finite and positive. | `rectangle_pairs::parallel_rectangles` |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES` | `w`: Source width in L; finite and positive.<br>`h`: Target height in L; finite and positive.<br>`l`: Common edge length in L; finite and positive. | `rectangle_pairs::perpendicular_rectangles` |
| `VIEWFACTOR.RECIPROCITY` | `f12`: Dimensionless forward factor; finite in [0,1].<br>`a1`: Source area in L² (length for 2D); finite and positive.<br>`a2`: Target area in L²; finite and positive. | `relations::reciprocity` |
| `VIEWFACTOR.SUMMATION_REMAINDER` | `known`: Dimensionless factors read row by row; finite in [0,1], sum at most 1. | `relations::summation_remainder` |
| `VIEWFACTOR.TWO_SURFACE_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`a1`: Area in L²; finite and positive.<br>`a2`: Area in L²; finite and positive.<br>`f12`: Dimensionless factor; finite in (0,1], f12*a1/a2<=1. | `relations::two_surface_exchange` |
| `VIEWFACTOR.RERADIATING_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`a1`: Area in L²; finite and positive.<br>`a2`: Area in L²; finite and positive.<br>`f12`: Dimensionless factor; finite in (0,1], f12*a1/a2<=1. | `relations::reradiating_exchange` |
| `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE` | `e1`: Dimensionless emissivity; finite in (0,1].<br>`e2`: Dimensionless emissivity; finite in (0,1].<br>`e_shield`: Dimensionless shield emissivity; finite in (0,1], even for zero shields.<br>`shields`: Dimensionless count; finite whole number in [0,65535] (wrapper limit). | `relations::shielded_plates_exchange` |
| `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS` | `n`: Dimensionless surface count; finite whole number in [1,4096] (wrapper limit).<br>`f`: Dimensionless n-by-n factors read row by row; finite in [0,1], row sums within 2^-10 of 1.<br>`area`: n areas read row by row; finite and positive in L².<br>`emissivity`: n dimensionless emissivities read row by row; finite in (0,1].<br>`eb`: n emissive powers per area read row by row; finite and nonnegative. | `relations::gray_enclosure_heat_flows` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK` | `r`: Disk radius in L; finite and positive.<br>`h`: Center-to-plane distance in L; finite and positive. | `sphere_views::sphere_to_coaxial_disk` |
| `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER` | `a`: Rectangle width in L; finite and positive.<br>`b`: Rectangle height in L; finite and positive.<br>`h`: Center-to-plane distance in L; finite and positive. | `sphere_views::sphere_to_rectangle_corner` |
| `VIEWFACTOR.CONCENTRIC_SPHERES` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner. | `sphere_views::concentric_spheres` |
| `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET` | `x0`: Lower x bound in L; finite.<br>`x1`: Upper x bound in L; finite and greater than x0.<br>`y0`: Lower y bound in L; finite.<br>`y1`: Upper y bound in L; finite and greater than y0.<br>`h`: Center-to-plane distance in L; finite and positive. | `sphere_views::sphere_to_parallel_rectangle_offset` |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS` | `r_inner`: Inner radius in L; finite and nonnegative.<br>`r_outer`: Outer radius in L; finite and greater than r_inner.<br>`h`: Center-to-plane distance in L; finite and positive. | `sphere_views::sphere_to_coaxial_annulus` |
| `VIEWFACTOR.SPHERE_TO_TRIANGLE` | `p0`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin.<br>`p1`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin.<br>`p2`: Three finite coordinates in L read row by row; nondegenerate plane clear of origin. | `sphere_views::sphere_to_triangle` |
| `VIEWFACTOR.CROSSED_STRINGS` | `crossed`: Crossed string length sum in L; finite and positive.<br>`uncrossed`: Uncrossed string length sum in L; finite and positive.<br>`w1`: Source width in L; finite and positive. | `strips_2d::crossed_strings` |
| `VIEWFACTOR.PARALLEL_STRIPS` | `w`: Width in L; finite and positive.<br>`h`: Perpendicular gap in L; finite and positive. | `strips_2d::parallel_strips` |
| `VIEWFACTOR.STRIPS_COMMON_EDGE` | `w1`: Source width in L; finite and positive.<br>`w2`: Target width in L; finite and positive.<br>`angle`: Included angle in radians; finite and strictly between 0 and pi. | `strips_2d::strips_common_edge` |
| `VIEWFACTOR.PARALLEL_STRIPS_OFFSET` | `w1`: Source width in L; finite and positive.<br>`w2`: Target width in L; finite and positive.<br>`s`: Offset between strip starts in L; finite.<br>`h`: Perpendicular gap in L; finite and positive. | `strips_2d::parallel_strips_offset` |
| `VIEWFACTOR.PARALLEL_CYLINDERS` | `r`: Radius in L; finite and positive.<br>`d`: Axis separation in L; finite and at least 2*r. | `tubes_2d::parallel_cylinders` |
| `VIEWFACTOR.CONCENTRIC_CYLINDERS` | `r_inner`: Inner radius in L; finite and positive.<br>`r_outer`: Outer radius in L; finite and greater than r_inner. | `tubes_2d::concentric_cylinders` |
| `VIEWFACTOR.PLANE_TO_TUBE_ROW` | `d`: Tube diameter in L; finite and positive.<br>`s`: Center pitch in L; finite and at least d. | `tubes_2d::plane_to_tube_row` |
| `VIEWFACTOR.STRIP_TO_CYLINDER` | `r`: Radius in L; finite and positive.<br>`b1`: Start coordinate from axis projection in L; finite.<br>`b2`: End coordinate in L; finite and greater than b1.<br>`c`: Axis-to-plane distance in L; finite and greater than r. | `tubes_2d::strip_to_cylinder` |
| `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL` | `r1`: Source radius in L; finite and positive.<br>`r2`: Target radius in L; finite and positive.<br>`d`: Axis separation in L; finite and at least r1+r2. | `tubes_2d::parallel_cylinders_unequal` |

`RECIPROCITY` also requires the reverse factor to be at most one; `CROSSED_STRINGS`
requires its resulting factor to lie in [0,1]. The core allows rounding tolerance for
summation and reciprocity. Rectangle ranges each hold four entries `(x0,x1,y0,y1)`;
for perpendicular rectangles, the second rectangle's x bounds describe z.
Triangle vertex ranges each hold three coordinates; the plane must be nondegenerate
and clear of the origin. Enclosure inputs require n² factors and n entries in each
other range, with reciprocity between areas and factors supplied by the caller; a singular system gives no value.

## Errors

| Failure | Cell |
| --- | --- |
| Core `InvalidInput` or `NoValue` (wrapper `invalid_input` or `no_value`) | `#NUM!` |
| Other wrapper failures, including `bad_call`, wrong argument counts, and invalid integer counts | `#VALUE!` |

The runtime passes the wrapper message to `CustomFunctions.Error`. Hover over an error cell
in Excel to see the message, including the argument name and reason when available.
For example, a zero cylinder radius produces `#NUM!` with the message shown below.
`shields` must be a whole number from 0 to 65535 and `n` a whole number from 1 to 4096;
the binding rejects invalid counts with `#VALUE!` before calling Rust.
The adapter reserves `#N/A` but currently maps no wrapper failure to it.
Unrelated JavaScript exceptions are rethrown; initialization and fetch failures are not
converted by the wrapper error mapping.

## How it works

The manifest selects the shared runtime page `excel/src/functions.html` with a long lifetime.
The page loads Office.js and `register.js`. After `Office.onReady`, registration fetches the
wasm module beside the script, calls `load` and `setEngine`, installs the Excel error factory,
and associates each metadata id with its TypeScript function.

`excel/generated/functions.json` is generated from the JSDoc in `excel/src/functions.ts` by
`node excel/tools/addin.mjs functions-json`. The gate checks it with `--check`; do not edit it
by hand. The manifest advertises the `VIEWFACTOR` namespace and the metadata URL.
TypeScript bindings flatten ranges and call only the wrapper's `f64` members. The wrapper
passes arguments to the Rust `wasm/` ABI; the core calculates results with `libm`.
See [the WebAssembly document](wasm.md) for the ABI and wrapper details.

## Build and sideload

These are **owner steps**, not Excel sideload actions performed by the gate. Use an Excel
host that supports the manifest's `CustomFunctionsRuntime` and `SharedRuntime` requirements.

1. Install the Rust `wasm32-unknown-unknown` target and the host JavaScript tools below.
   Build the module and copy it to the location the add-in builder uses:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm target/wasm/
   ```

2. Put the host tools' `node_modules/.bin` directory on PATH, then build:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build compiles TypeScript, copies the manifest, page, metadata and JavaScript wrapper,
   and copies the wasm module when present. A missing module prints a skip; sideloading requires it.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, using a certificate trusted by
   the Excel host. The manifest URLs are placeholders for local sideloading, not a hosted service.
   Preserve the output directory layout so the page, metadata, script and wasm URLs resolve.
4. In Excel use **Insert > Add-ins > Upload My Add-in**, and select
   `target/excel/dist/manifest.xml`. Try a formula from the example below. The owner checks
   the host's upload support and any policy restrictions.
5. The online `office-addin-manifest validate target/excel/dist/manifest.xml` command is an
   owner check, separate from the offline gate. It needs the owner's manifest validation tool
   and network access. The gate's local manifest check does not replace that check.

## Lint and tests

The owner installs host tools outside the repository:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix. The add-in has no runtime npm dependency.
Node must support erasable TypeScript (`--experimental-strip-types`); tests use `node:test`
and do not require Excel. No npm installation runs in the gate.

Run `nice -n 10 tools/gate.sh`. Its Excel steps check generated metadata, run strict TypeScript
checking, ESLint with typescript-eslint strict rules, the lint exception policy and Prettier,
validate the local manifest, run all `excel/tests/*.test.ts` over the built wasm module,
and build `target/excel/dist`. Optional tools or targets that are absent print explicit skips.
A successful gate ends with `GATE GREEN`.

The only lint exception form is
`// eslint-disable-next-line <rule> -- <reason>`, naming a specific rule and a reason.
TypeScript uses erasable syntax only. Keep every Excel file Prettier clean:

```sh
tsc -p excel/tsconfig.json --noEmit
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel
```

For a focused documentation check after building the wasm module:

```sh
RICEMATH_VIEWFACTOR_WASM="$PWD/target/wasm/ricemath_viewfactor_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

The gate also sets `RICEMATH_VIEWFACTOR_RESULTS` for the full suite's native fixture replay.
`docs.test.ts` checks every metadata id, document sections, the example source and actual output.
It verifies that changing any output line reports its document line number.

## Example

Run `node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_viewfactor_wasm.wasm`.
The first argument is the module path. The table uses comma argument separators; adapt these
to the worksheet locale. Numeric cells are printed with 12 significant digits. Error text after
the cell code represents its hover message, rather than additional text stored in the cell.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Value / hover message
=VIEWFACTOR.PARALLEL_RECTANGLES(1,2,3) | 0.0603313853700
=VIEWFACTOR.COAXIAL_DISKS(1,1,1) | 0.381966011250
=VIEWFACTOR.CYLINDER_END_TO_SIDE(1,2) | 0.828427124746
=VIEWFACTOR.CONCENTRIC_SPHERES(1,2) | 0.250000000000
=VIEWFACTOR.PARALLEL_STRIPS(1,1) | 0.414213562373
=VIEWFACTOR.CYLINDER_END_TO_END(0,1) | #NUM!: invalid_input (r): must be greater than 0
=VIEWFACTOR.SHIELDED_PLATES_EXCHANGE(1,1,1,0.5) | #VALUE!: bad_call (shields): invalid integer
```

```ts
import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

/** Run worksheet formulas through the same double-precision bindings as Excel. */
export async function example(modulePath: string): Promise<string> {
  setEngine(await load(await readFile(modulePath)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const rows: [string, () => number][] = [
    [
      "=VIEWFACTOR.PARALLEL_RECTANGLES(1,2,3)",
      (): number => functions.parallel_rectangles(1, 2, 3),
    ],
    ["=VIEWFACTOR.COAXIAL_DISKS(1,1,1)", (): number => functions.coaxial_disks(1, 1, 1)],
    ["=VIEWFACTOR.CYLINDER_END_TO_SIDE(1,2)", (): number => functions.cylinder_end_to_side(1, 2)],
    ["=VIEWFACTOR.CONCENTRIC_SPHERES(1,2)", (): number => functions.concentric_spheres(1, 2)],
    ["=VIEWFACTOR.PARALLEL_STRIPS(1,1)", (): number => functions.parallel_strips(1, 1)],
    ["=VIEWFACTOR.CYLINDER_END_TO_END(0,1)", (): number => functions.cylinder_end_to_end(0, 1)],
    [
      "=VIEWFACTOR.SHIELDED_PLATES_EXCHANGE(1,1,1,0.5)",
      (): number => functions.shielded_plates_exchange(1, 1, 1, 0.5),
    ],
  ];
  return (
    [
      "Formula | Value / hover message",
      ...rows.map(([formula, calculate]): string => {
        try {
          return `${formula} | ${calculate().toPrecision(12)}`;
        } catch (error) {
          if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
          return `${formula} | ${error.message}`;
        }
      }),
    ].join("\n") + "\n"
  );
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const modulePath = process.argv[2];
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  process.stdout.write(await example(modulePath));
}
```
