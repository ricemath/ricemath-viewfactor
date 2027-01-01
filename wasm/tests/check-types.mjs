// Checks the names of viewfactor.d.ts against viewfactor.js, the loaded module and package.json.
// Usage: node check-types.mjs <module.wasm>
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const wasmPath = process.argv[2];
if (!wasmPath) {
  console.error('usage: node check-types.mjs <module.wasm>');
  process.exit(2);
}
const here = (name) => fileURLToPath(new URL(`../js/${name}`, import.meta.url));
const source = readFileSync(here('viewfactor.js'), 'utf8');
const declarations = readFileSync(here('viewfactor.d.ts'), 'utf8');
const pack = JSON.parse(readFileSync(here('package.json'), 'utf8'));
const namespace = await import('../js/viewfactor.js');

const problems = [];
const same = (what, a, b) => {
  const left = [...new Set(a)].sort();
  const right = [...new Set(b)].sort();
  for (const x of left) if (!right.includes(x)) problems.push(`${what}: ${x} is only in the first list`);
  for (const x of right) if (!left.includes(x)) problems.push(`${what}: ${x} is only in the second list`);
};
const all = (text, pattern) => [...text.matchAll(pattern)].map((r) => r[1]);

// Value exports of the JavaScript file: written one by one, so the list can be read.
if (/^export\s*\{/m.test(source) || /^export\s+default\b/m.test(source)) {
  problems.push('viewfactor.js uses `export {` or `export default`');
}
const jsValues = all(source, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+([A-Za-z_$][\w$]*)/gm);
same('value exports of viewfactor.js and the module namespace', jsValues, Object.keys(namespace));

// Declarations: each value export has one, and each declared value is exported.
const dtsValues = all(
  declarations,
  /^export\s+(?:declare\s+)?(?:const|let|var|class|function)\s+([A-Za-z_$][\w$]*)/gm,
);
same('value exports of viewfactor.js and viewfactor.d.ts', jsValues, dtsValues);

// `Functions` has the members of `f64`, `call` included.
const body = /export interface Functions extends NumberForms \{([\s\S]*?)\n\}/.exec(declarations);
const forms = readFileSync(here('number-forms.d.ts'), 'utf8');
const declared = body ? all(body[1] + forms, /^\s+([A-Za-z_$][\w$]*)\s*[(:]/gm) : [];
if (!body) problems.push('viewfactor.d.ts has no interface Functions');
const m = await namespace.load(readFileSync(wasmPath));
same('Functions of viewfactor.d.ts and the members of f64', declared, Object.keys(m.f64));
same('members of f64 and f32', Object.keys(m.f64), Object.keys(m.f32));

// The package declares public access and has no runtime dependency.
if (pack.publishConfig?.access !== "public") problems.push("package.json has no public access declaration");
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  if (pack[key] !== undefined) problems.push(`package.json has ${key}`);
}

if (problems.length > 0) {
  for (const p of problems) console.error(`types check: ${p}`);
  process.exit(1);
}
console.log(
  `types check: ${jsValues.length} value exports, ${declared.length} members of Functions, no package dependencies`,
);
