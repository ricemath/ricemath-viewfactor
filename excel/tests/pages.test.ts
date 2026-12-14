import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/viewfactor.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Cells = number[][];
type Worksheet = (...args: (number | Cells)[]) => number | Cells;

const documentUrl = new URL("../../docs/excel.md", import.meta.url);

/** Format a number with 12 significant digits and no trailing zeros. */
function show(value: number): string {
  return String(Number(value.toPrecision(12)));
}

/** Run the setup lines and the formula of one page example; return the printed result. */
function run(lines: string[]): { name: string; output: string; expected: string } {
  const ranges = new Map<string, Cells>();
  let formula = "";
  for (const line of lines.slice(0, -1)) {
    const held = /^([A-Z]+\d+:[A-Z]+\d+) holds (.*)$/.exec(line);
    if (held?.[1] !== undefined && held[2] !== undefined)
      ranges.set(
        held[1],
        held[2].split("; ").map((row): number[] => row.split(", ").map(Number)),
      );
    else formula = line;
  }
  const call = /^=VIEWFACTOR\.([A-Z0-9_]+)\((.*)\)$/.exec(formula);
  assert.ok(call?.[1] !== undefined && call[2] !== undefined, `Bad formula: ${formula}`);
  const args = call[2]
    .split(",")
    .map((token): number | Cells => ranges.get(token) ?? Number(token));
  const name = call[1].toLowerCase();
  const worksheet = (functions as unknown as Record<string, Worksheet>)[name];
  assert.ok(worksheet !== undefined, `No function for ${name}`);
  const result = worksheet(...args);
  const numbers = typeof result === "number" ? [result] : result.flat();
  return {
    name: call[1],
    output: numbers.map(show).join(" "),
    expected: lines[lines.length - 1] ?? "",
  };
}

await test("Given each function section, when its example runs, then the result matches the page", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
  assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
  setEngine(await load(await readFile(wasmPath)));
  setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
  const document = readFileSync(documentUrl, "utf8");
  const start = document.indexOf("\n## Functions\n");
  const end = document.indexOf("\n## Errors\n");
  const section = document.slice(start, end);
  const examples = [...section.matchAll(/^ {2}```text\n([\s\S]*?)\n {2}```$/gm)];
  assert.ok(examples.length >= 45, `Only ${String(examples.length)} examples found`);
  for (const example of examples) {
    const lines = (example[1] ?? "").split("\n").map((line): string => line.slice(2));
    const { name, output, expected } = run(lines);
    assert.equal(output, expected, `docs/excel.md: example of ${name} differs`);
  }
});
