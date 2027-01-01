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
  'aarch64-linux-gnu-gcc', 'ar', 'as', 'awk', 'basename', 'bash', 'c++', 'cargo', 'cat', 'cc',
  'clang-tidy', 'cmp', 'cobc', 'cp', 'cppcheck', 'cut', 'diff', 'dirname', 'dotnet', 'env', 'eslint',
  'find', 'fpm', 'g++', 'gcc', 'gfortran', 'git', 'gnatcheck', 'gnatformat', 'gnatprove', 'go', 'gofmt',
  'gofumpt', 'goimports', 'golangci-lint', 'gprbuild', 'gprls', 'grep', 'head', 'jar', 'java', 'javac',
  'javadoc', 'kotlinc', 'ld', 'ln', 'make', 'maturin', 'mh_lint', 'mh_metric', 'mh_style', 'mkdir',
  'mkoctfile', 'mktemp', 'nm', 'nice', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'php',
  'pkg-config', 'podchecker', 'prettier', 'prove', 'pyright', 'python3', 'qemu-aarch64', 'R', 'Rscript',
  'readelf', 'readlink', 'rm', 'ruff', 'rustc', 'rustfmt', 'rustup', 'sed', 'sh', 'sort', 'staticcheck',
  'swift', 'tail', 'tar', 'tee', 'timeout', 'touch', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];

const TARGETS = [
  'aarch64-unknown-linux-gnu',
  'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown',
  'x86_64-pc-windows-gnu',
];

const ABSENT_INPUT = [
  /No input: no C files/,
  /No input: no JavaScript files/,
  /No input: no wasm\/js JavaScript files/,
  /No input: excel\/tools\/addin\.mjs is not present/,
  /No input: excel\/manifest\.xml is not present/,
];

function writeExe(dir, name, body) {
  const path = join(dir, name);
  writeFileSync(path, body);
  chmodSync(path, 0o755);
}

function makeBin(home, { missingTool = null, missingTools = [], targets = TARGETS, rustupExit = 0, failingCheck = null } = {}) {
  const bin = join(home, 'bin');
  mkdirSync(bin);
  for (const tool of TOOLS) {
    if (tool === missingTool || missingTools.includes(tool)) {
      continue;
    }
    if (tool === 'cargo') {
      const versionChecks = `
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
    } else if (tool === 'perl' || tool === 'python3' || tool === 'Rscript' || tool === 'php') {
      writeExe(bin, tool, `#!/bin/sh\n[ "$*" != '${failingCheck}' ]\n`);
    } else {
      writeExe(bin, tool, '#!/bin/sh\nexit 0\n');
    }
  }
  mkdirSync(join(home, '.local', 'share', 'gpr'), { recursive: true });
  writeFileSync(join(home, '.local', 'share', 'gpr', 'aunit.gpr'), '');
  return bin;
}

function runGate(bin) {
  const home = dirname(bin);
  const setup = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8').split('python3 -I tools/parts.py --write')[0];
  return spawnSync('/bin/bash', ['-c', setup, join(repo, 'tools', 'gate.sh')], {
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
      assertClosed(result, `MISSING TOOL: ${tool}`);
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
      assertClosed(result, `MISSING TOOL: ${target}`);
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
  ['-MFFI::Platypus -e1', 'MISSING TOOL: FFI::Platypus'],
  ['-MTest2::V0 -e1', 'MISSING TOOL: Test2::V0'],
  ['-c import pytest', 'MISSING TOOL: pytest'],
  ['-c import yaml', 'MISSING TOOL: yaml'],
  ['-e quit(status = if (requireNamespace("testthat", quietly = TRUE)) 0 else 1)', 'MISSING TOOL: testthat'],
  ['-e quit(status = if (requireNamespace("codetools", quietly = TRUE)) 0 else 1)', 'MISSING TOOL: codetools'],
  ['-r exit(extension_loaded("ffi") ? 0 : 1);', 'MISSING TOOL: PHP ffi'],
  ['fmt', 'MISSING TOOL: rustfmt'],
  ['clippy', 'MISSING TOOL: clippy'],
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

test('all missing executables are reported in one preflight', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate-tools-'));
  try {
    const result = runGate(makeBin(home, { missingTools: ['cc', 'node', 'swift'] }));
    for (const tool of ['cc', 'node', 'swift']) assertClosed(result, `MISSING TOOL: ${tool}`);
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test('all installed prerequisites pass without starting a build', () => {
  const home = mkdtempSync(join(tmpdir(), 'gate-ready-'));
  try {
    const result = runGate(makeBin(home));
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout, '');
  } finally {
    rmSync(home, { recursive: true, force: true });
  }
});

test('the standalone language gates fail when their compiler is missing', () => {
  for (const [folder, tool] of [['kotlin', 'kotlinc'], ['php', 'php'], ['swift', 'swift'], ['vb', 'dotnet']]) {
    const result = spawnSync('/bin/bash', [join(repo, folder, 'gate.sh')], {
      cwd: repo,
      env: { PATH: '/nonexistent' },
      encoding: 'utf8',
      timeout: 1000,
    });
    assertClosed(result, `MISSING TOOL: ${tool}`);
  }
});

test('gate and called scripts do not report missing tools as skipped', () => {
  for (const file of ['tools/gate.sh', 'tools/lint.sh', 'ada/gate.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh', 'csharp/pack.sh']) {
    assert.doesNotMatch(readFileSync(join(repo, file), 'utf8'), /SKIPPED/);
  }
  const preflight = readFileSync(join(repo, 'tools/gate.sh'), 'utf8').split('python3 -I tools/parts.py --write')[0];
  assert.doesNotMatch(preflight, /import (maturin|build)/);
  assert.match(preflight, /gnatcheck\/gate-bin/);
  assert.match(preflight, /export RICEMATH_REPO_TESTS=1/);
});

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

test('absent input lines name repository files and no gate check skips tools', () => {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  assert.equal(text.includes('SKIPPED'), false);
  const lines = text.split('\n').filter((line) => line.includes('No input:'));
  assert.ok(lines.length >= 1);
  for (const line of lines) {
    assert.ok(ABSENT_INPUT.some((pattern) => pattern.test(line)), line);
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
  const end = text.indexOf('# These are executables');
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

function releaseFileProgram() {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const marker = 'step "release files: CITATION.cff and .zenodo.json"\n'
    + 'python3 -I - CITATION.cff .zenodo.json <<\'RELEASE_FILES\'\n';
  const start = text.indexOf(marker);
  assert.ok(start >= 0, 'release files step is missing');
  const bodyStart = start + marker.length;
  const end = text.indexOf('\nRELEASE_FILES\n', bodyStart);
  assert.ok(end > bodyStart, 'release files program is missing');
  return text.slice(bodyStart, end + 1);
}

function runReleaseCheck(citationPath, zenodoPath) {
  return spawnSync('python3', ['-I', '-', citationPath, zenodoPath], {
    input: releaseFileProgram(),
    encoding: 'utf8',
    timeout: 15000,
  });
}

function withReleaseCopies(mutate, fn) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-release-'));
  const citationPath = join(dir, 'CITATION.cff');
  const zenodoPath = join(dir, '.zenodo.json');
  try {
    writeFileSync(citationPath, readFileSync(join(repo, 'CITATION.cff')));
    writeFileSync(zenodoPath, readFileSync(join(repo, '.zenodo.json')));
    mutate({ citationPath, zenodoPath });
    fn(runReleaseCheck(citationPath, zenodoPath));
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

function assertReleaseFails(result, pattern) {
  const out = `${result.stdout ?? ''}\n${result.stderr ?? ''}`;
  assert.equal(result.status, 1, out);
  assert.match(out, pattern);
  assert.equal(out.includes('GATE GREEN'), false);
}

function citationOwnerFields(text) {
  const found = [];
  for (const line of text.split('\n')) {
    let stripped = line.trim();
    if (stripped.startsWith('- ')) {
      stripped = stripped.slice(2).trim();
    }
    const matched = stripped.match(/^([A-Za-z][A-Za-z0-9_-]*):[ \t]*(.*)$/);
    if (matched && ['orcid', 'doi', 'date-released'].includes(matched[1])) {
      found.push([matched[1], matched[2].trim()]);
    }
  }
  return found;
}

test('release files step passes and owner fields are empty', () => {
  const citation = readFileSync(join(repo, 'CITATION.cff'), 'utf8');
  const zenodo = JSON.parse(readFileSync(join(repo, '.zenodo.json'), 'utf8'));
  const title = citation.match(/^title:\s*"([^"]*)"/m)?.[1];
  assert.equal(citationOwnerFields(citation).length, 0);
  assert.equal(zenodo.title, title);
  assert.equal(zenodo.license, 'MIT OR Apache-2.0');
  assert.equal(zenodo.upload_type, 'software');
  assert.equal(zenodo.doi, '');
  assert.equal(zenodo.publication_date, '');
  assert.equal(zenodo.creators[0].name, 'Rice, Kevin J.');
  assert.equal(zenodo.creators[0].orcid, '');
  const result = runReleaseCheck(join(repo, 'CITATION.cff'), join(repo, '.zenodo.json'));
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
});

test('empty owner fields in CITATION.cff pass the release files step', () => {
  withReleaseCopies(({ citationPath }) => {
    const text = readFileSync(citationPath, 'utf8');
    writeFileSync(citationPath, `${text}orcid: ""\ndoi: ""\ndate-released: ""\n`);
  }, (result) => {
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  });
});

test('filled doi in .zenodo.json fails the release files step', () => {
  withReleaseCopies(({ zenodoPath }) => {
    const zenodo = JSON.parse(readFileSync(zenodoPath, 'utf8'));
    zenodo.doi = '10.5281/zenodo.1';
    writeFileSync(zenodoPath, `${JSON.stringify(zenodo, null, 2)}\n`);
  }, (result) => {
    assertReleaseFails(result, /\.zenodo\.json doi is not empty/);
  });
});

test('filled doi in CITATION.cff fails the release files step', () => {
  withReleaseCopies(({ citationPath }) => {
    const text = readFileSync(citationPath, 'utf8');
    writeFileSync(citationPath, `${text}doi: "10.5281/zenodo.1"\n`);
  }, (result) => {
    assertReleaseFails(result, /CITATION\.cff doi is not empty/);
  });
});

test('filled citation owner fields and a broken zenodo record fail the release files step', () => {
  const cases = [
    [(paths) => {
      const text = readFileSync(paths.citationPath, 'utf8');
      writeFileSync(paths.citationPath, `${text}orcid: "0000-0000-0000-0000"\n`);
    }, /CITATION\.cff orcid is not empty/],
    [(paths) => {
      const text = readFileSync(paths.citationPath, 'utf8');
      writeFileSync(paths.citationPath, `${text}date-released: "2026-12-04"\n`);
    }, /CITATION\.cff date-released is not empty/],
    [(paths) => {
      const zenodo = JSON.parse(readFileSync(paths.zenodoPath, 'utf8'));
      zenodo.publication_date = '2026-12-04';
      writeFileSync(paths.zenodoPath, `${JSON.stringify(zenodo)}\n`);
    }, /\.zenodo\.json publication_date is not empty/],
    [(paths) => {
      const zenodo = JSON.parse(readFileSync(paths.zenodoPath, 'utf8'));
      zenodo.creators[0].orcid = '0000-0000-0000-0000';
      writeFileSync(paths.zenodoPath, `${JSON.stringify(zenodo)}\n`);
    }, /\.zenodo\.json creator 0 orcid is not empty/],
    [(paths) => {
      const zenodo = JSON.parse(readFileSync(paths.zenodoPath, 'utf8'));
      zenodo.title = 'other-title';
      writeFileSync(paths.zenodoPath, `${JSON.stringify(zenodo)}\n`);
    }, /\.zenodo\.json title does not equal/],
    [(paths) => {
      const zenodo = JSON.parse(readFileSync(paths.zenodoPath, 'utf8'));
      zenodo.license = 'MIT';
      writeFileSync(paths.zenodoPath, `${JSON.stringify(zenodo)}\n`);
    }, /\.zenodo\.json license is not/],
    [(paths) => {
      writeFileSync(paths.zenodoPath, '{');
    }, /\.zenodo\.json is not JSON/],
  ];
  for (const [mutate, pattern] of cases) {
    withReleaseCopies(mutate, (result) => {
      assertReleaseFails(result, pattern);
    });
  }
});

function cratePackageProgram() {
  const text = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const marker = 'step "crates.io package: file list and size"\n'
    + 'python3 -I - <<\'CRATE_PACKAGE\'\n';
  const start = text.indexOf(marker);
  assert.ok(start >= 0, 'crates.io package step is missing');
  const bodyStart = start + marker.length;
  const end = text.indexOf('\nCRATE_PACKAGE\n', bodyStart);
  assert.ok(end > bodyStart, 'crates.io package program is missing');
  return text.slice(bodyStart, end + 1);
}

function repoPackageList() {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    cwd: repo,
    encoding: 'utf8',
    timeout: 30000,
  });
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line.trim() !== '');
}

// Runs the step in a temporary folder with a stub cargo that prints `list` (or exits 1).
function runPackageCheck(list, { cargoExit = 0 } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-package-'));
  try {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), `${list.join('\n')}\n`);
    const body = cargoExit === 0
      ? `#!/bin/sh\ncat "${join(dir, 'list.txt')}"\n`
      : `#!/bin/sh\necho "stub cargo failed" >&2\nexit ${cargoExit}\n`;
    writeFileSync(join(bin, 'cargo'), body);
    chmodSync(join(bin, 'cargo'), 0o755);
    return spawnSync('python3', ['-I', '-'], {
      cwd: dir,
      input: cratePackageProgram(),
      encoding: 'utf8',
      timeout: 15000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

test('crates.io package step passes on the file list of this repository', () => {
  const list = repoPackageList();
  const result = runPackageCheck(list);
  assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
  assert.match(result.stdout, new RegExp(`^crates\\.io package: ${list.length} files, archive \\d+ bytes$`, 'm'));
});

test('an extra path fails the crates.io package step and names the path', () => {
  const result = runPackageCheck([...repoPackageList(), 'tools/oracle/gen_fixtures.py']);
  assertReleaseFails(result, /path that is not allowed: tools\/oracle\/gen_fixtures\.py/);
  const goResult = runPackageCheck([...repoPackageList(), 'go/go.mod']);
  assertReleaseFails(goResult, /path that is not allowed: go\/go\.mod/);
});

test('a list without LICENSE-MIT fails the crates.io package step', () => {
  const result = runPackageCheck(repoPackageList().filter((path) => path !== 'LICENSE-MIT'));
  assertReleaseFails(result, /does not have LICENSE-MIT/);
});

test('a failing cargo fails the crates.io package step', () => {
  const result = runPackageCheck(repoPackageList(), { cargoExit: 1 });
  assertReleaseFails(result, /cargo package --list failed \(exit 1\)/);
});

function checkReleaseWorkflow(text) {
  assert.match(text, /^name:\s*release\s*$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\n/m);
  assert.equal(/pull_request|schedule|branches/.test(text), false);
  assert.match(text, /^permissions:\n {2}contents: read\n/m);
  assert.equal(text.includes('secrets.'), false);
  assert.equal((text.match(/CARGO_REGISTRY_TOKEN/g) ?? []).length, 1);
  assert.match(text, /crates-io-auth-action@[0-9a-f]{40} # v1\.0\.6\n/);
  const jobs = text.slice(text.indexOf('\njobs:\n'));
  const publishAt = jobs.indexOf('\n  publish-crate:\n');
  assert.ok(publishAt > 0, 'job publish-crate is missing');
  const check = jobs.slice(0, publishAt);
  const publish = jobs.slice(publishAt);
  assert.match(check, /\n {2}check:\n/);
  assert.equal(check.includes('id-token'), false);
  assert.equal(check.includes('gate.sh'), false);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /\n {4}needs: check\n/);
  assert.match(publish, /\n {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n/);
  assert.match(publish, /\n {4}environment: crates-io\n/);
  assert.match(publish, /\n {4}permissions:\n {6}contents: read\n {6}id-token: write\n/);
  assert.equal((publish.match(/id-token/g) ?? []).length, 1);
  assert.match(publish, /id: exists/);
  assert.match(publish, /https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  assert.match(publish, /id: auth\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}uses: rust-lang\/crates-io-auth-action@/);
  assert.match(
    publish,
    /\n {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/,
  );
  assert.equal((publish.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? []).length, 3);
  const uses = text.split('\n').filter((line) => /^\s*(- )?uses:/.test(line));
  assert.equal(uses.length, 8);
  for (const line of uses) {
    assert.match(line, /uses:\s*[\w.-]+(?:\/[\w.-]+)+@[0-9a-f]{40} # \S+\s*$/);
  }
}

const releaseText = () => readFileSync(join(repo, '.github', 'workflows', 'release.yml'), 'utf8');

test('release workflow publishes on a version tag with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(releaseText());
});

test('release workflow with a stored token at job level fails the check', () => {
  const text = releaseText();
  const jobLevel = text.replace(
    '    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n',
  );
  assert.notEqual(jobLevel, text);
  assert.throws(() => checkReleaseWorkflow(jobLevel));
});

test('release workflow with a stored token in a second step fails the check', () => {
  const text = releaseText();
  const secondStep = `${text.replace(/\n$/, '')}\n      - name: Again\n        run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
  assert.throws(() => checkReleaseWorkflow(secondStep));
});

test('release workflow with id-token in the check job fails the check', () => {
  const text = releaseText();
  const moved = text.replace('  check:\n    runs-on: ubuntu-24.04\n', '  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n');
  assert.notEqual(moved, text);
  assert.throws(() => checkReleaseWorkflow(moved));
});

test('release workflow without the crates-io environment fails the check', () => {
  const text = releaseText();
  const noEnv = text.replace('    environment: crates-io\n', '');
  assert.notEqual(noEnv, text);
  assert.throws(() => checkReleaseWorkflow(noEnv));
});

const gateImageDigest = 'sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';

test('ci job runs the gate in the shared image by its sha256 digest', () => {
  const text = readFileSync(join(repo, '.github', 'workflows', 'ci.yml'), 'utf8');
  assert.match(text, /^name:\s*gate\s*$/m);
  assert.match(text, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n^concurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n {2}cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(text, /^ {2}contents:\s*read\s*$/m);
  assert.match(text, /^ {4}runs-on:\s*ubuntu-24\.04\s*$/m);
  assert.match(text, new RegExp(`^ {6}image: ghcr\\.io/ricemath/ricemath-gate@${gateImageDigest}\\s*$`, 'm'));
  assert.equal((text.match(/ghcr\.io\/ricemath\/ricemath-gate/g) ?? []).length, 1);
  assert.equal((text.match(/^ {4}container:/gm) ?? []).length, 1);
  assert.match(text, /^ {6}- uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n {8}with:\n {10}fetch-depth: 0\n/m);
  assert.match(text, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"\s*$/m);
  assert.match(text, /^ {6}- run: bash \.github\/workflows\/gate-setup\.sh\s*$/m);
  assert.match(text, /^ {6}- run: node --test \.github\/workflows\/gate-prerequisites\.mjs\s*$/m);
  assert.match(text, /^ {6}- run: nice -n 10 tools\/gate\.sh\s*$/m);
  assert.equal(text.includes('rustup'), false);
  assert.equal(text.includes('setup-node'), false);
  assert.equal(text.includes('setup-go'), false);
  const uses = text.split('\n').filter((line) => /^\s*(- )?uses:/.test(line));
  assert.equal(uses.length, 1);
  for (const line of uses) {
    assert.match(line, /uses:\s*[\w.-]+(?:\/[\w.-]+)+@[0-9a-f]{40} # \S+\s*$/);
  }
});

test('gate setup installs no tool and only fetches this repository crates', () => {
  const setup = readFileSync(join(repo, '.github', 'workflows', 'gate-setup.sh'), 'utf8');
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  for (const banned of [
    'apt-get', 'apt ', 'sudo', 'npm install', 'pip install', 'go install', 'rustup target add',
    'install ', 'brew', 'curl', 'wget', 'nvm', 'setup-',
  ]) {
    assert.equal(setup.includes(banned), false, banned);
  }
});
