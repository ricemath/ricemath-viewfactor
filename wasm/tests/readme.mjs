// Checks wasm/js/README.md, the npm page of @ricemath/viewfactor: the first Node example runs on the
// built package and prints the output of its comments; the sections are in order; every link is
// absolute https; no line names the old repository.
// Usage: node --test wasm/tests/readme.mjs
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const readmePath = join(jsDir, 'README.md');

const SECTIONS = [
  '# @ricemath/viewfactor, for JavaScript and TypeScript',
  '## Install',
  '## Quick start',
  '## Functions',
  '## Errors',
  '## Number types',
  '## Accuracy',
  '## Numbers with an uncertainty',
  '## Release notes',
  '## Help',
  '## Technical notes',
];

/** The lines of the first js block and of the text block after it, under the header `title`. */
export function exampleAt(text, title) {
  const lines = text.split('\n');
  const start = lines.indexOf(title);
  assert.notEqual(start, -1, `README has no section "${title}"`);
  const open = lines.findIndex((l, i) => i > start && l.startsWith('```'));
  assert.notEqual(open, -1, 'the example has no code block');
  const close = lines.findIndex((l, i) => i > open && l.startsWith('```'));
  assert.notEqual(close, -1, 'the example code block is not closed');
  const o2 = lines.findIndex((l, i) => i > close && l.startsWith('```'));
  const c2 = lines.findIndex((l, i) => i > o2 && l.startsWith('```'));
  assert.ok(o2 !== -1 && c2 !== -1, 'the example has no printed block');
  return { code: lines.slice(open + 1, close), printed: lines.slice(o2 + 1, c2) };
}

/** Throws an error that names the line number of a line that names the old repository. */
export function checkNoOldName(text) {
  text.split('\n').forEach((line, i) => {
    assert.ok(!line.includes('ricemath-viewfactor-rust'), `README line ${i + 1} names ricemath-viewfactor-rust`);
  });
}

/** Throws an error when a section is missing or out of order. */
export function checkSections(text) {
  const lines = text.split('\n');
  let last = -1;
  for (const s of SECTIONS) {
    const at = lines.indexOf(s);
    assert.notEqual(at, -1, `README has no section "${s}"`);
    assert.ok(at > last, `README section "${s}" is out of order`);
    last = at;
  }
}

/** Throws an error when a link does not start with https://. */
export function checkLinks(text) {
  text.split('\n').forEach((line, i) => {
    for (const m of line.matchAll(/\]\(([^)]*)\)/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `README line ${i + 1} has a link that does not start with https://: ${m[1]}`);
    }
    for (const m of line.matchAll(/<(?:a|img)\s[^>]*(?:href|src)="([^"]*)"/g)) {
      assert.ok(m[1].startsWith('https://') || m[1].startsWith('#'), `README line ${i + 1} has a link that does not start with https://: ${m[1]}`);
    }
  });
}

const readme = readFileSync(readmePath, 'utf8');

for (const title of ['### Node: get a result', '### Node: show an error']) {
  test(`the example "${title}" runs on the built package and prints the block after it`, { timeout: 60_000 }, () => {
    if (!existsSync(join(jsDir, 'viewfactor.wasm'))) {
      const b = spawnSync('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--locked'], { encoding: 'utf8', maxBuffer: 1 << 26 });
      assert.equal(b.status, 0, `wasm/build-npm.sh failed:\n${b.stderr}`);
    }
    const ex = exampleAt(readme, title);
    const code = ex.code.join('\n');
    assert.ok(code.includes("from '@ricemath/viewfactor'"), 'the example must import @ricemath/viewfactor');
    const local = pathToFileURL(join(jsDir, 'viewfactor.js')).href;
    const dir = mkdtempSync(join(tmpdir(), 'viewfactor-readme-'));
    try {
      const file = join(dir, 'example.mjs');
      writeFileSync(file, code.replaceAll("'@ricemath/viewfactor'", `'${local}'`));
      const r = spawnSync(process.execPath, [file], { encoding: 'utf8' });
      assert.equal(r.status, 0, `the example failed:\n${r.stderr}`);
      assert.deepEqual(r.stdout.split('\n').filter((l) => l !== ''), ex.printed.filter((l) => l !== ''));
    } finally {
      rmSync(dir, { recursive: true, force: true });
    }
  });
}

test('the sections are in the order of the row', () => {
  checkSections(readme);
});

test('every link starts with https://', () => {
  checkLinks(readme);
});

test('no line names ricemath-viewfactor-rust', () => {
  checkNoOldName(readme);
});

test('a line that names ricemath-viewfactor-rust fails and the message names the line', () => {
  assert.throws(() => checkNoOldName('a\nsee ricemath-viewfactor-rust here\n'), /line 2 names ricemath-viewfactor-rust/);
});

test('a link that is not https fails', () => {
  assert.throws(() => checkLinks('[x](docs/wasm.md)'), /https:\/\//);
});
