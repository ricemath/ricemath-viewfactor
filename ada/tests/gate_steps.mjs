import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import test from 'node:test';

const gate = readFileSync('ada/gate.sh', 'utf8');
const block = gate.split('# Ada foundation begin\n')[1].split('# Ada foundation end')[0];
const setup = `
set -euo pipefail
step() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
nice() { shift 2; "$@"; }
gnatformat() { return 0; }
gnatprove() { return 0; }
`;

function run(stubs = '') {
  return spawnSync('/bin/bash', ['-c', `${setup}\n${stubs}\n${block}\nprintf 'GATE GREEN\\n'`], {
    env: { PATH: '/nonexistent', HOME: '/nonexistent-home' },
    encoding: 'utf8',
    timeout: 1000,
  });
}

test('without gprbuild the Ada step fails and names the tool', () => {
  const result = run('gnatformat() { exit 9; }; gnatprove() { exit 9; };');
  assert.equal(result.status, 1);
  assert.match(result.stderr, /gprbuild/);
  assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
});

for (const tool of ['gnatformat', 'gnatprove']) {
  test(`without ${tool} the Ada step fails and names it`, () => {
    const result = run(`unset -f ${tool}; gprbuild() { return 0; }`);
    assert.equal(result.status, 1);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
  });
}

test('without AUnit the AUnit step fails and names AUnit', () => {
  const result = run(`
export RICEMATH_GPR_DEFAULT_DIRS=/nonexistent-gpr
gprbuild() { return 0; }
gprls() { return 0; }
`);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /AUnit/);
  assert.doesNotMatch(result.stdout, /SKIPPED: AUnit|GATE GREEN/);
});

test('the AUnit project folders are added to GPR_PROJECT_PATH', () => {
  const result = run(`
gprbuild() { printf 'path %s\\n' "$GPR_PROJECT_PATH"; }
gprls() { return 0; }
rm() { :; }
timeout() { :; }
`);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /path .*\/usr\/share\/gpr:\/usr\/local\/share\/gpr:.*\.local\/share\/gpr/);
});

// GNATcheck runs in tools/lint.sh; tests/lint_script.rs checks its project and rule arguments.
test('available tools run with strict proof settings and an external build directory', () => {
  const result = run(`
gprbuild() { printf 'build %s: %s\\n' "$RICEMATH_ADA_BUILD" "$*"; }
gnatformat() { printf 'format %s\\n' "$*"; }
gnatprove() { printf 'prove %s\\n' "$*"; }
gprls() { return 0; }
rm() { :; }
timeout() { printf 'test %s\\n' "$*"; }
`);
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /build .*\/target\/ada: -p -j2 -P ada\/tests\/tests.gpr/);
  assert.match(result.stdout, /format --check/);
  assert.match(result.stdout, /--level=2 --mode=silver --checks-as-errors=on --warnings=error/);
  assert.match(result.stdout, /test 60 .*\/target\/ada\/bin\/run_tests/);
});

test('an installed build tool failure fails the gate', () => {
  const result = run('gprbuild() { return 7; }');
  assert.equal(result.status, 7);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});

test('the Ada source tree contains no build products', () => {
  const visit = (dir) => {
    for (const item of readdirSync(dir, { withFileTypes: true })) {
      const path = `${dir}/${item.name}`;
      if (item.isDirectory()) visit(path);
      else assert.doesNotMatch(path, /\.(o|ali|a|bexch|lexch|spark|stderr|stdout)$/);
    }
  };
  visit('ada');
});
