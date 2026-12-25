// Tests of the { value, stdDev } records of wasm/js/viewfactor.js against the reference rows of
// tests/data/uncertain_reference.tsv.
// Usage: node --test wasm/tests/uncertain.mjs [path to ricemath_viewfactor_wasm.wasm]
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, ViewfactorError } from '../js/viewfactor.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.argv.find((a) => a.endsWith('.wasm')) ?? `${root}target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm`;
const { f64 } = await load(readFileSync(wasmPath));

const camel = (s) => s.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const rows = readFileSync(`${root}tests/data/uncertain_reference.tsv`, 'utf8')
  .trim().split('\n').slice(1).map((line) => {
    const [name, inputs, devs, gradient, stdDev] = line.split('\t');
    const list = (t) => t.split(',').map(Number);
    return { name, x: list(inputs), u: list(devs), gradient: list(gradient), stdDev: Number(stdDev) };
  });

// The arguments of the plain call, for the values x (a record or a number for each real input).
function shape(name, items) {
  if (name === 'parallel_rectangles_offset') return [items.slice(0, 4), items.slice(4, 8), items[8]];
  if (name === 'perpendicular_rectangles_offset') return [items.slice(0, 4), items.slice(4, 8)];
  if (name === 'shielded_plates_exchange') return [...items, 2];
  return items;
}
const near = (a, b, what) => {
  const tol = 1e-9 * Math.max(Math.abs(a), Math.abs(b)) + 1e-15;
  assert.ok(Math.abs(a - b) <= tol, `${what}: ${a} differs from ${b}`);
};

test('scenario: plain calls do not change', () => {
  const v = f64.parallelRectangles(1, 2, 3);
  assert.equal(typeof v, 'number');
  assert.equal(v, f64.call('parallel_rectangles', [1, 2, 3]));
  assert.equal(f64.perpendicularRectanglesOffset({ x0: 0, x1: 1, y0: 0, y1: 1 }, [1, 2, 0, 1]) > 0, true);
  let plain;
  assert.throws(() => f64.parallelRectangles(-1, 2, 3), (e) => { plain = e; return e instanceof ViewfactorError; });
  assert.throws(() => f64.parallelRectangles(-1, 2, 3), { message: plain.message });
});

test('scenario: records agree with the reference', () => {
  for (const row of rows) {
    const items = row.x.map((value, i) => ({ value, stdDev: row.u[i] }));
    const plainItems = shape(row.name, row.x);
    const r = f64[camel(row.name)](...shape(row.name, items));
    assert.equal(r.value, f64[camel(row.name)](...plainItems), `${row.name}: value bits`);
    near(r.stdDev, row.stdDev, `${row.name} stdDev`);
    assert.equal(r.gradient.length, row.gradient.length, `${row.name} gradient length`);
    row.gradient.forEach((g, i) => near(r.gradient[i], g, `${row.name} gradient ${i}`));
  }
});

test('scenario: records mix with plain numbers', () => {
  const r = f64.parallelRectangles({ value: 1, stdDev: 0.01 }, 2, 3);
  assert.equal(r.value, f64.parallelRectangles(1, 2, 3));
  const exact = f64.parallelRectangles({ value: 1, stdDev: 0 }, 2, 3);
  assert.equal(exact.stdDev, 0);
  assert.equal(exact.value, r.value);
  assert.deepEqual(r.unavailable, {});
});

test('scenario: unsupported input gives a clear error', () => {
  class Uncertain { constructor() { this.value = 1; this.corr = []; } }
  assert.throws(() => f64.parallelRectangles(new Uncertain(), 2, 3), /Uncertain/);
  for (const stdDev of [-1, Infinity, NaN]) {
    assert.throws(() => f64.parallelRectangles({ value: 1, stdDev }, 2, 3), /std_dev/);
  }
});

test('scenario: near limit gives a result and a warning', (t) => {
  const warn = t.mock.method(console, 'warn', () => {});
  const r = f64.cylinderEndToEnd({ value: 1, stdDev: 0.6 }, 2);
  assert.ok(r.warnings.some((w) => w.includes('near_limit') && w.includes('r')));
  assert.equal(warn.mock.callCount(), 1);
  assert.ok(Number.isFinite(r.value));
  const quiet = f64.cylinderEndToEnd({ value: 1, stdDev: 0.01 }, 2);
  assert.deepEqual([...quiet.warnings], []);
});

test('scenario: no wrong uncertainty at a jump', () => {
  // A nominal value that the core refuses is an error, as in the plain call.
  assert.throws(() => f64.cylinderEndToEnd({ value: -1, stdDev: 0.1 }, 2), ViewfactorError);
  // A function that has no uncertain form says so.
  assert.throws(() => f64.summationRemainder([{ value: 0.2, stdDev: 0.1 }]), /no uncertain form/);
});

test('scenario: pages and types show the plain call first', () => {
  for (const page of ['wasm/js/README.md', 'docs/wasm.md']) {
    const text = readFileSync(`${root}${page}`, 'utf8');
    const section = text.indexOf('## Numbers with an uncertainty');
    assert.ok(section > 0, `${page} has the uncertainty section`);
    assert.ok(!/uncertain/i.test(text.slice(0, section)), `${page}: no word about uncertainty before the later section`);
    const tail = text.slice(section);
    assert.ok(tail.indexOf('// Plain call') < tail.indexOf('// Uncertain call'), `${page}: plain call first`);
    assert.ok(tail.includes('Plain calls do not change'), `${page}: plain calls do not change`);
    assert.ok(tail.includes('The inputs count as independent'), `${page}: independent inputs`);
    assert.ok(tail.includes('gradient'), `${page}: shows the gradient`);
  }
  const types = readFileSync(`${root}wasm/js/viewfactor.d.ts`, 'utf8');
  const plain = types.indexOf('parallelRectangles(a: Num, b: Num, c: Num): number;');
  const measured = types.indexOf('parallelRectangles(a: Num | Measured');
  assert.ok(plain > 0 && measured > plain, 'the plain signature comes first');
});
