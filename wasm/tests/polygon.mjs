// Tests of polygonViewFactor of wasm/js/viewfactor.js against tests/fixtures/polygon.tsv.
// Usage: node --test wasm/tests/polygon.mjs [path to ricemath_viewfactor_wasm.wasm]
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { load, ViewfactorError } from '../js/viewfactor.js';

const root = fileURLToPath(new URL('../../', import.meta.url));
const wasmPath = process.argv.find((a) => a.endsWith('.wasm')) ?? `${root}target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm`;
const { f64, f32, functionNames } = await load(readFileSync(wasmPath));

const points = (text) => {
  const v = text.split(' ').map(Number);
  return Array.from({ length: v.length / 3 }, (_, i) => v.slice(3 * i, 3 * i + 3));
};
const rows = readFileSync(`${root}tests/fixtures/polygon.tsv`, 'utf8').split('\n')
  .filter((l) => l !== '' && !l.startsWith('#')).slice(1).map((l) => {
    const f = l.split('\t');
    return { name: f[1], tol: Number(f[2]), a: points(f[3]), b: points(f[4]), want: Number(f[5]) };
  });

test('the module lists the polygon function', () => {
  assert.ok(functionNames.includes('polygon_view_factor'));
});

test('the 22 reference rows agree within the tolerance of the Rust test', () => {
  assert.equal(rows.length, 22);
  for (const row of rows) {
    const r = f64.polygonViewFactor(row.a, row.b);
    assert.ok(Math.abs(r.fAb - row.want) <= row.tol, `${row.name}: ${r.fAb} vs ${row.want}`);
    assert.ok(Math.abs(r.fBa * r.areaB - r.fAb * r.areaA) <= 1e-12, row.name);
    assert.ok(r.errorEstimate >= 0 && r.errorEstimate < 1e-8, row.name);
  }
});

const a = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0]];
const b = [[0, 0, 1], [0, 1, 1], [1, 1, 1], [1, 0, 1]];

test('f32 agrees with the closed form of two unit squares within 2e-4', () => {
  assert.ok(Math.abs(f32.polygonViewFactor(a, b).fAb - f64.parallelRectangles(1, 1, 1)) < 2e-4);
});

test('invalid input gives a ViewfactorError that names the argument', () => {
  const named = (fn, input) => assert.throws(fn, (e) => e instanceof ViewfactorError && e.code === 'invalid_input' && e.input === input);
  named(() => f64.polygonViewFactor(a.slice(0, 2), b), 'a');
  named(() => f64.polygonViewFactor(a, [[0, 0, 1], [0, 1, 1], [1, 1, 1.5], [1, 0, 1]]), 'b');
  named(() => f64.polygonViewFactor(a, b, { maxDepth: 49 }), 'options');
  assert.throws(() => f64.polygonViewFactor('a', b), (e) => e instanceof ViewfactorError && e.code === 'bad_call');
});
