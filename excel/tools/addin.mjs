import {
  readFileSync,
  readdirSync,
  mkdirSync,
  writeFileSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
const root = path.resolve(import.meta.dirname, "../..");
const read = (file) => readFileSync(path.join(root, file), "utf8");
const requireThat = (ok, message) => {
  if (!ok) throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(path.join(root, "excel/src"))
    .sort()
    .filter((f) => f.endsWith(".ts"))) {
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*(number(?:\[\]\[\])?)/g,
    )) {
      const doc = match[1]
        .split("\n")
        .map((s) => s.replace(/^\s*\*?\s?/, "").trim())
        .join("\n")
        .trim();
      const id = /@customfunction\s+(\w+)/.exec(doc)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      requireThat(description, `${id}: missing description`);
      const shape = (type) => ({
        type: "number",
        dimensionality: type === "number" ? "scalar" : "matrix",
      });
      const parameters = [...match[3].matchAll(/(\w+)\s*:\s*(number(?:\[\]\[\])?)/g)].map((arg) => {
        const text = new RegExp(`@param\\s+${arg[1]}\\b([^\\n]*)`).exec(doc)?.[1]?.trim();
        requireThat(text, `${id}: missing @param ${arg[1]} text`);
        return { name: arg[1], description: text, ...shape(arg[2]) };
      });
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
    requireThat(
      (source.match(/@customfunction\b/g) ?? []).length ===
        functions.filter((f) => source.includes(`@customfunction ${f.id}`)).length,
      `${file}: unsupported custom function declaration`,
    );
  }
  // One _U function beside each plain function that has a row in the reference table: the inputs,
  // then one standard deviation for each measured input; the result is a row of three cells.
  const reference = new Set(
    read("tests/data/uncertain_reference.tsv")
      .trim()
      .split("\n")
      .slice(1)
      .map((line) => line.split("\t")[0]),
  );
  for (const f of [...functions]) {
    if (!reference.has(f.id.toLowerCase())) continue;
    const measured = f.parameters.filter((p) => p.name !== "shields");
    functions.push({
      id: `${f.id}_U`,
      name: `${f.id}_U`,
      description: `${f.description} With standard deviations: one row, value, std_dev, note.`,
      parameters: [
        ...f.parameters,
        ...measured.map((p) => ({
          name: `${p.name}_std_dev`,
          description: `Standard deviation of ${p.name}, in its unit; empty counts as 0.`,
          type: "number",
          dimensionality: p.dimensionality,
        })),
      ],
      result: { type: "any", dimensionality: "matrix" },
    });
  }
  requireThat(
    new Set(functions.map((f) => f.id)).size === functions.length,
    "Duplicate function id",
  );
  return functions;
}
function functionsJson(check) {
  const expected = JSON.stringify({ functions: metadata() }, null, 2) + "\n";
  const file = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(path.join(root, "excel/generated"), { recursive: true });
    writeFileSync(path.join(root, file), expected);
    return;
  }
  const actual = read(file).split("\n");
  const lines = expected.split("\n");
  const index = lines.findIndex((line, i) => line !== actual[i]);
  if (index >= 0 || lines.length !== actual.length) {
    const at = index < 0 ? lines.length - 1 : index;
    const id = /"id": "([^"]+)"/.exec(
      lines
        .slice(0, at + 1)
        .reverse()
        .join("\n"),
    )?.[1];
    throw new Error(`${file}:${at + 1}: ${id ?? "metadata"}: first differing line`);
  }
}
const assets = {
  "excel/src/functions.html": "excel/src/functions.html",
  "excel/generated/functions.json": "excel/generated/functions.json",
  "excel/manifest.xml": "manifest.xml",
};
function checkManifest() {
  const xml = read("excel/manifest.xml");
  const stack = [];
  let roots = 0;
  const clean = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^\s*<\?xml[^?]*\?>/, "");
  const invalidEntity = /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/;
  requireThat(!invalidEntity.test(clean), "Invalid XML entity");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  requireThat(tokens.join("") === clean, "Malformed XML");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      requireThat(!token.includes(">") && (stack.length || !token.trim()), "Invalid XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*)\s*(\/?)>$/.exec(token);
    requireThat(tag, "Malformed XML tag");
    const [, close, name, attrs, self] = tag;
    const names = [...attrs.matchAll(/([\w:.-]+)=/g)].map((m) => m[1]);
    requireThat(new Set(names).size === names.length, "Duplicate XML attribute");
    if (close) requireThat(!attrs.trim() && !self && stack.pop() === name, "Mismatched XML tag");
    else {
      if (!stack.length) roots++;
      if (!self) stack.push(name);
    }
  }
  requireThat(!stack.length && roots === 1, "Unclosed XML or multiple roots");
  const ids = [...clean.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]);
  requireThat(new Set(ids).size === ids.length, "Duplicate resource id");
  for (const match of clean.matchAll(/\bresid="([^"]+)"/g))
    requireThat(ids.includes(match[1]), `Missing resource id: ${match[1]}`);
  requireThat(/<Id>[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}<\/Id>/i.test(xml), "Invalid GUID Id");
  requireThat(
    xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`),
    "Wrong Version",
  );
  requireThat(
    /<bt:String id="namespace" DefaultValue="VIEWFACTOR"\s*\/>/.test(xml) &&
      /<Namespace resid="namespace"\s*\/>/.test(xml),
    "Wrong namespace",
  );
  const outputs = new Set([...Object.values(assets), "excel/src/register.js"]);
  for (const match of xml.matchAll(
    /(?:DefaultValue|SourceLocation|IconUrl|SupportUrl)="(https:[^"]+)"|<(?:SourceLocation|IconUrl|SupportUrl)>(https:[^<]+)</g,
  )) {
    const url = new URL(match[1] ?? match[2]);
    requireThat(
      url.origin === "https://localhost:3000" &&
        !url.search &&
        !url.hash &&
        outputs.has(url.pathname.slice(1)),
      `Missing resource: ${url}`,
    );
  }
  for (const file of [...Object.keys(assets), "excel/src/register.ts"])
    requireThat(existsSync(path.join(root, file)), `Missing manifest file: ${file}`);
}
function build(out) {
  checkManifest();
  functionsJson(true);
  requireThat(out, "build requires an output directory");
  const dir = path.resolve(out);
  const result = spawnSync(
    "tsc",
    ["-p", path.join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dir],
    { stdio: "inherit" },
  );
  requireThat(!result.error && result.status === 0, "tsc failed");
  const files = {
    ...assets,
    "wasm/js/viewfactor.js": "wasm/js/viewfactor.js",
    "excel/package.json": "package.json",
  };
  const wasm = "target/wasm/ricemath_viewfactor_wasm.wasm";
  if (existsSync(path.join(root, wasm))) files[wasm] = "excel/src/ricemath_viewfactor_wasm.wasm";
  else console.log("SKIPPED: wasm module is not built");
  for (const [source, target] of Object.entries(files)) {
    mkdirSync(path.dirname(path.join(dir, target)), { recursive: true });
    copyFileSync(path.join(root, source), path.join(dir, target));
  }
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  requireThat(!extra.length, "Unexpected arguments");
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else throw new Error("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
