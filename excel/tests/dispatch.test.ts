import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, STATUS, ViewfactorError } from "../../wasm/js/viewfactor.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given no engine, when accessed, then initialization is required", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});

const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
const wrapper = await load(await readFile(wasmPath));
setEngine(wrapper);

await test("Given wasm, when cylinder functions run, then every result has wrapper bits", (): void => {
  const pairs = [
    [functions.cylinder_end_to_end, wrapper.f64.cylinderEndToEnd],
    [functions.cylinder_end_to_side, wrapper.f64.cylinderEndToSide],
    [functions.cylinder_side_to_end, wrapper.f64.cylinderSideToEnd],
    [functions.cylinder_side_to_self, wrapper.f64.cylinderSideToSelf],
  ] as const;
  for (const [actual, expected] of pairs) {
    for (const [r, h] of [[1, 2], [1e-30, 1e-30], [1, 1e6], [1e6, 1]] as const) {
      assert.equal(actual(r, h), expected(r, h));
    }
  }
});

await test("Given invalid lengths, when called, then NUM names the input", (): void => {
  for (const [r, h, input] of [[0, 1, "r"], [1, -1, "h"], [NaN, 1, "r"]] as const) {
    assert.throws((): number => functions.cylinder_end_to_end(r, h), {
      message: new RegExp(`#NUM!.*${input}`),
    });
  }
});

await test("Given wrapper errors, when mapped, then the factory receives the Excel code", (): void => {
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  for (const [status, name, expected] of [
    [STATUS.INVALID_INPUT, "invalid_input", "#NUM!"],
    [STATUS.NO_VALUE, "no_value", "#NUM!"],
    [STATUS.BAD_CALL, "bad_call", "#VALUE!"],
  ] as const) {
    assert.throws((): unknown => call((): never => {
      throw new ViewfactorError(status, name, "r", "test reason");
    }), new RegExp(`${expected}.*r.*test reason`));
  }
  const unrelated = new TypeError("unrelated");
  assert.throws((): unknown => call((): never => { throw unrelated; }), unrelated);
  assert.equal(call((): number => 7), 7);
});
