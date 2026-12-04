import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixtures, numbers, results } from "./lib/fixtures.ts";
const resultsPath = process.env.RICEMATH_VIEWFACTOR_RESULTS;
assert.ok(resultsPath, "RICEMATH_VIEWFACTOR_RESULTS must name the native results file");
const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
const wrapper = await load(readFileSync(wasmPath));
setEngine(wrapper);
const bound = functions as Record<string, (...args: never[]) => number>;
await test("Given the part 2 API, when inspected, then all 25 functions exist", (): void => {
  for (const id of [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 20, 21, 22, 23, 24, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36,
  ]) {
    const name = wrapper.functionNames[id];
    assert.ok(name);
    assert.equal(typeof bound[name], "function", name);
  }
});
await test("Given native results, when replayed, then bound functions match bits or Excel errors", (t): void => {
  const source = fixtures();
  let replayed = 0;
  const seen = new Set<string>();
  const unbound = new Map<string, number>();
  for (const row of results(resultsPath)) {
    const [, , id, at, args, output, status, field] = row;
    assert.ok(id && at && args && output && status && field);
    const fixture = source.get(at);
    assert.ok(fixture, at);
    const name = wrapper.functionNames[Number(id)];
    assert.equal(name, fixture.function, at);
    assert.ok(name);
    const fn = bound[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const values = numbers(args);
    const input =
      name === "parallel_rectangles_offset" || name === "perpendicular_rectangles_offset"
        ? [[values.slice(0, 4)], [values.slice(4, 8)], ...values.slice(8)]
        : values;
    const invoke = (): number => Reflect.apply(fn, undefined, input) as number;
    if (Number(status) === 0) {
      assert.equal(fixture.error, "-", at);
      assert.equal(bits(invoke()), output, at);
    } else {
      const kind = Number(status) & 255;
      assert.equal(fixture.error, kind === 1 ? `InvalidInput:${field}` : "NoValue", at);
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(`${code}:`) &&
          (field === "-" || error.message.includes(`(${field})`)),
        at,
      );
    }
    seen.add(at);
    replayed += 1;
  }
  for (const [at, fixture] of source) {
    if (!at.split(":")[0]?.endsWith("_f32") && fixture.function && bound[fixture.function])
      assert.ok(seen.has(at), at);
  }
  assert.ok(replayed > 0);
  t.diagnostic(
    `Replayed ${String(replayed)} f64 R lines; unbound ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});
await test("Given empty and signed-zero bit fields, when decoded, then none and bits survive", (): void => {
  assert.deepEqual(numbers("-"), []);
  assert.equal(bits(numbers("8000000000000000")[0] ?? NaN), "8000000000000000");
  assert.throws((): number[] => numbers("xyz"));
});
