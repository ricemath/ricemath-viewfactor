// Replays the R lines of the native example fixture_results through the WebAssembly module and
// compares status, bits (NaN by bits) and the detail field.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
import { readFileSync } from 'node:fs';
import { load, ViewfactorError } from '../js/viewfactor.js';

const [wasmPath, tablePath] = process.argv.slice(2);
if (!wasmPath || !tablePath) {
  console.error('usage: node replay.mjs <module.wasm> <fixture_results.tsv>');
  process.exit(2);
}

const MAX_DIFFERENCES = 20;
const doubles = new Float64Array(1);
const words = new BigUint64Array(doubles.buffer);
const bitsOf = (x) => {
  doubles[0] = x;
  return words[0];
};
const valueOf = (hex) => {
  words[0] = BigInt(`0x${hex}`);
  return doubles[0];
};
const list = (text) => (text === '-' ? [] : text.split(','));
const hexOf = (x) => bitsOf(x).toString(16).padStart(16, '0');

const bytes = readFileSync(wasmPath);
const module = await WebAssembly.compile(bytes);
const imports = WebAssembly.Module.imports(module);
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(module);

const differences = [];
const note = (text) => {
  if (differences.length < MAX_DIFFERENCES) differences.push(text);
};
let rows = 0;
let end = null;
let failures = 0;
const seen = new Set();

// The outcome of one call: status, result bits, detail field.
function outcome(type, name, args) {
  try {
    const r = m[type].call(name, args);
    return { status: 0, bits: (Array.isArray(r) ? r : [r]).map(hexOf), field: '-' };
  } catch (e) {
    if (!(e instanceof ViewfactorError)) throw e;
    return { status: e.status, bits: [], field: e.detail?.field || '-' };
  }
}

for (const line of readFileSync(tablePath, 'utf8').split('\n')) {
  if (line === '') continue;
  const f = line.split('\t');
  if (line.startsWith('END ')) {
    end = Number(line.slice(4));
    continue;
  }
  if (f[0] !== 'R' || f.length !== 8) {
    note(`bad line: ${line.slice(0, 80)}`);
    failures += 1;
    continue;
  }
  const [, type, number, at, args, results, status, field] = f;
  rows += 1;
  seen.add(Number(number));
  const got = outcome(type, m.functionNames[Number(number)], list(args).map(valueOf));
  const wantBits = list(results);
  const same =
    got.status === Number(status) &&
    got.field === field &&
    got.bits.length === wantBits.length &&
    got.bits.every((b, i) => b === wantBits[i]);
  if (!same) {
    failures += 1;
    note(
      `${at} ${type} f${number}: native ${status} ${field} [${wantBits}], wasm ${got.status} ${got.field} [${got.bits}]`,
    );
  }
}

if (end !== rows) {
  failures += 1;
  note(`END says ${end}, ${rows} R lines read`);
}
for (let n = 0; n < m.functionNames.length; n += 1) {
  // polygon.tsv has polygon columns, not argument columns: wasm/tests/polygon.mjs replays it.
  if (!seen.has(n) && m.functionNames[n] !== 'polygon_view_factor') {
    failures += 1;
    note(`function ${n} (${m.functionNames[n]}) has no R line`);
  }
}

// Three named members give what `call` gives.
const same = (a, b) => {
  const x = [a].flat().map(bitsOf);
  const y = [b].flat().map(bitsOf);
  return x.length === y.length && x.every((v, i) => v === y[i]);
};
const named = [
  ['parallelRectangles', 'parallel_rectangles', [1, 2, 3], [1, 2, 3]],
  ['coaxialCylindersOuterToInner', 'coaxial_cylinders_outer_to_inner', [0.5, 1, 2], [0.5, 1, 2]],
  [
    'grayEnclosureHeatFlows',
    'gray_enclosure_heat_flows',
    [2, [0, 1, 1, 0], [1, 1], [1, 0.35], [1000, 500]],
    [2, 0, 1, 1, 0, 1, 1, 1, 0.35, 1000, 500],
  ],
];
for (const type of ['f64', 'f32']) {
  for (const [member, name, memberArgs, flat] of named) {
    if (!same(m[type][member](...memberArgs), m[type].call(name, flat))) {
      failures += 1;
      note(`member ${type}.${member} differs from call(${name})`);
    }
  }
}

if (failures > 0) {
  for (const d of differences) console.error(`wasm replay: ${d}`);
  console.error(`wasm replay: ${failures} differences`);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
