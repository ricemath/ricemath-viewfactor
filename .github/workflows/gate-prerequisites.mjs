// Proves tools/gate.sh fails closed when a prerequisite is missing, and that
// workflow `uses:` lines are pinned by a full commit hash.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync, chmodSync, readFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const repo = join(dirname(fileURLToPath(import.meta.url)), '..', '..');

const TOOLS = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile',
  'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];

const TARGETS = [
  'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown',
  'x86_64-pc-windows-gnu',
];

const FILE_SKIPPED = [
  /SKIPPED: no C files/,
  /SKIPPED: no JavaScript files/,
  /SKIPPED: no wasm\/js JavaScript files/,
  /SKIPPED: excel\/tools\/addin\.mjs is not present/,
  /SKIPPED: excel\/manifest\.xml is not present/,
];

function writeExe(dir, name, body) {
  const path = join(dir, name);
  writeFileSync(path, body);
  chmodSync(path, 0o755);
}

function makeBin(home, { missingTool = null, targets = TARGETS, rustupExit = 0, failingCheck = null } = {}) {
  const bin = join(home, 'bin');
  mkdirSync(bin);
  for (const tool of TOOLS) {
    if (tool === missingTool) {
      continue;
    }
    if (tool === 'cargo') {
      const versionChecks = failingCheck === null ? '' : `
if [ "$2" = --version ]; then
  [ "$1" != '${failingCheck}' ]
  exit $?
fi
`;
      writeExe(bin, tool, `#!/bin/sh\n${versionChecks}echo "unexpected cargo invocation"\nexit 73\n`);
    } else if (tool === 'rustup') {
      if (rustupExit !== 0) {
        writeExe(bin, tool, `#!/bin/sh\nexit ${rustupExit}\n`);
      } else {
        const quoted = targets.map((name) => `'${name}'`).join(' ');
        writeExe(bin, tool, `#!/bin/sh\nprintf '%s\\n' ${quoted}\n`);
      }
    } else if (tool === 'perl' || tool === 'python3') {
      writeExe(bin, tool, `#!/bin/sh\n[ "$*" != '${failingCheck}' ]\n`);
    } else {
      writeExe(bin, tool, '#!/bin/sh\nexit 0\n');
    }
  }
  return bin;
}

function runGate(bin) {
  const home = dirname(bin);
  return spawnSync('/bin/bash', ['tools/gate.sh'], {
    cwd: repo,
    env: { HOME: home, PATH: bin, LANG: 'C', LC_ALL: 'C' },
    encoding: 'utf8',
    timeout: 15000,
  });
}

function assertClosed(result, message) {
  const out = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
  assert.equal(result.status, 1, out);
  assert.ok(out.includes(message), out);
  assert.equal(out.includes('SKIPPED'), false, out);
  assert.equal(out.includes('GATE GREEN'), false, out);
  assert.equal(out.includes('unexpected cargo invocation'), false, out);
}

for (const tool of TOOLS) {
  test(`missing tool ${tool} exits 1 before cargo`, () => {
    const home = mkdtempSync(join(tmpdir(), 'gate-tool-'));
    try {
      const result = runGate(makeBin(home, { missingTool: tool }));
      assertClosed(result, `required tool ${tool} is not installed`);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}

for (const target of TARGETS) {
  test(`missing Rust target ${target} exits 1 before cargo`, () => {
    const home = mkdtempSync(join(tmpdir(), 'gate-target-'));
    const present = TARGETS.filter((name) => name !== target);
    try {
      const result = runGate(makeBin(home, { targets: present }));
      assertClosed(result, `required Rust target ${target} is not installed`);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}

test('failing rustup cannot list installed Rust targets', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate-rustup-'));
  try {
    const result = runGate(makeBin(home, { rustupExit: 9 }));
    assertClosed(result, 'cannot list installed Rust targets');
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

for (const [failingCheck, message] of [
  ['-MFFI::Platypus -e1', 'required Perl module FFI::Platypus is missing'],
  ['-MTest2::V0 -e1', 'required Perl module Test2::V0 is missing'],
  ['-c import pytest', 'required Python module pytest is missing'],
  ['fmt', 'required rustfmt component is not installed'],
  ['clippy', 'required clippy component is not installed'],
]) {
  test(`${message} fails before any build`, () => {
    const home = mkdtempSync(join(tmpdir(), 'gate-component-'));
    try {
      assertClosed(runGate(makeBin(home, { failingCheck })), message);
    } finally {
      rmSync(home, { recursive: true, force: true });
    }
  });
}

test('both Windows binaries link the GCC runtime statically', () => {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const flags = text.match(/^XLL_FLAGS=.*$/m)?.[0];
  const builds = text.split('\n').filter((line) => line.startsWith('$XLL_CC '));
  assert.ok(flags, 'Windows compiler flags must be defined');
  assert.equal(builds.length, 2, 'check both the XLL and harness builds');
  const script = `set -euo pipefail\n${flags}\nXLL_LIB=unused\nNATIVE=\nXLL_CC=compiler\n` +
    'compiler() { printf "%s\\n" "$*"; }\n' + builds.join('\n');
  const result = spawnSync('/bin/bash', ['-c', script], { encoding: 'utf8', timeout: 1000 });
  assert.equal(result.status, 0, result.stderr);
  const invocations = result.stdout.trim().split('\n');
  assert.equal(invocations.length, 2);
  for (const invocation of invocations) {
    assert.ok(invocation.split(' ').includes('-static-libgcc'), invocation);
    assert.ok(invocation.split(' ').includes('target/xll/synch_compat.o'), invocation);
  }
  assert.match(text, /int __stdcall WaitOnAddress/);
  assert.match(invocations[0], /-shared .*ricemath_viewfactor\.xll$/);
  assert.match(invocations[1], /harness\.exe$/);
});

test('SKIPPED lines that remain name a repository file', () => {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const lines = text.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.ok(lines.length >= 1);
  for (const line of lines) {
    assert.ok(FILE_SKIPPED.some((pattern) => pattern.test(line)), line);
  }
  assert.equal(text.includes('have_go'), false);
  assert.equal(text.includes('xll_ready'), false);
  assert.equal(text.includes('have()'), false);
  const listed = text.match(/rustup target list --installed/g) ?? [];
  assert.equal(listed.length, 1);
  assert.match(text, /step "gate prerequisite regression tests"\nnode --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(text, /step "workflow actions are pinned by full commit hash"\ncheck_workflow_actions_pinned \.github\/workflows/);
});

function pinHelpers() {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const start = text.indexOf('fail()');
  const end = text.indexOf('for _tool in');
  assert.ok(start >= 0 && end > start);
  return text.slice(start, end);
}

function runPinCheck(dir) {
  const script = `set -euo pipefail\n${pinHelpers()}\ncheck_workflow_actions_pinned "$GATE_WORKFLOWS_DIR"\n`;
  return spawnSync('/bin/bash', ['-c', script], {
    env: { HOME: dir, PATH: '/usr/bin:/bin', LANG: 'C', LC_ALL: 'C', GATE_WORKFLOWS_DIR: dir },
    encoding: 'utf8',
    timeout: 15000,
  });
}

const SHA = '0123456789abcdef0123456789abcdef01234567';

function withWorkflow(body, fn) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-wf-'));
  try {
    writeFileSync(join(dir, 'ci.yml'), body);
    fn(runPinCheck(dir));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('workflow pin step passes when the folder has no workflow', () => {
  const dir = mkdtempSync(join(tmpdir(), 'gate-wf-empty-'));
  try {
    const result = runPinCheck(dir);
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
  const repoWorkflows = join(repo, '.github', 'workflows');
  const onRepo = runPinCheck(repoWorkflows);
  assert.equal(onRepo.status, 0, `${onRepo.stdout}\n${onRepo.stderr}`);
});

test('unpinned uses line fails the workflow pin step', () => {
  withWorkflow('name: ci\njobs:\n  test:\n    steps:\n      - uses: actions/checkout@v4\n', (result) => {
    const out = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
    assert.equal(result.status, 1, out);
    assert.match(out, /gate: ERROR: unpinned workflow action:/);
    assert.match(out, /actions\/checkout@v4/);
    assert.equal(out.includes('GATE GREEN'), false);
  });
});

test('pinned uses line passes the workflow pin step', () => {
  const body = [
    'name: ci',
    'jobs:',
    '  test:',
    '    steps:',
    `      - uses: actions/checkout@${SHA} # v4.1.1`,
    `      - uses: actions/cache/restore@${SHA} # v4`,
    '      - run: echo uses: not-a-step',
    '',
  ].join('\n');
  withWorkflow(body, (result) => {
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  });
});
