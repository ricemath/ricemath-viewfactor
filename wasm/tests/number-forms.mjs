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
