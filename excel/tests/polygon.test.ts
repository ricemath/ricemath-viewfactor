import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));

function corners(text: string): number[][] {
  const values = text.split(" ").map(Number);
  return Array.from({ length: values.length / 3 }, (_, i): number[] =>
    values.slice(3 * i, 3 * i + 3),
  );
}

await test("Given the reference rows, when POLYGON_VIEW_FACTOR runs, then F from a to b is within the row tolerance", (): void => {
  const lines = readFileSync("tests/fixtures/polygon.tsv", "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"))
    .slice(1);
  assert.equal(lines.length, 22);
  for (const line of lines) {
    const f = line.split("\t");
    const row = functions.polygon_view_factor(corners(f[3] ?? ""), corners(f[4] ?? ""));
    assert.equal(row.length, 1);
    const [values = []] = row;
    assert.equal(values.length, 5);
    assert.ok(Math.abs((values[0] ?? Number.NaN) - Number(f[5])) <= Number(f[2]), f[1]);
  }
});

await test("Given a polygon with two corners, when POLYGON_VIEW_FACTOR runs, then it gives #NUM! naming a", (): void => {
  const b = [
    [0, 0, 1],
    [0, 1, 1],
    [1, 1, 1],
  ];
  assert.throws(
    (): number[][] =>
      functions.polygon_view_factor(
        [
          [0, 0, 0],
          [1, 0, 0],
        ],
        b,
      ),
    /#NUM!.*a/,
  );
});
