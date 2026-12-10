// Checks the npm package @ricemath/viewfactor from an `npm pack` tarball: the file list, and that
// load() with no argument and load(bytes) give the recorded native fixture result.
// Usage: node --test wasm/tests/package.mjs
// The test runs wasm/build-npm.sh when wasm/js/viewfactor.wasm is missing. It reads the recorded
// results from RICEMATH_VIEWFACTOR_RESULTS (fixture_results.tsv of the wasm example
// `fixture_results`), or makes them with `cargo run --offline --locked`.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync, mkdirSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const jsDir = join(root, 'wasm', 'js');
const pack = JSON.parse(readFileSync(join(jsDir, 'package.json'), 'utf8'));

/** @param {string} cmd @param {string[]} args @param {object} [options] */
function run(cmd, args, options = {}) {
  const r = spawnSync(cmd, args, { encoding: 'utf8', maxBuffer: 1 << 26, ...options });
  assert.equal(r.status, 0, `${cmd} ${args.join(' ')} failed:\n${r.stderr}`);
  return r.stdout;
}

const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
const cargoField = (name) => {
  const m = cargo.match(new RegExp(`^${name} = "([^"]*)"`, 'm'));
  assert.ok(m, `the root Cargo.toml has no ${name} field`);
  return m[1];
};
const cargoRepository = cargoField('repository');
const cargoVersion = cargoField('version');

/**
 * Checks the metadata fields of a package.json object against the root Cargo.toml.
 * Throws an assert error that names the field that is wrong.
 * @param {object} p the parsed package.json
 */
export function checkMetadata(p) {
  assert.equal(p.repository?.url, `git+${cargoRepository}.git`, 'package.json field "repository.url" must be "git+" + the Cargo.toml repository + ".git"');
  assert.equal(p.repository?.directory, 'wasm/js', 'package.json field "repository.directory" must be "wasm/js"');
  assert.ok(String(p.homepage ?? '').startsWith(cargoRepository), 'package.json field "homepage" must start with the Cargo.toml repository');
  assert.ok(String(p.bugs?.url ?? '').startsWith(cargoRepository), 'package.json field "bugs.url" must start with the Cargo.toml repository');
  assert.ok(Array.isArray(p.keywords) && p.keywords.length > 0, 'package.json field "keywords" must be a non-empty list');
  assert.equal(p.version, cargoVersion, 'package.json field "version" must equal the Cargo.toml version');
}

test('package.json metadata matches the root Cargo.toml', () => {
  checkMetadata(pack);
});

test('a package.json with the old repository name fails and names repository.url', () => {
  const bad = structuredClone(pack);
  bad.repository.url = 'git+https://github.com/ricemath/ricemath-viewfactor-rust.git';
  assert.throws(() => checkMetadata(bad), /repository\.url/);
});

/** The first f64 R line with status 0 of the recorded native results. */
function recordedRow() {
  const path = process.env.RICEMATH_VIEWFACTOR_RESULTS;
  const table = path
    ? readFileSync(path, 'utf8')
    : run('cargo', ['run', '--offline', '--locked', '--quiet', '-p', 'ricemath-viewfactor-wasm', '--example', 'fixture_results'], { cwd: root });
  for (const line of table.split('\n')) {
    const f = line.split('\t');
    if (f[0] === 'R' && f.length === 8 && f[1] === 'f64' && f[6] === '0' && f[5] !== '-') {
      return { number: Number(f[2]), args: f[4] === '-' ? [] : f[4].split(','), results: f[5].split(',') };
    }
  }
  throw new Error('no f64 R line with status 0 in the recorded results');
}

// Run in the install folder, so that the bare name @ricemath/viewfactor resolves from node_modules.
const PROBE = `
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { load } from '@ricemath/viewfactor';
const row = JSON.parse(process.argv[1]);
const doubles = new Float64Array(1);
const words = new BigUint64Array(doubles.buffer);
const valueOf = (hex) => { words[0] = BigInt('0x' + hex); return doubles[0]; };
const hexOf = (x) => { doubles[0] = x; return words[0].toString(16).padStart(16, '0'); };
const bits = (m) => {
  const r = m.f64.call(m.functionNames[row.number], row.args.map(valueOf));
  return (Array.isArray(r) ? r : [r]).map(hexOf);
};
const noArgument = await load();
const wasmPath = createRequire(import.meta.url).resolve('@ricemath/viewfactor').replace(/viewfactor\\.js$/, 'viewfactor.wasm');
const withBytes = await load(await readFile(wasmPath));
console.log(JSON.stringify({ version: noArgument.version, noArgument: bits(noArgument), withBytes: bits(withBytes) }));
`;

test('npm package @ricemath/viewfactor from its tarball', { timeout: 60_000 }, () => {
  if (!existsSync(join(jsDir, 'viewfactor.wasm'))) {
    run('bash', [join(root, 'wasm', 'build-npm.sh'), '--offline', '--locked']);
  }
  for (const name of pack.files) assert.ok(existsSync(join(jsDir, name)), `wasm/js/${name} is missing; run wasm/build-npm.sh`);

  const work = mkdtempSync(join(tmpdir(), 'viewfactor-npm-'));
  try {
    // The tarball and its file list.
    const [info] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], { cwd: jsDir }));
    const listed = info.files.map((/** @type {{path: string}} */ f) => f.path).sort();
    const allowed = new Set([...pack.files, 'package.json']);
    for (const p of listed) assert.ok(allowed.has(p), `the tarball has ${p}, outside the "files" list`);
    for (const name of pack.files) assert.ok(listed.includes(name), `the tarball has no ${name}`);
    assert.equal(info.version, pack.version, 'package.json field "version" must equal the packed tarball version');
    assert.equal(pack.version, cargoVersion, 'package.json field "version" must equal the Cargo.toml version');

    // No file of the tarball names the old repository.
    const unpacked = join(work, 'unpacked');
    mkdirSync(unpacked);
    run('tar', ['-xzf', join(work, info.filename), '-C', unpacked]);
    for (const name of listed) {
      const text = readFileSync(join(unpacked, 'package', name), 'utf8');
      assert.ok(!text.includes('ricemath-viewfactor-rust'), `the tarball file ${name} names ricemath-viewfactor-rust`);
    }

    // Install the tarball offline into an empty project; extract it when npm cannot install offline.
    const project = join(work, 'project');
    mkdirSync(project);
    writeFileSync(join(project, 'package.json'), '{"name": "probe", "private": true, "type": "module"}\n');
    const tarball = join(work, info.filename);
    const installed = spawnSync(
      'npm',
      ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', '--ignore-scripts', tarball],
      { cwd: project, encoding: 'utf8' },
    );
    if (installed.status !== 0) {
      const target = join(project, 'node_modules', '@ricemath', 'viewfactor');
      mkdirSync(target, { recursive: true });
      run('tar', ['-xzf', tarball, '-C', target, '--strip-components=1']);
    }

    // load() with no argument and load(bytes) give the recorded native bits.
    const row = recordedRow();
    const out = JSON.parse(run(process.execPath, ['--input-type=module', '-e', PROBE, JSON.stringify(row)], { cwd: project }));
    assert.ok(out.version.includes(pack.version), `module version ${out.version}, package ${pack.version}`);
    assert.deepEqual(out.noArgument, row.results);
    assert.deepEqual(out.withBytes, row.results);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
