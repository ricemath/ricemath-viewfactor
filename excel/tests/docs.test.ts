import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { example } from "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const sourceUrl = new URL("../examples/example.ts", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.ok(start >= 0, "Example output marker is missing");
  const fence = document.indexOf(`\n\`\`\`${language}\n`, start);
  assert.ok(fence >= 0, `Missing ${language} block after example marker`);
  const content = fence + language.length + 5;
  const end = document.indexOf("\n```", content);
  assert.ok(end >= 0, `Unclosed ${language} block`);
  return {
    text: document.slice(content, end) + "\n",
    line: document.slice(0, content).split("\n").length,
  };
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text");
  const lines = expected.text.split("\n");
  const actual = output.split("\n");
  for (let i = 0; i < Math.max(lines.length, actual.length); i++)
    assert.equal(actual[i], lines[i], `docs/excel.md:${String(expected.line + i)}: output differs`);
}

await test("Given the document, when read, then required sections and all function ids exist", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`## ${section}\n`), section);
  assert.match(document, /Build and sideload/i);
  assert.match(document, /Choose the Office add-in or XLL for your Excel host/i);
  assert.doesNotMatch(
    document,
    /not\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)/i,
  );
  assert.ok(!document.includes("TODO"));
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions)
    assert.ok(document.includes(`| \`VIEWFACTOR.${id}\` |`), `Missing function table row: ${id}`);
});

await test("Given the example source, when documented, then the ts block matches exactly", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts").text,
    readFileSync(sourceUrl, "utf8"),
  );
});

await test("Given wasm, when the example runs, then its output matches the document", async (): Promise<void> => {
  const wasmPath = process.env.RICEMATH_VIEWFACTOR_WASM;
  assert.ok(wasmPath, "RICEMATH_VIEWFACTOR_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", fileURLToPath(sourceUrl), wasmPath],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.stdout, await example(wasmPath));
  compareOutput(readFileSync(documentUrl, "utf8"), result.stdout);
});

await test("Given one changed output line, when compared, then its document line is named", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const expected = block(document, "text");
  const lines = expected.text.trimEnd().split("\n");
  for (const [index, line] of lines.entries()) {
    const changed = document.replace(expected.text, expected.text.replace(line, `${line} changed`));
    assert.throws(
      (): void => {
        compareOutput(changed, expected.text);
      },
      { message: new RegExp(`docs/excel\\.md:${String(expected.line + index)}:`) },
    );
  }
});
