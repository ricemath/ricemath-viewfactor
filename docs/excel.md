# VIEWFACTOR, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-viewfactor/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-viewfactor/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-viewfactor/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-viewfactor/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-viewfactor/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-viewfactor/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-viewfactor/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-viewfactor/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-viewfactor/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/pages/under-construction.md#vb)

`VIEWFACTOR` is the set of Excel worksheet functions of the library `ricemath-viewfactor`. When two surfaces are at different temperatures, heat travels between them as radiation. A view factor tells you how much of the radiation that leaves one surface lands on the other. It is a number from 0 (the surfaces cannot see each other) to 1 (the first surface sees only the second one). This library gives that number for many common shapes, such as plates, pipes, balls and boxes. Engineers use it to design ovens, furnaces, boilers, heaters, lamps and spacecraft. Scientists and students use it to check their own work. For example, you have two square walls, each 1 metre by 1 metre, that face each other 1 metre apart. You call `parallel_rectangles` with 1, 1 and 1. The answer is about 0.2. This means that one fifth of the radiation that leaves one wall lands on the other wall. You can use any length unit, but you must use the same unit for all lengths in one call.

## Install

There are two add-ins. Both give the same 45 functions with the same names. **Choose one.** Load only one in an Excel session.

- **Office add-in (Office.js).** It runs in Excel on the web, on Mac and on Windows. It needs a small web server that serves the add-in files over HTTPS. Choose it when you do not use Windows desktop Excel, or when you can not load a native file.
- **XLL add-in.** It is a native file for **64-bit Excel for Windows desktop only**. It needs no web server. Choose it for Windows desktop Excel. The details are on the [XLL page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel-xll.md).

Neither add-in is in a package registry or in the Microsoft AppSource store. Build the add-in from a checkout of the repository. The calculations use double precision. There is no single-precision worksheet function. No real Excel host is tested in this repository: the tests call the same code that Excel calls.

To install the Office add-in, you need Rust with the target `wasm32-unknown-unknown` and Node with support for TypeScript (`--experimental-strip-types`).

1. Build the module and copy it to the place where the add-in builder looks:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-viewfactor-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm target/wasm/
   ```

2. Build the add-in files (the TypeScript compiler `tsc` must be on the PATH):

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that your Excel host trusts. Keep the folder layout.
4. In Excel, select **Insert > Add-ins > Upload My Add-in**, and choose `target/excel/dist/manifest.xml`.
5. Type a formula in a cell, for example `=VIEWFACTOR.COAXIAL_DISKS(1,1,1)`.

To install the XLL add-in, follow the steps on the [XLL page](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/excel-xll.md). The XLL is not signed. Windows or Excel can warn about it.

There is no import line. After the add-in loads, the names `VIEWFACTOR.<NAME>` work in every cell.

## Quick start

The next program runs worksheet formulas through the same code as the add-in. It prints five values and two cell errors. Run it with `node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_viewfactor_wasm.wasm`. The comma is the argument separator; your Excel may use a semicolon. Numbers have 12 significant digits. The text after a cell error is the message that you see when you hover over the cell.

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


## Functions

Type `=VIEWFACTOR.<NAME>(...)` in a cell. In the sections below, L is one length unit that you choose (for example metre) and use for all lengths of one call. L² is its square. Angles are in radian. Every number must be finite. A *range* is a block of cells, such as `A1:D1`; Excel reads it row by row. A view factor has no unit. `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS` returns a column of numbers that fills the cells below the formula.

| Function | Section |
| --- | --- |
| `VIEWFACTOR.CYLINDER_END_TO_END` | [CYLINDER_END_TO_END](#viewfactorcylinder_end_to_end) |
| `VIEWFACTOR.CYLINDER_END_TO_SIDE` | [CYLINDER_END_TO_SIDE](#viewfactorcylinder_end_to_side) |
| `VIEWFACTOR.CYLINDER_SIDE_TO_END` | [CYLINDER_SIDE_TO_END](#viewfactorcylinder_side_to_end) |
| `VIEWFACTOR.CYLINDER_SIDE_TO_SELF` | [CYLINDER_SIDE_TO_SELF](#viewfactorcylinder_side_to_self) |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER` | [COAXIAL_CYLINDERS_OUTER_TO_INNER](#viewfactorcoaxial_cylinders_outer_to_inner) |
| `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER` | [COAXIAL_CYLINDERS_INNER_TO_OUTER](#viewfactorcoaxial_cylinders_inner_to_outer) |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF` | [COAXIAL_CYLINDERS_OUTER_TO_SELF](#viewfactorcoaxial_cylinders_outer_to_self) |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END` | [COAXIAL_CYLINDERS_OUTER_TO_END](#viewfactorcoaxial_cylinders_outer_to_end) |
| `VIEWFACTOR.COAXIAL_DISKS` | [COAXIAL_DISKS](#viewfactorcoaxial_disks) |
| `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS` | [DISK_TO_COAXIAL_ANNULUS](#viewfactordisk_to_coaxial_annulus) |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK` | [ANNULUS_TO_COAXIAL_DISK](#viewfactorannulus_to_coaxial_disk) |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS` | [ANNULUS_TO_COAXIAL_ANNULUS](#viewfactorannulus_to_coaxial_annulus) |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE` | [ELEMENT_TO_PARALLEL_RECTANGLE](#viewfactorelement_to_parallel_rectangle) |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE` | [ELEMENT_TO_PERPENDICULAR_RECTANGLE](#viewfactorelement_to_perpendicular_rectangle) |
| `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK` | [ELEMENT_TO_COAXIAL_DISK](#viewfactorelement_to_coaxial_disk) |
| `VIEWFACTOR.ELEMENT_TO_SPHERE` | [ELEMENT_TO_SPHERE](#viewfactorelement_to_sphere) |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET` | [ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET](#viewfactorelement_to_parallel_rectangle_offset) |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET` | [ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET](#viewfactorelement_to_perpendicular_rectangle_offset) |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET` | [ELEMENT_TO_PARALLEL_DISK_OFFSET](#viewfactorelement_to_parallel_disk_offset) |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET` | [ELEMENT_TO_PARALLEL_ANNULUS_OFFSET](#viewfactorelement_to_parallel_annulus_offset) |
| `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET` | [PARALLEL_RECTANGLES_OFFSET](#viewfactorparallel_rectangles_offset) |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET` | [PERPENDICULAR_RECTANGLES_OFFSET](#viewfactorperpendicular_rectangles_offset) |
| `VIEWFACTOR.PARALLEL_RECTANGLES` | [PARALLEL_RECTANGLES](#viewfactorparallel_rectangles) |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES` | [PERPENDICULAR_RECTANGLES](#viewfactorperpendicular_rectangles) |
| `VIEWFACTOR.RECIPROCITY` | [RECIPROCITY](#viewfactorreciprocity) |
| `VIEWFACTOR.SUMMATION_REMAINDER` | [SUMMATION_REMAINDER](#viewfactorsummation_remainder) |
| `VIEWFACTOR.TWO_SURFACE_EXCHANGE` | [TWO_SURFACE_EXCHANGE](#viewfactortwo_surface_exchange) |
| `VIEWFACTOR.RERADIATING_EXCHANGE` | [RERADIATING_EXCHANGE](#viewfactorreradiating_exchange) |
| `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE` | [SHIELDED_PLATES_EXCHANGE](#viewfactorshielded_plates_exchange) |
| `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS` | [GRAY_ENCLOSURE_HEAT_FLOWS](#viewfactorgray_enclosure_heat_flows) |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK` | [SPHERE_TO_COAXIAL_DISK](#viewfactorsphere_to_coaxial_disk) |
| `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER` | [SPHERE_TO_RECTANGLE_CORNER](#viewfactorsphere_to_rectangle_corner) |
| `VIEWFACTOR.CONCENTRIC_SPHERES` | [CONCENTRIC_SPHERES](#viewfactorconcentric_spheres) |
| `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET` | [SPHERE_TO_PARALLEL_RECTANGLE_OFFSET](#viewfactorsphere_to_parallel_rectangle_offset) |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS` | [SPHERE_TO_COAXIAL_ANNULUS](#viewfactorsphere_to_coaxial_annulus) |
| `VIEWFACTOR.SPHERE_TO_TRIANGLE` | [SPHERE_TO_TRIANGLE](#viewfactorsphere_to_triangle) |
| `VIEWFACTOR.CROSSED_STRINGS` | [CROSSED_STRINGS](#viewfactorcrossed_strings) |
| `VIEWFACTOR.PARALLEL_STRIPS` | [PARALLEL_STRIPS](#viewfactorparallel_strips) |
| `VIEWFACTOR.STRIPS_COMMON_EDGE` | [STRIPS_COMMON_EDGE](#viewfactorstrips_common_edge) |
| `VIEWFACTOR.PARALLEL_STRIPS_OFFSET` | [PARALLEL_STRIPS_OFFSET](#viewfactorparallel_strips_offset) |
| `VIEWFACTOR.PARALLEL_CYLINDERS` | [PARALLEL_CYLINDERS](#viewfactorparallel_cylinders) |
| `VIEWFACTOR.CONCENTRIC_CYLINDERS` | [CONCENTRIC_CYLINDERS](#viewfactorconcentric_cylinders) |
| `VIEWFACTOR.PLANE_TO_TUBE_ROW` | [PLANE_TO_TUBE_ROW](#viewfactorplane_to_tube_row) |
| `VIEWFACTOR.STRIP_TO_CYLINDER` | [STRIP_TO_CYLINDER](#viewfactorstrip_to_cylinder) |
| `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL` | [PARALLEL_CYLINDERS_UNEQUAL](#viewfactorparallel_cylinders_unequal) |
| `VIEWFACTOR.CONE_LATERAL_TO_BASE` | [CONE_LATERAL_TO_BASE](#viewfactorcone_lateral_to_base) |
| `VIEWFACTOR.CONE_LATERAL_TO_LATERAL` | [CONE_LATERAL_TO_LATERAL](#viewfactorcone_lateral_to_lateral) |
| `VIEWFACTOR.FRUSTUM_END_TO_LATERAL` | [FRUSTUM_END_TO_LATERAL](#viewfactorfrustum_end_to_lateral) |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_END` | [FRUSTUM_LATERAL_TO_END](#viewfactorfrustum_lateral_to_end) |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL` | [FRUSTUM_LATERAL_TO_LATERAL](#viewfactorfrustum_lateral_to_lateral) |
| `VIEWFACTOR.POLYGON_VIEW_FACTOR` | [POLYGON_VIEW_FACTOR](#viewfactorpolygon_view_factor) |

### `VIEWFACTOR.CYLINDER_END_TO_END`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the other flat end? Use it for a can-shaped oven, tank or cavity.
- **Call:** `=VIEWFACTOR.CYLINDER_END_TO_END(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and greater than zero |
  | `h` | number or cell | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CYLINDER_END_TO_END(1,2)
  0.171572875254
  ```

- **Method:** It uses the closed form for two coaxial disks of the same radius.

### `VIEWFACTOR.CYLINDER_END_TO_SIDE`

- **In plain words:** How much of the radiation that leaves one flat end of a can lands on the curved side wall? Use it when you need the share of an end that reaches the wall.
- **Call:** `=VIEWFACTOR.CYLINDER_END_TO_SIDE(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and greater than zero |
  | `h` | number or cell | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CYLINDER_END_TO_SIDE(1,2)
  0.828427124746
  ```

- **Method:** It uses the summation rule: what does not reach the other end reaches the side.

### `VIEWFACTOR.CYLINDER_SIDE_TO_END`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on one flat end? Use it when you know the end-to-side value and need the reverse direction.
- **Call:** `=VIEWFACTOR.CYLINDER_SIDE_TO_END(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and greater than zero |
  | `h` | number or cell | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CYLINDER_SIDE_TO_END(1,2)
  0.207106781187
  ```

- **Method:** It uses reciprocity with the area of the side and the area of the end.

### `VIEWFACTOR.CYLINDER_SIDE_TO_SELF`

- **In plain words:** How much of the radiation that leaves the curved side wall lands on the side wall itself? A curved wall can see itself across the inside of the can.
- **Call:** `=VIEWFACTOR.CYLINDER_SIDE_TO_SELF(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and greater than zero |
  | `h` | number or cell | L | Axial height in L | finite and greater than zero |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CYLINDER_SIDE_TO_SELF(1,2)
  0.585786437627
  ```

- **Method:** It uses the summation rule: the side sees itself and the two ends.

### `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the outer wall of the inner tube? The two tubes share one centre line and have the same length.
- **Call:** `=VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER(r_inner, r_outer, l)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `l` | number or cell | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER(1,2,3)
  0.385759490506
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER`

- **In plain words:** How much of the radiation that leaves the outer wall of the inner tube lands on the inner wall of the outer tube? The two tubes share one centre line and have the same length.
- **Call:** `=VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER(r_inner, r_outer, l)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `l` | number or cell | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER(1,2,3)
  0.771518981012
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the same wall again? The two tubes share one centre line.
- **Call:** `=VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF(r_inner, r_outer, l)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `l` | number or cell | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF(1,2,3)
  0.288183992934
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END`

- **In plain words:** How much of the radiation that leaves the inner wall of the outer tube lands on the flat ring at its end? The two tubes share one centre line.
- **Call:** `=VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END(r_inner, r_outer, l)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `l` | number or cell | L | Common axial length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END(1,2,3)
  0.16302825828
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.COAXIAL_DISKS`

- **In plain words:** How much of the radiation that leaves one round plate lands on a second round plate that faces it, with the same centre line? Use it for two round plates in a furnace, or a lamp and a round target.
- **Call:** `=VIEWFACTOR.COAXIAL_DISKS(r1, r2, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | number or cell | L | Source radius in L | finite and positive |
  | `r2` | number or cell | L | Target radius in L | finite and positive |
  | `h` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.COAXIAL_DISKS(1,1,1)
  0.38196601125
  ```

- **Method:** It uses the closed form for two coaxial disks.

### `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS`

- **In plain words:** How much of the radiation that leaves a round plate lands on a ring that faces it, with the same centre line? Use it when the target has a hole in the middle.
- **Call:** `=VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS(r1, r_inner, r_outer, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | number or cell | L | Source radius in L | finite and positive |
  | `r_inner` | number or cell | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `h` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS(1,0.5,1,2)
  0.123513891265
  ```

- **Method:** It takes the view factor of the disk to a disk of the outer radius and removes the part for a disk of the inner radius.

### `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK`

- **In plain words:** How much of the radiation that leaves a flat ring lands on a round plate that faces it, with the same centre line? Use it when the source has a hole in the middle.
- **Call:** `=VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK(r_inner, r_outer, r2, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `r2` | number or cell | L | Target radius in L | finite and positive |
  | `h` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK(0.5,1,1,2)
  0.164685188353
  ```

- **Method:** It combines the closed forms for coaxial disks, with the difference of two disks.

### `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS`

- **In plain words:** How much of the radiation that leaves one flat ring lands on a second flat ring that faces it, with the same centre line? Use it for two rings in a furnace or a heater.
- **Call:** `=VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS(r1_inner, r1_outer, r2_inner, r2_outer, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1_inner` | number or cell | L | Source inner radius in L | finite and nonnegative |
  | `r1_outer` | number or cell | L | Source outer radius in L | finite and greater than r1_inner |
  | `r2_inner` | number or cell | L | Target inner radius in L | finite and nonnegative |
  | `r2_outer` | number or cell | L | Target outer radius in L | finite and greater than r2_inner |
  | `h` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS(0.5,1,0.5,1,2)
  0.119182573035
  ```

- **Method:** It combines the closed forms for coaxial disks, with the sum and difference of the four disks.

### `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that is parallel to the patch? The patch is straight under one corner of the rectangle. Use it for a sensor or a person near a hot wall.
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE(a, b, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | number or cell | L | Target width in L | finite and positive |
  | `b` | number or cell | L | Target height in L | finite and positive |
  | `c` | number or cell | L | Plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE(1,2,3)
  0.0522678087939
  ```

- **Method:** It uses the closed form for a small element and a parallel rectangle.

### `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE`

- **In plain words:** How much of the radiation that leaves a small patch lands on a rectangle that stands at a right angle to the patch? Use it for a small spot on a floor and a wall.
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE(a, b, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | number or cell | L | Target width in L | finite and positive |
  | `b` | number or cell | L | Target height in L | finite and positive |
  | `c` | number or cell | L | Plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE(1,2,3)
  0.0153806612017
  ```

- **Method:** It uses a closed form with two positive terms, so it stays accurate for a low rectangle.

### `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK`

- **In plain words:** How much of the radiation that leaves a small patch lands on a round plate that faces it, with the plate centre straight above the patch? Use it for a small sensor under a round lamp or window.
- **Call:** `=VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Disk radius in L | finite and positive |
  | `h` | number or cell | L | Normal distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK(1,2)
  0.2
  ```

- **Method:** It uses the closed form: the square of the ratio r over h, divided by one plus that square.

### `VIEWFACTOR.ELEMENT_TO_SPHERE`

- **In plain words:** How much of the radiation that leaves a small patch lands on a ball in front of it? The patch faces the ball centre. Use it for a small sensor and a ball-shaped source, such as a tank.
- **Call:** `=VIEWFACTOR.ELEMENT_TO_SPHERE(r, d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Sphere radius in L | finite and positive |
  | `d` | number or cell | L | Center distance in L | finite and greater than r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_SPHERE(1,2)
  0.25
  ```

- **Method:** It uses the closed form: the square of the ratio r over d.

### `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a rectangle in a parallel plane, when the rectangle is not above the patch?
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET(x0, x1, y0, y1, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x0` | number or cell | L | Lower x bound in L | finite |
  | `x1` | number or cell | L | Upper x bound, greater than x0 in L | finite |
  | `y0` | number or cell | L | Lower y bound in L | finite |
  | `y1` | number or cell | L | Upper y bound, greater than y0 in L | finite |
  | `c` | number or cell | L | Plane height in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET(0,1,0,1,1)
  0.138531605995
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a rectangle in a plane at a right angle to the patch, when you give the corners of the rectangle?
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET(d, y0, y1, z0, z1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | number or cell | L | Plane distance in L | finite and positive |
  | `y0` | number or cell | L | Lower y bound in L | finite |
  | `y1` | number or cell | L | Upper y bound, greater than y0 in L | finite |
  | `z0` | number or cell | L | Lower z bound in L | finite and nonnegative |
  | `z1` | number or cell | L | Upper z bound, greater than z0 in L | finite |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET(1,0,1,0,1)
  0.0557341970026
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a round plate in a parallel plane, when the patch is not under the centre of the plate?
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET(r, h, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Disk radius in L | finite and positive |
  | `h` | number or cell | L | Plane height in L | finite and positive |
  | `e` | number or cell | L | Axis offset in L | finite and nonnegative |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET(1,1,0.5)
  0.437982632705
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET`

- **In plain words:** How much of the radiation that leaves a small flat patch lands on a flat ring in a parallel plane, when the patch is not under the centre of the ring?
- **Call:** `=VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET(r_inner, r_outer, h, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `h` | number or cell | L | Plane height in L | finite and positive |
  | `e` | number or cell | L | Axis offset in L | finite and nonnegative |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET(0.5,1,1,0.5)
  0.291536023299
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second parallel rectangle that can be shifted sideways and can have another size? Use it for any two parallel rectangles.
- **Call:** `=VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET(r1, r2, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | range of 4 cells (`x0`, `x1`, `y0`, `y1`) | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1 |
  | `r2` | range of 4 cells (`x0`, `x1`, `y0`, `y1`) | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1 |
  | `z` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  A1:D1 holds 0, 1, 0, 1
  A2:D2 holds 0, 1, 0, 1
  =VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET(A1:D1,A2:D2,1)
  0.199824895698
  ```

- **Method:** It adds and subtracts the closed form for corner pieces of the two rectangles.

### `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle in a plane at a right angle to it? You give the corners of both rectangles.
- **Call:** `=VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET(r1, r2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | range of 4 cells (`x0`, `x1`, `y0`, `y1`) | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1. x0>=0; r2 x denotes z |
  | `r2` | range of 4 cells (`x0`, `x1`, `y0`, `y1`) | L | Rectangle: x0,x1,y0,y1 in L | finite, x0<x1, y0<y1. x0>=0; r2 x denotes z |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  A1:D1 holds 0, 1, 0, 1
  A2:D2 holds 0, 1, 0, 1
  =VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET(A1:D1,A2:D2)
  0.200043776075
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.PARALLEL_RECTANGLES`

- **In plain words:** How much of the radiation that leaves one rectangle lands on an equal rectangle that faces it straight on? Use it for two walls, panels or plates of the same size that face each other.
- **Call:** `=VIEWFACTOR.PARALLEL_RECTANGLES(a, b, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | number or cell | L | Width in L | finite and positive |
  | `b` | number or cell | L | Height in L | finite and positive |
  | `c` | number or cell | L | Plane separation in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PARALLEL_RECTANGLES(1,2,3)
  0.06033138537
  ```

- **Method:** It uses the closed form for equal, directly opposed rectangles, written so that it stays accurate for small and large rectangles.

### `VIEWFACTOR.PERPENDICULAR_RECTANGLES`

- **In plain words:** How much of the radiation that leaves one rectangle lands on a second rectangle that meets it at a right angle along a shared edge? Use it for a floor and a wall, or two sides of a box.
- **Call:** `=VIEWFACTOR.PERPENDICULAR_RECTANGLES(w, h, l)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number or cell | L | Source width in L | finite and positive |
  | `h` | number or cell | L | Target height in L | finite and positive |
  | `l` | number or cell | L | Common edge length in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PERPENDICULAR_RECTANGLES(1,1,1)
  0.200043776075
  ```

- **Method:** It uses the closed form for two rectangles with a common edge at a right angle.

### `VIEWFACTOR.RECIPROCITY`

- **In plain words:** You know how much surface 1 sends to surface 2, and you need the reverse: how much surface 2 sends to surface 1. This function gives it when you also know the two areas.
- **Call:** `=VIEWFACTOR.RECIPROCITY(f12, a1, a2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `f12` | number or cell | none | Dimensionless forward factor | finite in [0,1] |
  | `a1` | number or cell | L² | Source area in L² (length for 2D) | finite and positive |
  | `a2` | number or cell | L² | Target area in L² | finite and positive |

- **Result:** number, unit: none. The reverse view factor F21, from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.RECIPROCITY(0.2,1,2)
  0.1
  ```

- **Method:** It uses reciprocity: F21 equals F12 times A1 over A2.

### `VIEWFACTOR.SUMMATION_REMAINDER`

- **In plain words:** You know the view factors from one surface to some other surfaces of a closed space, and you need the last one. This function gives the share that is left.
- **Call:** `=VIEWFACTOR.SUMMATION_REMAINDER(known)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `known` | range of 1 or more cells | none | Dimensionless factors | finite in [0,1], sum at most 1 |

- **Result:** number, unit: none. The view factor that remains so that all view factors add up to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  A1:B1 holds 0.2, 0.3
  =VIEWFACTOR.SUMMATION_REMAINDER(A1:B1)
  0.5
  ```

- **Method:** It uses the summation rule: all view factors from one surface in a closed space add up to 1.

### `VIEWFACTOR.TWO_SURFACE_EXCHANGE`

- **In plain words:** How much heat do two grey surfaces exchange when they see only each other? The result is an exchange factor.
- **Call:** `=VIEWFACTOR.TWO_SURFACE_EXCHANGE(e1, e2, a1, a2, f12)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `a1` | number or cell | L² | Area in L² | finite and positive |
  | `a2` | number or cell | L² | Area in L² | finite and positive |
  | `f12` | number or cell | none | Dimensionless factor | finite in (0,1], f12*a1/a2<=1 |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.TWO_SURFACE_EXCHANGE(0.8,0.6,1,2,0.5)
  0.387096774194
  ```

- **Method:** It uses the grey diffuse formula for two surfaces that see only each other.

### `VIEWFACTOR.RERADIATING_EXCHANGE`

- **In plain words:** How much heat do two grey surfaces exchange when a third wall is perfectly insulated and gives back all the heat it gets? The result is an exchange factor.
- **Call:** `=VIEWFACTOR.RERADIATING_EXCHANGE(e1, e2, a1, a2, f12)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `a1` | number or cell | L² | Area in L² | finite and positive |
  | `a2` | number or cell | L² | Area in L² | finite and positive |
  | `f12` | number or cell | none | Dimensionless factor | finite in (0,1], f12*a1/a2<=1 |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.RERADIATING_EXCHANGE(0.8,0.6,1,2,0.5)
  0.579310344828
  ```

- **Method:** It uses the grey diffuse formula with a re-radiating wall.

### `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE`

- **In plain words:** How much heat do two large parallel grey plates exchange when you put thin radiation shields between them? The result is an exchange factor.
- **Call:** `=VIEWFACTOR.SHIELDED_PLATES_EXCHANGE(e1, e2, e_shield, shields)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `e1` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `e2` | number or cell | none | Dimensionless emissivity | finite in (0,1] |
  | `e_shield` | number or cell | none | Dimensionless shield emissivity | finite in (0,1], even for zero shields |
  | `shields` | number (whole) | none | Dimensionless count | finite whole number in [0,65535] (wrapper limit) |

- **Result:** number, unit: none. The exchange factor, from 0 to 1. Multiply it by the area of surface 1 and by the difference of the emissive powers.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.SHIELDED_PLATES_EXCHANGE(0.8,0.6,0.1,2)
  0.0250521920668
  ```

- **Method:** It uses the grey diffuse formula for parallel plates with shields in series.

### `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS`

- **In plain words:** What is the net heat flow out of each wall of a closed space? Give the view factors, the areas, the emissivities and the emissive power of each wall.
- **Call:** `=VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS(n, f, area, emissivity, eb)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `n` | number (whole) | none | Dimensionless surface count | finite whole number in [1,4096] (wrapper limit) |
  | `f` | range of n*n cells | none | Dimensionless n-by-n factors | finite in [0,1], row sums within 2^-10 of 1 |
  | `area` | range of n cells | L² | n areas | finite and positive in L² |
  | `emissivity` | range of n cells | none | n dimensionless emissivities | finite in (0,1] |
  | `eb` | range of n cells | power per area | n emissive powers per area | finite and nonnegative |

- **Result:** column of n numbers, unit: area times emissive power per area (W when area is m² and `eb` is W/m²). The net heat flow out of each surface.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  A1:B2 holds 0.2, 0.8; 0.8, 0.2
  A3:B3 holds 1, 1
  A4:B4 holds 0.8, 0.8
  A5:B5 holds 100, 200
  =VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS(2,A1:B2,A3:B3,A4:B4,A5:B5)
  -57.1428571429 57.1428571429
  ```

- **Method:** It solves the linear equations of the net radiation method for a grey diffuse enclosure.

### `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK`

- **In plain words:** How much of the radiation that leaves a ball lands on a round plate that faces it, with the plate centre on the line through the ball centre? Use it for a lamp or a heat source and a round target.
- **Call:** `=VIEWFACTOR.SPHERE_TO_COAXIAL_DISK(r, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Disk radius in L | finite and positive |
  | `h` | number or cell | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.SPHERE_TO_COAXIAL_DISK(1,2)
  0.0527864045
  ```

- **Method:** It uses the closed form for a sphere and a coaxial disk.

### `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle, when the ball is straight above one corner of the rectangle? Put four such rectangles together to get a rectangle that is under the ball centre.
- **Call:** `=VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER(a, b, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | number or cell | L | Rectangle width in L | finite and positive |
  | `b` | number or cell | L | Rectangle height in L | finite and positive |
  | `h` | number or cell | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER(1,1,2)
  0.0160235542122
  ```

- **Method:** It uses the closed form with an arc tangent for a sphere and a rectangle.

### `VIEWFACTOR.CONCENTRIC_SPHERES`

- **In plain words:** How much of the radiation that leaves the inside of a large ball lands on a smaller ball at its centre? Use it for a hot ball in a spherical shell.
- **Call:** `=VIEWFACTOR.CONCENTRIC_SPHERES(r_inner, r_outer)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CONCENTRIC_SPHERES(1,2)
  0.25
  ```

- **Method:** It is the ratio of the two areas: the square of the inner radius over the square of the outer radius.

### `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET`

- **In plain words:** How much of the radiation that leaves a ball lands on a rectangle in a plane below it, when you give the corners of the rectangle?
- **Call:** `=VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET(x0, x1, y0, y1, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x0` | number or cell | L | Lower x bound in L | finite |
  | `x1` | number or cell | L | Upper x bound in L | finite and greater than x0 |
  | `y0` | number or cell | L | Lower y bound in L | finite |
  | `y1` | number or cell | L | Upper y bound in L | finite and greater than y0 |
  | `h` | number or cell | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET(0,1,0,1,1)
  0.0416666666667
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat ring that faces it, with the same centre line?
- **Call:** `=VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS(r_inner, r_outer, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and nonnegative |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |
  | `h` | number or cell | L | Center-to-plane distance in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS(0.5,1,2)
  0.0378576545727
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.SPHERE_TO_TRIANGLE`

- **In plain words:** How much of the radiation that leaves a ball lands on a flat triangle? You give the three corners of the triangle.
- **Call:** `=VIEWFACTOR.SPHERE_TO_TRIANGLE(p0, p1, p2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p0` | range of 3 cells | L | Three finite coordinates in L | nondegenerate plane clear of origin |
  | `p1` | range of 3 cells | L | Three finite coordinates in L | nondegenerate plane clear of origin |
  | `p2` | range of 3 cells | L | Three finite coordinates in L | nondegenerate plane clear of origin |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  A1:C1 holds 0, 0, 1
  A2:C2 holds 1, 0, 1
  A3:C3 holds 0, 1, 1
  =VIEWFACTOR.SPHERE_TO_TRIANGLE(A1:C1,A2:C2,A3:C3)
  0.0270433619923
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.CROSSED_STRINGS`

- **In plain words:** How much of the radiation that leaves one strip lands on another strip, when you can measure the crossed and the uncrossed string lengths between the strip ends? Use it for any long enclosure with flat sides.
- **Call:** `=VIEWFACTOR.CROSSED_STRINGS(crossed, uncrossed, w1)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `crossed` | number or cell | L | Crossed string length sum in L | finite and positive |
  | `uncrossed` | number or cell | L | Uncrossed string length sum in L | finite and positive |
  | `w1` | number or cell | L | Source width in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CROSSED_STRINGS(5,3,2)
  0.5
  ```

- **Method:** It uses the crossed-strings rule of Hottel: crossed minus uncrossed, divided by two times the width.

### `VIEWFACTOR.PARALLEL_STRIPS`

- **In plain words:** How much of the radiation that leaves one long strip lands on an equal strip that faces it straight on? Use it for two long walls or plates of the same width.
- **Call:** `=VIEWFACTOR.PARALLEL_STRIPS(w, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w` | number or cell | L | Width in L | finite and positive |
  | `h` | number or cell | L | Perpendicular gap in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PARALLEL_STRIPS(1,1)
  0.414213562373
  ```

- **Method:** It uses the closed form for two equal, directly opposed strips.

### `VIEWFACTOR.STRIPS_COMMON_EDGE`

- **In plain words:** How much of the radiation that leaves one long strip lands on a second long strip that shares one edge with it and meets it at an angle? Use it for two walls of a long duct or a roof.
- **Call:** `=VIEWFACTOR.STRIPS_COMMON_EDGE(w1, w2, angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | number or cell | L | Source width in L | finite and positive |
  | `w2` | number or cell | L | Target width in L | finite and positive |
  | `angle` | number or cell | radian | Included angle in radians | finite and strictly between 0 and pi |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.STRIPS_COMMON_EDGE(1,1,1.5)
  0.318361239977
  ```

- **Method:** It uses the closed form for two strips with a common edge.

### `VIEWFACTOR.PARALLEL_STRIPS_OFFSET`

- **In plain words:** How much of the radiation that leaves one long strip lands on a parallel strip that can be shifted sideways and can have another width? Use it for any two parallel strips.
- **Call:** `=VIEWFACTOR.PARALLEL_STRIPS_OFFSET(w1, w2, s, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `w1` | number or cell | L | Source width in L | finite and positive |
  | `w2` | number or cell | L | Target width in L | finite and positive |
  | `s` | number or cell | L | Offset between strip starts in L | finite |
  | `h` | number or cell | L | Perpendicular gap in L | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PARALLEL_STRIPS_OFFSET(1,1,0.5,1)
  0.342370824491
  ```

- **Method:** It uses the crossed-strings rule on the four distances between the strip ends.

### `VIEWFACTOR.PARALLEL_CYLINDERS`

- **In plain words:** How much of the radiation that leaves one long round pipe lands on an equal pipe next to it? Use it for two pipes or wires that run side by side.
- **Call:** `=VIEWFACTOR.PARALLEL_CYLINDERS(r, d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and positive |
  | `d` | number or cell | L | Axis separation in L | finite and at least 2*r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PARALLEL_CYLINDERS(1,3)
  0.110695969632
  ```

- **Method:** It uses the closed form for two equal cylinders.

### `VIEWFACTOR.CONCENTRIC_CYLINDERS`

- **In plain words:** How much of the radiation that leaves the inside of a long outer pipe lands on a long inner pipe that has the same axis? Use it for a pipe in a pipe.
- **Call:** `=VIEWFACTOR.CONCENTRIC_CYLINDERS(r_inner, r_outer)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_inner` | number or cell | L | Inner radius in L | finite and positive |
  | `r_outer` | number or cell | L | Outer radius in L | finite and greater than r_inner |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CONCENTRIC_CYLINDERS(1,2)
  0.5
  ```

- **Method:** It is the ratio of the two radii.

### `VIEWFACTOR.PLANE_TO_TUBE_ROW`

- **In plain words:** How much of the radiation that leaves a large flat wall lands on a row of equal tubes in front of it? Use it for a boiler wall with a row of tubes, or a heat exchanger.
- **Call:** `=VIEWFACTOR.PLANE_TO_TUBE_ROW(d, s)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `d` | number or cell | L | Tube diameter in L | finite and positive |
  | `s` | number or cell | L | Center pitch in L | finite and at least d |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PLANE_TO_TUBE_ROW(1,2)
  0.657573371814
  ```

- **Method:** It uses the closed form for one pitch of a tube row.

### `VIEWFACTOR.STRIP_TO_CYLINDER`

- **In plain words:** How much of the radiation that leaves a strip of a flat wall lands on a long pipe that runs parallel to the wall? Use it to find how much of a wall a pipe sees.
- **Call:** `=VIEWFACTOR.STRIP_TO_CYLINDER(r, b1, b2, c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r` | number or cell | L | Radius in L | finite and positive |
  | `b1` | number or cell | L | Start coordinate from axis projection in L | finite |
  | `b2` | number or cell | L | End coordinate in L | finite and greater than b1 |
  | `c` | number or cell | L | Axis-to-plane distance in L | finite and greater than r |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.STRIP_TO_CYLINDER(1,0,1,2)
  0.463647609001
  ```

- **Method:** It uses the difference of two arc tangents, divided by the width of the strip.

### `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL`

- **In plain words:** How much of the radiation that leaves one long round rod lands on a second long rod of a different radius, when the rods are parallel?
- **Call:** `=VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL(r1, r2, d)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | number or cell | L | Source radius in L | finite and positive |
  | `r2` | number or cell | L | Target radius in L | finite and positive |
  | `d` | number or cell | L | Axis separation in L | finite and at least r1+r2 |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table, or the inputs are valid but the result is not a finite number; hover over the cell to read the message and correct the input that it names. `#VALUE!`: a count is not a whole number, or a range has the wrong number of cells; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL(1,2,4)
  0.169384459415
  ```

- **Method:** It uses the closed form for this shape from the radiation textbooks.

### `VIEWFACTOR.CONE_LATERAL_TO_BASE`

- **In plain words:** How much of the radiation that leaves the inside wall of a closed cone lands on its base?
- **Call:** `=VIEWFACTOR.CONE_LATERAL_TO_BASE(half_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_angle` | number or cell | radian | Half angle of the cone | strictly between 0 and pi/2 |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: the input is not finite or breaks the limit in the table; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CONE_LATERAL_TO_BASE(0.5)
  0.479425538604
  ```

- **Method:** It uses reciprocity and summation. The result is the sine of the half angle.

### `VIEWFACTOR.CONE_LATERAL_TO_LATERAL`

- **In plain words:** How much of the radiation that leaves the inside wall of a closed cone lands on the same wall?
- **Call:** `=VIEWFACTOR.CONE_LATERAL_TO_LATERAL(half_angle)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `half_angle` | number or cell | radian | Half angle of the cone | strictly between 0 and pi/2 |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: the input is not finite or breaks the limit in the table; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.CONE_LATERAL_TO_LATERAL(0.5)
  0.520574461396
  ```

- **Method:** It uses summation. The result is one minus the sine of the half angle.

### `VIEWFACTOR.FRUSTUM_END_TO_LATERAL`

- **In plain words:** How much of the radiation that leaves one end of a closed cut cone lands on its inside wall?
- **Call:** `=VIEWFACTOR.FRUSTUM_END_TO_LATERAL(r_end, r_other, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_end` | number or cell | L | Radius of the source end | finite and positive |
  | `r_other` | number or cell | L | Radius of the other end | finite and positive |
  | `h` | number or cell | L | Distance between the ends | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.FRUSTUM_END_TO_LATERAL(1,2,1)
  0.2360679775
  ```

- **Method:** It subtracts the view factor between the two end disks from one.

### `VIEWFACTOR.FRUSTUM_LATERAL_TO_END`

- **In plain words:** How much of the radiation that leaves the inside wall of a closed cut cone lands on one end?
- **Call:** `=VIEWFACTOR.FRUSTUM_LATERAL_TO_END(r_end, r_other, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r_end` | number or cell | L | Radius of the target end | finite and positive |
  | `r_other` | number or cell | L | Radius of the other end | finite and positive |
  | `h` | number or cell | L | Distance between the ends | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.FRUSTUM_LATERAL_TO_END(1,2,1)
  0.0556417559037
  ```

- **Method:** It uses reciprocity on the view factor from the end to the wall.

### `VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL`

- **In plain words:** How much of the radiation that leaves the inside wall of a closed cut cone lands on the same wall?
- **Call:** `=VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL(r1, r2, h)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `r1` | number or cell | L | Radius of one end | finite and positive |
  | `r2` | number or cell | L | Radius of the other end | finite and positive |
  | `h` | number or cell | L | Distance between the ends | finite and positive |

- **Result:** number, unit: none. The view factor: a number from 0 to 1.
- **Errors:** `#NUM!`: an input is not finite or breaks a limit in the table; correct the argument.
- **Example:**

  ```text
  =VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL(1,2,1)
  0.181609707006
  ```

- **Method:** It uses summation: one minus the view factors to the two ends.

### `VIEWFACTOR.POLYGON_VIEW_FACTOR`

- **In plain words:** How much of the radiation that leaves one flat polygon lands on another flat polygon in any position? Nothing between the two polygons is taken into account.
- **Call:** `=VIEWFACTOR.POLYGON_VIEW_FACTOR(a, b)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `a` | range | L | Corner points of polygon a: one row of x, y, z for each corner, in order. The front is the side from which the corners run counterclockwise | at least 3 rows of 3 finite numbers; flat; area above zero |
  | `b` | range | L | Corner points of polygon b, in the same form | as for `a` |

- **Result:** one row of 5 cells (select 5 cells or let Excel spill it): the view factor from a to b and from b to a (no unit), the area of a and the area of b (L squared), and the absolute error estimate of the first value. A polygon that crosses the plane of the other is cut at the plane; polygons that face away from each other give 0.
- **Errors:** `#NUM!`: fewer than 3 corners, a value that is not finite, a polygon with no area or not flat, or a non-convex polygon that crosses the plane of the other; hover over the cell to read the message that names `a` or `b`. `#VALUE!`: a range has the wrong shape; correct the argument.
- **Example:** two unit squares at distance 1 that face each other, with `a` in `A1:C4` (0,0,0; 1,0,0; 1,1,0; 0,1,0) and `b` in `A6:C9` (0,0,1; 0,1,1; 1,1,1; 1,0,1). The first cell of the result is 0.199824895698. `excel/tests/polygon.test.ts` checks this function against the 22 reference rows in the polygon reference file of the tests folder.
- **Method:** It uses Stokes' theorem to turn the area integrals into line integrals along the edges, with an adaptive Gauss-Legendre rule. The settings of the core (`flat_tol`, `rel_tol`, `max_depth`, `max_leaves`) and `polygon_work_len` are not offered in Excel: the function uses the defaults and makes its own work memory.

## Numbers with an uncertainty

Use this section only when you measured an input and want its uncertainty in the result. Existing formulas do not change: the name, the arguments and the result of every function above stay as they are.

A cell holds one number, so the same name cannot return a value and a standard deviation. Each function above has a sibling with `_U` at the end. Give the inputs in the same order as the plain function, then one standard deviation for each input in the same order (the unit of the input). The result is a row of three cells: value, std_dev and note. Select three cells and enter the formula as an array formula, or let Excel spill it.

| Plain formula | Formula with uncertainty |
| --- | --- |
| `=VIEWFACTOR.CYLINDER_END_TO_END(1,2)` | `=VIEWFACTOR.CYLINDER_END_TO_END_U(1,2,0.01,0.02)` |

- The value in the first cell has the same bits as the plain result.
- An empty standard deviation cell counts as 0 (an exact input). If all are 0, std_dev is 0.
- The note cell is empty. If an input is within 2 standard deviations of its limit, it holds the text `near_limit: <input>`; the result is complete.
- An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell.
- A negative, infinite or NaN standard deviation gives `#VALUE!` with a text that names `std_dev`. A nominal value outside its range gives `#NUM!`, as in the plain call.
- The inputs count as independent. A count, such as `shields`, has no standard deviation argument.

| Function | Plain function |
| --- | --- |
| `VIEWFACTOR.CYLINDER_END_TO_END_U` | [`VIEWFACTOR.CYLINDER_END_TO_END`](#viewfactorcylinder_end_to_end) with a standard deviation for each input |
| `VIEWFACTOR.CYLINDER_END_TO_SIDE_U` | [`VIEWFACTOR.CYLINDER_END_TO_SIDE`](#viewfactorcylinder_end_to_side) with a standard deviation for each input |
| `VIEWFACTOR.CYLINDER_SIDE_TO_END_U` | [`VIEWFACTOR.CYLINDER_SIDE_TO_END`](#viewfactorcylinder_side_to_end) with a standard deviation for each input |
| `VIEWFACTOR.CYLINDER_SIDE_TO_SELF_U` | [`VIEWFACTOR.CYLINDER_SIDE_TO_SELF`](#viewfactorcylinder_side_to_self) with a standard deviation for each input |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER_U` | [`VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_INNER`](#viewfactorcoaxial_cylinders_outer_to_inner) with a standard deviation for each input |
| `VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER_U` | [`VIEWFACTOR.COAXIAL_CYLINDERS_INNER_TO_OUTER`](#viewfactorcoaxial_cylinders_inner_to_outer) with a standard deviation for each input |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF_U` | [`VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_SELF`](#viewfactorcoaxial_cylinders_outer_to_self) with a standard deviation for each input |
| `VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END_U` | [`VIEWFACTOR.COAXIAL_CYLINDERS_OUTER_TO_END`](#viewfactorcoaxial_cylinders_outer_to_end) with a standard deviation for each input |
| `VIEWFACTOR.COAXIAL_DISKS_U` | [`VIEWFACTOR.COAXIAL_DISKS`](#viewfactorcoaxial_disks) with a standard deviation for each input |
| `VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS_U` | [`VIEWFACTOR.DISK_TO_COAXIAL_ANNULUS`](#viewfactordisk_to_coaxial_annulus) with a standard deviation for each input |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK_U` | [`VIEWFACTOR.ANNULUS_TO_COAXIAL_DISK`](#viewfactorannulus_to_coaxial_disk) with a standard deviation for each input |
| `VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS_U` | [`VIEWFACTOR.ANNULUS_TO_COAXIAL_ANNULUS`](#viewfactorannulus_to_coaxial_annulus) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_U` | [`VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE`](#viewfactorelement_to_parallel_rectangle) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_U` | [`VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE`](#viewfactorelement_to_perpendicular_rectangle) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK_U` | [`VIEWFACTOR.ELEMENT_TO_COAXIAL_DISK`](#viewfactorelement_to_coaxial_disk) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_SPHERE_U` | [`VIEWFACTOR.ELEMENT_TO_SPHERE`](#viewfactorelement_to_sphere) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET_U` | [`VIEWFACTOR.ELEMENT_TO_PARALLEL_RECTANGLE_OFFSET`](#viewfactorelement_to_parallel_rectangle_offset) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET_U` | [`VIEWFACTOR.ELEMENT_TO_PERPENDICULAR_RECTANGLE_OFFSET`](#viewfactorelement_to_perpendicular_rectangle_offset) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET_U` | [`VIEWFACTOR.ELEMENT_TO_PARALLEL_DISK_OFFSET`](#viewfactorelement_to_parallel_disk_offset) with a standard deviation for each input |
| `VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET_U` | [`VIEWFACTOR.ELEMENT_TO_PARALLEL_ANNULUS_OFFSET`](#viewfactorelement_to_parallel_annulus_offset) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET_U` | [`VIEWFACTOR.PARALLEL_RECTANGLES_OFFSET`](#viewfactorparallel_rectangles_offset) with a standard deviation for each input |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET_U` | [`VIEWFACTOR.PERPENDICULAR_RECTANGLES_OFFSET`](#viewfactorperpendicular_rectangles_offset) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_RECTANGLES_U` | [`VIEWFACTOR.PARALLEL_RECTANGLES`](#viewfactorparallel_rectangles) with a standard deviation for each input |
| `VIEWFACTOR.PERPENDICULAR_RECTANGLES_U` | [`VIEWFACTOR.PERPENDICULAR_RECTANGLES`](#viewfactorperpendicular_rectangles) with a standard deviation for each input |
| `VIEWFACTOR.RECIPROCITY_U` | [`VIEWFACTOR.RECIPROCITY`](#viewfactorreciprocity) with a standard deviation for each input |
| `VIEWFACTOR.TWO_SURFACE_EXCHANGE_U` | [`VIEWFACTOR.TWO_SURFACE_EXCHANGE`](#viewfactortwo_surface_exchange) with a standard deviation for each input |
| `VIEWFACTOR.RERADIATING_EXCHANGE_U` | [`VIEWFACTOR.RERADIATING_EXCHANGE`](#viewfactorreradiating_exchange) with a standard deviation for each input |
| `VIEWFACTOR.SHIELDED_PLATES_EXCHANGE_U` | [`VIEWFACTOR.SHIELDED_PLATES_EXCHANGE`](#viewfactorshielded_plates_exchange) with a standard deviation for each input |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_DISK_U` | [`VIEWFACTOR.SPHERE_TO_COAXIAL_DISK`](#viewfactorsphere_to_coaxial_disk) with a standard deviation for each input |
| `VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER_U` | [`VIEWFACTOR.SPHERE_TO_RECTANGLE_CORNER`](#viewfactorsphere_to_rectangle_corner) with a standard deviation for each input |
| `VIEWFACTOR.CONCENTRIC_SPHERES_U` | [`VIEWFACTOR.CONCENTRIC_SPHERES`](#viewfactorconcentric_spheres) with a standard deviation for each input |
| `VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET_U` | [`VIEWFACTOR.SPHERE_TO_PARALLEL_RECTANGLE_OFFSET`](#viewfactorsphere_to_parallel_rectangle_offset) with a standard deviation for each input |
| `VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS_U` | [`VIEWFACTOR.SPHERE_TO_COAXIAL_ANNULUS`](#viewfactorsphere_to_coaxial_annulus) with a standard deviation for each input |
| `VIEWFACTOR.CROSSED_STRINGS_U` | [`VIEWFACTOR.CROSSED_STRINGS`](#viewfactorcrossed_strings) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_STRIPS_U` | [`VIEWFACTOR.PARALLEL_STRIPS`](#viewfactorparallel_strips) with a standard deviation for each input |
| `VIEWFACTOR.STRIPS_COMMON_EDGE_U` | [`VIEWFACTOR.STRIPS_COMMON_EDGE`](#viewfactorstrips_common_edge) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_STRIPS_OFFSET_U` | [`VIEWFACTOR.PARALLEL_STRIPS_OFFSET`](#viewfactorparallel_strips_offset) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_CYLINDERS_U` | [`VIEWFACTOR.PARALLEL_CYLINDERS`](#viewfactorparallel_cylinders) with a standard deviation for each input |
| `VIEWFACTOR.CONCENTRIC_CYLINDERS_U` | [`VIEWFACTOR.CONCENTRIC_CYLINDERS`](#viewfactorconcentric_cylinders) with a standard deviation for each input |
| `VIEWFACTOR.PLANE_TO_TUBE_ROW_U` | [`VIEWFACTOR.PLANE_TO_TUBE_ROW`](#viewfactorplane_to_tube_row) with a standard deviation for each input |
| `VIEWFACTOR.STRIP_TO_CYLINDER_U` | [`VIEWFACTOR.STRIP_TO_CYLINDER`](#viewfactorstrip_to_cylinder) with a standard deviation for each input |
| `VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL_U` | [`VIEWFACTOR.PARALLEL_CYLINDERS_UNEQUAL`](#viewfactorparallel_cylinders_unequal) with a standard deviation for each input |
| `VIEWFACTOR.CONE_LATERAL_TO_BASE_U` | [`VIEWFACTOR.CONE_LATERAL_TO_BASE`](#viewfactorcone_lateral_to_base) with a standard deviation for each input |
| `VIEWFACTOR.CONE_LATERAL_TO_LATERAL_U` | [`VIEWFACTOR.CONE_LATERAL_TO_LATERAL`](#viewfactorcone_lateral_to_lateral) with a standard deviation for each input |
| `VIEWFACTOR.FRUSTUM_END_TO_LATERAL_U` | [`VIEWFACTOR.FRUSTUM_END_TO_LATERAL`](#viewfactorfrustum_end_to_lateral) with a standard deviation for each input |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_END_U` | [`VIEWFACTOR.FRUSTUM_LATERAL_TO_END`](#viewfactorfrustum_lateral_to_end) with a standard deviation for each input |
| `VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL_U` | [`VIEWFACTOR.FRUSTUM_LATERAL_TO_LATERAL`](#viewfactorfrustum_lateral_to_lateral) with a standard deviation for each input |

Not in this version, because they have no uncertain form: `VIEWFACTOR.SUMMATION_REMAINDER`, `VIEWFACTOR.GRAY_ENCLOSURE_HEAT_FLOWS` and `VIEWFACTOR.SPHERE_TO_TRIANGLE`. A function that Excel does not have today has no `_U` form either.

The [guide for numbers with an uncertainty](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the same example in each language.

## Errors

A function gives an error in the cell. Hover over the cell to read the message. It names the argument and the reason.

| Cell | Cause | What to correct |
| --- | --- | --- |
| `#NUM!` | An input is not finite or is outside its limits, or the inputs are valid but the result is not a finite number. | Correct the argument that the message names. |
| `#VALUE!` | A count (`shields` or `n`) is not a whole number in its range, a range has the wrong number of cells, or the call has the wrong number of arguments. | Correct the argument. |

`#N/A` is not used.

## Number types

All arguments and results are double-precision numbers (64 bit). There is no single-precision function. A range is read row by row. Text in a cell of a range is an error. A view factor has no unit.

## Accuracy

The validation report compares the functions of the Rust core that have reference rows with reference values that mpmath calculates with 70 digits. The 26 functions of the first release have 1,063 rows for each precision. The report is in [docs/validation-report.json](https://github.com/ricemath/ricemath-viewfactor/blob/main/docs/validation-report.json). The worksheet functions return the same values as the library for `f64`. A replay test compares them with the test rows.

## Release notes

No release of the Excel add-ins exists. They are in this repository and in no package registry. The library releases below use the same core. Newest first:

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

### How it works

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

### Build and sideload (owner steps)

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

### Lint and tests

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

### Status

All five Office.js parts are present: bindings, error adaptation, replay of the test rows, metadata and runtime build, and this page with its checked examples. Sideloading and checks in a real Excel host remain owner steps. The XLL chain follows this Office.js chain.

### Details of the table limits

`RECIPROCITY` also requires the reverse factor to be at most one; `CROSSED_STRINGS`
requires its resulting factor to lie in [0,1]. The core allows rounding tolerance for
summation and reciprocity. Rectangle ranges each hold four entries `(x0,x1,y0,y1)`;
for perpendicular rectangles, the second rectangle's x bounds describe z.
Triangle vertex ranges each hold three coordinates; the plane must be nondegenerate
and clear of the origin. Enclosure inputs require n² factors and n entries in each
other range, with reciprocity between areas and factors supplied by the caller; a singular system gives no value.


### Error adapter

The runtime passes the wrapper message to `CustomFunctions.Error`. The adapter reserves `#N/A` but maps no wrapper failure to it. Unrelated JavaScript exceptions are rethrown; initialization and fetch failures are not converted by the wrapper error mapping. The wrapper kinds `invalid_input` and `no_value` give `#NUM!`; other wrapper failures, such as `bad_call`, give `#VALUE!`.

The test `excel/tests/pages.test.ts` runs the example of each function section and compares its result with the page.
