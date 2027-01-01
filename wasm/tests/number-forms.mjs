// Number forms from the index, including exact inputs that cannot be held as a JS number.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, ViewfactorError } from '../js/viewfactor.js';

const root = new URL('../../', import.meta.url);
const module = await load(readFileSync(new URL('target/wasm32-unknown-unknown/release/ricemath_viewfactor_wasm.wasm', root)));
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const rows = readFileSync(new URL('docs/number-forms.tsv', root), 'utf8').trim().split('\n');
const keys = rows.shift().split('\t');
const index = rows.map((line) => Object.fromEntries(line.split('\t').map((v, i) => [keys[i], v])));
const page = readFileSync(new URL('wasm/js/README.md', root), 'utf8');

test('Given the index, every available form exists or has a reason on the page', () => {
  for (const row of index) {
    for (const [column, suffix] of [['f32', 'F32'], ['ratio', 'Ratio'], ['integer', 'Ratio']]) {
      const member = camel(row.function) + suffix;
      if (row[column] === '-') {
        assert.equal(module.f64[member], undefined, member);
      } else {
        assert.ok(module.functionNames.includes(row.function) ? typeof module.f64[member] === 'function' : page.includes(`\`${row.function}\``), member);
      }
    }
  }
});

test('Given 2^53 + 1, rounded ratio forms reject the integer before rounding', () => {
  for (const api of [module.f64, module.f32]) {
    assert.throws(() => api.concentricSpheresRatio(9007199254740993n, 18014398509481984n), ViewfactorError);
    assert.throws(() => api.concentricSpheresRatio(-9007199254740993n, 2n), ViewfactorError);
    assert.throws(() => api.concentricSpheresRatio(1n << 64n, 2n), ViewfactorError);
    assert.throws(() => api.concentricSpheresRatio(1n, { num: 1n, den: 0n }), ViewfactorError);
    assert.throws(() => api.concentricSpheresF32(1e40, 2e40), ViewfactorError);
  }
});

test('Given mixed exact inputs and rectangle bounds, conversion preserves their shape', () => {
  assert.equal(module.f64.summationRemainderRatio([1n, { num: 0n, den: 3n }]), 0);
  const rect = { x0: 0n, x1: { num: 1n, den: 1n }, y0: 0n, y1: 1n };
  assert.equal(module.f64.parallelRectanglesOffsetRatio(rect, [0n, 1n, 0n, 1n], 1n),
    module.f64.parallelRectanglesOffset([0, 1, 0, 1], [0, 1, 0, 1], 1));
  assert.equal(module.f64.parallelStripsF32(1.1, 2.3), module.f32.parallelStrips(Math.fround(1.1), Math.fround(2.3)));
  for (const bad of [1, null, { num: 1, den: 2n }, { num: 1n, den: 1n << 63n }]) {
    assert.throws(() => module.f64.concentricCylindersRatio(bad, 2n), ViewfactorError);
  }
});

test('Given ratio ties and signed bounds, conversion rounds once with ties to even', () => {
  const half = 4503599627370496n;
  assert.equal(module.f64.concentricCylindersRatio({ num: 9007199254740993n, den: 18014398509481984n }, 1n), 0.5);
  assert.equal(module.f64.concentricCylindersRatio({ num: 9007199254740995n, den: 18014398509481984n }, 1n), 0.5 + 2 ** -52);
  assert.equal(module.f64.concentricCylindersRatio({ num: -half, den: -(2n * half) }, 1n), 0.5);
  assert.equal(module.f64.concentricCylindersRatio({ num: -(1n << 63n), den: -(1n << 63n) }, 2n), 0.5);
});

test('Given the Number types examples, their outputs match the page', () => {
  assert.equal(module.f64.concentricSpheres(1, 2), 0.25);
  assert.equal(module.f64.concentricSpheresF32(1, 2), 0.25);
  assert.equal(module.f64.concentricSpheresRatio(1n, 2n), 0.25);
  assert.equal(module.f64.concentricSpheresRatio({ num: 1n, den: 2n }, 2n), 0.0625);
});
