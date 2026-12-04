import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const cases: [string, number[][]][] = [
  ["summation_remainder", [[0.1, 0.2, 0.3], []]],
  [
    "two_surface_exchange",
    [
      [1, 1, 1, 2, 0.5],
      [0.3, 0.7, 2, 3, 0.8],
    ],
  ],
  [
    "reradiating_exchange",
    [
      [1, 1, 1, 1, 0.5],
      [0.3, 0.7, 2, 3, 0.8],
    ],
  ],
  [
    "shielded_plates_exchange",
    [
      [1, 1, 1, 0],
      [0.3, 0.7, 0.5, 65535],
    ],
  ],
  [
    "gray_enclosure_heat_flows",
    [
      [1, 1, 1, 1, 10],
      [2, 0, 1, 1, 0, 1, 1, 0.5, 0.7, 10, 3],
    ],
  ],
  [
    "sphere_to_coaxial_disk",
    [
      [1, 2],
      [1e-30, 1e-30],
    ],
  ],
  [
    "sphere_to_rectangle_corner",
    [
      [1, 2, 3],
      [3, 2, 1],
    ],
  ],
  [
    "concentric_spheres",
    [
      [1, 2],
      [2, 3],
    ],
  ],
  [
    "sphere_to_parallel_rectangle_offset",
    [
      [-1, 2, -3, 4, 2],
      [0, 1, 0, 1, 1],
    ],
  ],
  [
    "sphere_to_coaxial_annulus",
    [
      [0, 2, 3],
      [1, 1.000001, 2],
    ],
  ],
  [
    "sphere_to_triangle",
    [
      [1, 0, 0, 0, 1, 0, 0, 0, 1],
      [-1, -1, 2, 2, -1, 2, 0, 3, 2],
    ],
  ],
  [
    "crossed_strings",
    [
      [3, 2, 1],
      [2, 2, 1],
    ],
  ],
  [
    "parallel_strips",
    [
      [1, 2],
      [1e-30, 1e-30],
    ],
  ],
  [
    "strips_common_edge",
    [
      [1, 2, 1],
      [2, 3, 2],
    ],
  ],
  [
    "parallel_strips_offset",
    [
      [1, 2, -1, 3],
      [2, 3, 0, 1],
    ],
  ],
  [
    "parallel_cylinders",
    [
      [1, 2],
      [2, 5],
    ],
  ],
  [
    "concentric_cylinders",
    [
      [1, 2],
      [2, 3],
    ],
  ],
  [
    "plane_to_tube_row",
    [
      [1, 1],
      [2, 3],
    ],
  ],
  [
    "strip_to_cylinder",
    [
      [1, -2, 3, 2],
      [2, 0, 1, 3],
    ],
  ],
  [
    "parallel_cylinders_unequal",
    [
      [1, 2, 3],
      [2, 1, 5],
    ],
  ],
];
const bound = functions as Record<string, (...args: never[]) => unknown>;

// Given the part 3 API, when inspected on the base, then each missing binding is named.
for (const [name] of cases) {
  await test(`Given part 3, when ${name} is inspected, then it exists`, (): void => {
    assert.equal(typeof bound[name], "function", name);
  });
}
const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasmPath));
setEngine(wrapper);

function input(name: string, values: number[]): unknown[] {
  if (name === "summation_remainder") return [[values.slice(0, 1), values.slice(1)]];
  if (name === "sphere_to_triangle")
    return [[values.slice(0, 3)], [values.slice(3, 6)], [values.slice(6)]];
  if (name !== "gray_enclosure_heat_flows") return values;
  const n = values[0];
  assert.ok(n);
  const end = 1 + n * n;
  return [
    n,
    [values.slice(1, end)],
    [values.slice(end, end + n)],
    [values.slice(end + n, end + 2 * n)],
    [values.slice(end + 2 * n)],
  ];
}
for (const [name, pairs] of cases) {
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits match`, (): void => {
    for (const values of pairs) {
      const actual = Reflect.apply(
        bound[name] as (...args: never[]) => unknown,
        undefined,
        input(name, values),
      ) as number | number[][];
      const expected = wrapper.f64.call(name, values);
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepEqual(
        flat.map(bits),
        (typeof expected === "number" ? [expected] : expected).map(bits),
      );
      if (name === "gray_enclosure_heat_flows")
        assert.deepEqual(
          actual,
          flat.map((value): number[] => [value]),
        );
    }
  });
}
await test("Given invalid inputs in each module, when called, then Excel errors name the input", (): void => {
  for (const [name, values, field] of [
    ["summation_remainder", [-1], "known"],
    ["sphere_to_coaxial_disk", [0, 1], "r"],
    ["strips_common_edge", [1, 1, Math.PI], "angle"],
    ["parallel_cylinders", [1, 1], "d"],
    ["shielded_plates_exchange", [1, 1, 1, 0.5], "shields"],
    ["shielded_plates_exchange", [1, 1, 1, 65536], "shields"],
    ["shielded_plates_exchange", [1, 1, 1, NaN], "shields"],
    ["gray_enclosure_heat_flows", [0.5], "n"],
  ] as const) {
    assert.throws(
      (): unknown =>
        Reflect.apply(
          bound[name] as (...args: never[]) => unknown,
          undefined,
          input(name, [...values]),
        ),
      new RegExp(`#(?:NUM|VALUE)!:.*${field}`),
    );
  }
});
