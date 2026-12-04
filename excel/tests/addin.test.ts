import assert from "node:assert/strict";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
const root = path.resolve(import.meta.dirname, "../..");
function sandbox(check: (dir: string) => void): void {
  mkdirSync(path.join(root, "target/excel"), { recursive: true });
  const dir = mkdtempSync(path.join(root, "target/excel/addin-test-"));
  try {
    cpSync(path.join(root, "excel"), path.join(dir, "excel"), { recursive: true });
    check(dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: dir,
    encoding: "utf8",
  });
}
await test("Given JSDoc, when checked, then 45 generated functions match", (): void => {
  const result = run(root, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: {
      id: string;
      parameters: { dimensionality: string }[];
      result: { dimensionality: string };
    }[];
  };
  assert.equal(metadata.functions.length, 45);
  assert.equal(new Set(metadata.functions.map((fn): string => fn.id)).size, 45);
  assert.equal(
    metadata.functions.find((fn): boolean => fn.id === "SUMMATION_REMAINDER")?.parameters[0]
      ?.dimensionality,
    "matrix",
  );
  assert.equal(
    metadata.functions.find((fn): boolean => fn.id === "GRAY_ENCLOSURE_HEAT_FLOWS")?.result
      .dimensionality,
    "matrix",
  );
});
await test("Given changed or missing JSDoc text, when checked, then the function is named", (): void => {
  sandbox((dir): void => {
    const file = path.join(dir, "excel/src/functions.ts");
    const source = readFileSync(file, "utf8");
    for (const changed of [
      source.replace("@param r Radius", "@param r Changed radius"),
      source.replace(/@param r [^\n]+/, "@param r"),
      source.replace(
        "View factor from one end disk of a closed right circular cylinder to the other.",
        "",
      ),
    ]) {
      writeFileSync(file, changed);
      const result = run(dir, "functions-json", "--check");
      assert.notEqual(result.status, 0);
      assert.match(String(result.stderr), /CYLINDER_END_TO_END/);
    }
  });
});
await test("Given invalid manifest resources or XML, when checked, then validation fails", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  sandbox((dir): void => {
    const file = path.join(dir, "excel/manifest.xml");
    const source = readFileSync(file, "utf8");
    for (const changed of [
      source.replace("VIEWFACTOR", "WRONG"),
      source.replace("functions.html", "missing.html"),
      source.replace("</OfficeApp>", "</Wrong>"),
      source.replace("0.1.0.0", "9.0.0.0"),
      source.replace('resid="metadata"', 'resid="absent"'),
      source.replace('<bt:Url id="metadata"', '<bt:Url id="page"'),
      source.replace("Radiation view factors", "Radiation &bogus; view factors"),
      source.replace("</ProviderName>", " &bogus;</ProviderName>"),
    ]) {
      writeFileSync(file, changed);
      assert.notEqual(run(dir, "check-manifest").status, 0, changed);
    }
    writeFileSync(file, source);
    rmSync(path.join(dir, "excel/src/functions.html"));
    assert.notEqual(run(dir, "build", "dist").status, 0);
  });
});
await test("Given registration, when Office loads, then its map matches every metadata id", async (): Promise<void> => {
  let ready: (() => Promise<void>) | undefined;
  Object.assign(globalThis, {
    Office: {
      onReady: (fn: () => Promise<void>): void => {
        ready = fn;
      },
    },
  });
  const { associations } = await import("../src/register.ts");
  const metadata = JSON.parse(
    readFileSync(path.join(root, "excel/generated/functions.json"), "utf8"),
  ) as { functions: { id: string }[] };
  assert.deepEqual(
    Object.keys(associations).sort(),
    metadata.functions.map((fn): string => fn.id).sort(),
  );
  assert.ok(ready);
  const functions = await import("../src/functions.ts");
  for (const [id, fn] of Object.entries(associations))
    assert.equal(fn, functions[id.toLowerCase() as keyof typeof functions]);
  Object.assign(globalThis, {
    fetch: (): Promise<Response> => Promise.resolve(new Response(null, { status: 404 })),
  });
  await assert.rejects(ready, /Wasm fetch failed: 404/);
});
