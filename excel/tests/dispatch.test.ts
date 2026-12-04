import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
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

await test(
  "Given wasm, when cylinder functions run, then every result has wrapper bits",
  (): void => {
    const pairs = [
      [functions.cylinder_end_to_end, "cylinderEndToEnd"],
      [functions.cylinder_end_to_side, "cylinderEndToSide"],
      [functions.cylinder_side_to_end, "cylinderSideToEnd"],
      [functions.cylinder_side_to_self, "cylinderSideToSelf"],
    ] as const;
    for (const [actual, expected] of pairs) {
      for (const [r, h] of [
        [1, 2],
        [1e-30, 1e-30],
        [1, 1e6],
        [1e6, 1],
      ] as const) {
        assert.equal(actual(r, h), wrapper.f64[expected](r, h));
      }
    }
  },
);

await test("Given invalid lengths, when called, then NUM names the input", (): void => {
  for (const [r, h, input] of [
    [0, 1, "r"],
    [1, -1, "h"],
    [NaN, 1, "r"],
  ] as const) {
    assert.throws((): number => functions.cylinder_end_to_end(r, h), {
      message: new RegExp(`#NUM!.*${input}`),
    });
  }
});

await test(
  "Given wrapper errors, when mapped, then the factory receives the Excel code",
  (): void => {
    setErrorFactory((code, message): Error => new Error(`${code}: ${message}`));
    for (const [status, name, expected] of [
      [STATUS.INVALID_INPUT, "invalid_input", "#NUM!"],
      [STATUS.NO_VALUE, "no_value", "#NUM!"],
      [STATUS.BAD_CALL, "bad_call", "#VALUE!"],
    ] as const) {
      assert.throws(
        (): unknown =>
          call((): never => {
            throw new ViewfactorError(status, name, "r", "test reason");
          }),
        new RegExp(`${expected}.*r.*test reason`),
      );
    }
    const unrelated = new TypeError("unrelated");
    assert.throws(
      (): unknown =>
        call((): never => {
          throw unrelated;
        }),
      unrelated,
    );
    assert.equal(call((): number => 7), 7);
  },
);

const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const policy = gate.split("python3 -I - <<'CHECK'\n")[1]?.split("\nCHECK")[0];
assert.ok(policy, "Excel lint exception checker must be present");

await test("Given missing lint tools, when gate checks run, then skips are explicit", (): void => {
  const section = gate.slice(gate.indexOf('step "Excel: tsc'), gate.indexOf('step "Excel: manifest'));
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -eu
step() { :; }
have() { echo "SKIPPED: $1 is not installed"; return 1; }
JS_TOOLS=/nonexistent
${section}
printf '\\nGATE GREEN\\n'
`,
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 0, result.stdout + result.stderr);
  for (const tool of ["tsc", "eslint", "prettier"]) {
    assert.match(result.stdout, new RegExp(`SKIPPED:.*${tool}`));
  }
  assert.match(result.stdout, /GATE GREEN\n$/);
});

await test(
  "Given malformed lint exceptions, when checked, then file and line are reported",
  (): void => {
    mkdirSync("target/excel", { recursive: true });
    const directory = mkdtempSync("target/excel/policy-");
    const file = `${directory}/invalid.ts`;
    const checker = policy.replace('Path("excel")', "Path(sys.argv[1])");
    const directive = "// eslint-" + "disable";
    for (const comment of [
      directive,
      `${directive}-next-line -- reason`,
      `${directive}-next-line no-console`,
      `${directive}-next-line no-console -- `,
    ]) {
      writeFileSync(file, `${comment}\n`);
      const result = spawnSync("python3", ["-I", "-c", checker, directory], { encoding: "utf8" });
      assert.equal(result.status, 1, result.stderr);
      assert.ok(result.stdout.includes(`${file}:1:`), result.stdout);
    }
    writeFileSync(file, `${directive}-next-line no-console -- deliberate test output\n`);
    assert.equal(spawnSync("python3", ["-I", "-c", checker, directory]).status, 0);
  },
);
