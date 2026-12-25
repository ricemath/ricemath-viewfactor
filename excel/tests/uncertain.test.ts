import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { uncertainFunctions } from "../src/uncertain.ts";

const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
const custom = uncertainFunctions() as Record<string, (...args: unknown[]) => unknown[][]>;
const plain = functions as unknown as Record<string, (...args: unknown[]) => number>;
const reference = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
)
  .trim()
  .split("\n")
  .slice(1)
  .map((line) => line.split("\t"));
const list = (text: string | undefined): number[] => (text ?? "").split(",").map(Number);
const near = (a: number, b: number): boolean =>
  Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(b), 1e-12);
// The Excel arguments of a reference row: inputs, then standard deviations; a rectangle is a range.
function excelArguments(
  name: string,
  x: number[],
  u: number[],
): { plain: unknown[]; uncertain: unknown[] } {
  if (name === "parallel_rectangles_offset")
    return {
      plain: [[x.slice(0, 4)], [x.slice(4, 8)], x[8]],
      uncertain: [[x.slice(0, 4)], [x.slice(4, 8)], x[8], [u.slice(0, 4)], [u.slice(4, 8)], u[8]],
    };
  if (name === "perpendicular_rectangles_offset")
    return {
      plain: [[x.slice(0, 4)], [x.slice(4, 8)]],
      uncertain: [[x.slice(0, 4)], [x.slice(4, 8)], [u.slice(0, 4)], [u.slice(4, 8)]],
    };
  if (name === "shielded_plates_exchange") return { plain: [...x, 2], uncertain: [...x, 2, ...u] };
  return { plain: x, uncertain: [...x, ...u] };
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree", (): void => {
  assert.ok(reference.length > 50);
  for (const [name = "", inputs, devs, , stdDev] of reference) {
    const a = excelArguments(name, list(inputs), list(devs));
    const row = custom[`${name.toUpperCase()}_U`]?.(...a.uncertain);
    assert.ok(row, name);
    const [value, sd, note] = row[0] ?? [];
    assert.equal(value, plain[name]?.(...a.plain), `${name}: value bits`);
    assert.ok(
      near(Number(sd), Number(stdDev)),
      `${name}: std_dev ${String(sd)} vs ${String(stdDev)}`,
    );
    assert.equal(note, "", `${name}: note`);
  }
});

const cylinder = custom.CYLINDER_END_TO_END_U;
assert.ok(cylinder);

await test("Given an empty std_dev cell, when called, then the result is exact", (): void => {
  const row = cylinder(1, 2, undefined, "");
  assert.deepEqual(row, [[functions.cylinder_end_to_end(1, 2), 0, ""]]);
});

await test("Given an input near its limit, when called, then the note names the input", (): void => {
  const row = cylinder(1, 2, 0.6, 0);
  assert.match(String(row[0]?.[2]), /near_limit.*r/);
  assert.ok(Number.isFinite(row[0]?.[0]));
});

await test("Given a bad std_dev or input, when called, then an error names the cause", (): void => {
  for (const bad of [-1, Infinity, NaN]) assert.throws(() => cylinder(1, 2, bad, 0), /std_dev/);
  assert.throws(() => cylinder(-1, 2, 0, 0), /#NUM!/);
});
