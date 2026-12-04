import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, numbers, results } from "./lib/fixtures.ts";
const names =
  `summation_remainder two_surface_exchange reradiating_exchange shielded_plates_exchange
 gray_enclosure_heat_flows sphere_to_coaxial_disk sphere_to_rectangle_corner concentric_spheres
 sphere_to_parallel_rectangle_offset sphere_to_coaxial_annulus sphere_to_triangle crossed_strings
 parallel_strips strips_common_edge parallel_strips_offset parallel_cylinders concentric_cylinders
 plane_to_tube_row strip_to_cylinder parallel_cylinders_unequal`.split(/\s+/);
const bound = functions as Record<string, (...args: never[]) => unknown>;
const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
const resultsPath = process.env.RICEMATH_VIEWFACTOR_RESULTS;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
assert.ok(resultsPath, "RICEMATH_VIEWFACTOR_RESULTS must name the native results file");
const wrapper = await load(readFileSync(wasmPath));
setEngine(wrapper);
const rows = results(resultsPath);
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
for (const name of names) {
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits match`, (): void => {
    const valid = rows
      .filter((row): boolean => wrapper.functionNames[Number(row[2])] === name && row[6] === "0")
      .slice(0, 2);
    assert.equal(valid.length, 2, name);
    for (const row of valid) {
      const values = numbers(row[4] ?? "-");
      const fn = bound[name];
      assert.ok(fn);
      const actual = Reflect.apply(fn, undefined, input(name, values)) as number | number[][];
      const member = name.replace(/_([a-z0-9])/g, (_, letter: string): string =>
        letter.toUpperCase(),
      );
      const expected = Reflect.apply(
        wrapper.f64[member as keyof typeof wrapper.f64].bind(wrapper.f64),
        undefined,
        input(name, values),
      ) as number | readonly number[];
      const flat = typeof actual === "number" ? [actual] : actual.flat();
      assert.deepEqual(
        flat.map(bits),
        (typeof expected === "number" ? [expected] : expected).map(bits),
      );
      if (name === "gray_enclosure_heat_flows")
        assert.ok(Array.isArray(actual) && actual.every((row): boolean => row.length === 1));
    }
  });
}
await test("Given invalid module inputs, when called, then Excel NUM names the input", (): void => {
  assert.throws((): number => functions.summation_remainder([[-1]]), /#NUM!.*known/);
  assert.throws((): number => functions.sphere_to_coaxial_disk(0, 1), /#NUM!.*r/);
  assert.throws((): number => functions.strips_common_edge(1, 1, Math.PI), /#NUM!.*angle/);
  assert.throws((): number => functions.parallel_cylinders(1, 1), /#NUM!.*d/);
});
await test("Given invalid integers, when called, then VALUE names the input", (): void => {
  for (const count of [NaN, Infinity, -1, 0.5, 65536])
    assert.throws(
      (): number => functions.shielded_plates_exchange(1, 1, 1, count),
      /#VALUE!.*shields/,
    );
  for (const n of [NaN, Infinity, 0, -1, 0.5, 4097])
    assert.throws(
      (): number[][] => functions.gray_enclosure_heat_flows(n, [], [], [], []),
      /#VALUE!.*n/,
    );
});
