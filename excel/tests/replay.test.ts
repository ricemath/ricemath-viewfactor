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
const bound = functions as Record<string, (...args: never[]) => unknown>;
// Excel cells carry double precision numbers, with no bigint or explicit precision type.
// Named WASM number forms are covered by the existing plain custom function.
const numberForm = /(?:F32|Ratio)$/;
const docs = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
function coverage(api: typeof wrapper.f64, bindings: typeof bound, source: string): void {
  for (const member of Object.keys(api).filter((name): boolean => name !== "call")) {
    const name = member
      .replace(numberForm, "")
      .replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof bindings[name], "function", `Missing custom function for ${member}`);
    const blocks = [...source.matchAll(/\/\*\*([\s\S]*?)\*\/\s*export function (\w+)/g)];
    assert.equal(
      blocks.filter(
        (block): boolean =>
          block[2] === name &&
          new RegExp(`@customfunction ${name.toUpperCase()}\\s`).test(block[1] ?? ""),
      ).length,
      1,
      `Missing or duplicate custom function annotation for ${member}`,
    );
  }
}
await test("Given f64 members, when inspected, then every member has one custom function", (): void => {
  coverage(wrapper.f64, bound, docs);
});
await test("Given a missing binding, when coverage runs, then it names the member", (): void => {
  for (const member of Object.keys(wrapper.f64).filter((name): boolean => name !== "call")) {
    const name = member
      .replace(numberForm, "")
      .replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    const missing = Object.fromEntries(
      Object.entries(bound).filter(([key]): boolean => key !== name),
    );
    assert.throws(
      (): void => {
        coverage(wrapper.f64, missing, docs);
      },
      new RegExp(member.replace(numberForm, "")),
    );
  }
});
function argumentsFor(name: string, values: number[]): unknown[] {
  if (name === "summation_remainder") return [[values]];
  if (name === "sphere_to_triangle")
    return [[values.slice(0, 3)], [values.slice(3, 6)], [values.slice(6)]];
  if (name === "parallel_rectangles_offset" || name === "perpendicular_rectangles_offset")
    return [[values.slice(0, 4)], [values.slice(4, 8)], ...values.slice(8)];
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
await test("Given native results, when replayed, then bound functions match bits or Excel errors", (t): void => {
  const source = fixtures();
  let replayed = 0;
  const seen = new Set<string>();
  const members = new Set<string>();
  const rows = results(resultsPath);
  for (const row of rows) {
    const [, , id, at, args, output, status, field] = row;
    assert.ok(id && at && args && output && status && field);
    const fixture = source.get(at);
    assert.ok(fixture, at);
    const name = wrapper.functionNames[Number(id)];
    assert.equal(name, fixture.function, at);
    assert.ok(name);
    const fn = bound[name];
    assert.ok(fn, `Missing custom function for ${name}`);
    const invoke = (): number | number[][] =>
      Reflect.apply(fn, undefined, argumentsFor(name, numbers(args))) as number | number[][];
    if (Number(status) === 0) {
      assert.equal(fixture.error, "-", at);
      const value = invoke();
      const flat = typeof value === "number" ? [value] : value.flat();
      assert.equal(flat.map(bits).join(","), output, at);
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
    members.add(name);
    seen.add(at);
    replayed += 1;
  }
  for (const [at, fixture] of source) {
    if (
      !at.split(":")[0]?.endsWith("_f32") &&
      fixture.function &&
      fixture.function !== "gray_enclosure_heat_flows"
    )
      assert.ok(seen.has(at), at);
  }
  // polygon.tsv has polygon columns, not argument columns: polygon.test.ts replays it.
  for (const name of wrapper.functionNames)
    assert.ok(members.has(name) || name === "polygon_view_factor", `No R lines for ${name}`);
  assert.equal(replayed, rows.length);
  t.diagnostic(`Replayed ${String(replayed)} f64 R lines across ${String(members.size)} functions`);
});
