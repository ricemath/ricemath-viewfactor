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
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'dotnet', 'g++', 'gcc', 'go', 'gofumpt',
  'goimports', 'golangci-lint', 'java', 'javac', 'javadoc', 'mh_lint', 'mh_metric', 'mh_style', 'mkoctfile',
  'maturin', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'podchecker', 'prove',
  'pyright', 'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];

const TARGETS = [
  'thumbv7em-none-eabihf',
  'wasm32-unknown-unknown',
  'x86_64-pc-windows-gnu',
];

// Optional tools: the gate skips the ARM64 step when one is missing, so they are not in TOOLS.
const OPTIONAL_TOOLS = ['qemu-aarch64', 'aarch64-linux-gnu-gcc'];

const FILE_SKIPPED = [
  /SKIPPED: ARM64 step needs qemu-aarch64, aarch64-linux-gnu-gcc and the aarch64-unknown-linux-gnu target/,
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
  for (const tool of OPTIONAL_TOOLS) {
    assert.equal(text.includes(`require_tool ${tool}`), false);
    assert.ok(text.includes(tool), tool);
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
  assert.equal((publish.match(/if: steps\.exists\.outputs\.found == 'false'/g) ?? []).length, 2);
  const uses = text.split('\n').filter((line) => /^\s*(- )?uses:/.test(line));
  assert.equal(uses.length, 5);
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

test('ci workflow runs the gate on push and pull request with pinned actions', () => {
  const text = readFileSync(join(repo, '.github', 'workflows', 'ci.yml'), 'utf8');
  assert.match(text, /^name:\s*gate\s*$/m);
  assert.match(text, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\n^concurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n {2}cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}\n/m);
  assert.match(text, /^ {2}contents:\s*read\s*$/m);
  assert.match(text, /runs-on:\s*ubuntu-24\.04/);
  assert.match(text, /rustup toolchain install 1\.100\.1 --profile minimal --component clippy,rustfmt/);
  assert.match(text, /rustup default 1\.100\.1/);
  assert.equal(text.includes('dtolnay/rust-toolchain'), false);
  assert.match(text, /node-version:\s*22\b/);
  assert.match(text, /go-version:\s*'1\.26\.11'/);
  assert.match(text, /cache:\s*false/);
  assert.match(text, /bash \.github\/workflows\/gate-setup\.sh/);
  assert.match(text, /node --test \.github\/workflows\/gate-prerequisites\.mjs/);
  assert.match(text, /nice -n 10 tools\/gate\.sh/);
  const uses = text.split('\n').filter((line) => /^\s*(- )?uses:/.test(line));
  assert.equal(uses.length, 3);
  for (const line of uses) {
    assert.match(line, /uses:\s*[\w.-]+(?:\/[\w.-]+)+@[0-9a-f]{40} # \S+\s*$/);
  }
  assert.match(text, /actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1/);
  assert.match(text, /actions\/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7\.2\.0/);
  assert.match(text, /actions\/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7\.1\.0/);
});

test('gate setup installs prerequisite tools outside tools/gate.sh', () => {
  const setup = readFileSync(join(repo, '.github', 'workflows', 'gate-setup.sh'), 'utf8');
  const gate = readFileSync(join(repo, 'tools', 'gate.sh'), 'utf8');
  const needles = [
    'sudo apt-get install -y',
    'build-essential',
    'clang-tidy',
    'cppcheck',
    'gcc-mingw-w64-x86-64',
    'libffi-platypus-perl',
    'octave-dev',
    'openjdk-22-jdk-headless',
    'libperl-critic-perl',
    'libtest2-suite-perl',
    'octave',
    'perltidy',
    'wine64',
    'rustup target add',
    'thumbv7em-none-eabihf',
    'wasm32-unknown-unknown',
    'x86_64-pc-windows-gnu',
    'sudo npm install --global typescript@5.9.3',
    'ruff==0.17.6',
    'pytest==9.2.0',
    'miss_hit==0.9.44',
    'maturin==1.16.0',
    'cargo fetch --locked --manifest-path python/pyo3/Cargo.toml',
    '--break-system-packages',
    'mvdan.cc/gofumpt@v0.8.0',
    'golang.org/x/tools/cmd/goimports@v0.31.0',
    'honnef.co/go/tools/cmd/staticcheck@v0.8.2',
    'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0',
    'cargo fetch --locked',
    'cargo fetch --locked --manifest-path capi/Cargo.toml',
  ];
  for (const needle of needles) {
    assert.ok(setup.includes(needle), needle);
  }
  // Every tool that gate.sh requires must be in the setup, or be part of the runner image.
  const runner = new Set(['c++', 'cc', 'g++', 'gcc', 'cargo', 'rustup', 'go', 'node', 'perl', 'python3', 'podchecker', 'prove']);
  const alias = {
    java: 'openjdk-22-jdk-headless', javac: 'openjdk-22-jdk-headless', javadoc: 'openjdk-22-jdk-headless',
    mkoctfile: 'octave-dev', tsc: 'typescript', mh_lint: 'miss_hit', mh_metric: 'miss_hit',
    mh_style: 'miss_hit', perlcritic: 'libperl-critic-perl',
    'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64',
  };
  const loop = gate.match(/for _tool in \\\n([\s\S]*?)\ndo\n/)[1].replace(/\\\n/g, ' ');
  for (const tool of loop.split(/\s+/).filter(Boolean)) {
    if (runner.has(tool)) continue;
    assert.ok(setup.includes(alias[tool] ?? tool), `setup does not install ${tool}`);
  }
  assert.match(setup, /\bwine\b/);
  assert.match(setup, /\bwine64\b/);
  for (const banned of ['apt-get', 'npm install', 'pip install', 'go install', 'cargo fetch']) {
    assert.equal(gate.includes(banned), false, banned);
  }
});
