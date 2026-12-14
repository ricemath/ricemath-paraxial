//! Gate prerequisites fail before builds, and workflow actions require immutable pins.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const gatePath = resolve('tools/gate.sh');
const gate = readFileSync(gatePath, 'utf8');
const tools = [
  'c++', 'cargo', 'cc', 'clang-tidy', 'cppcheck', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function temporary(run) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-prerequisites-'));
  try { return run(dir); } finally { rmSync(dir, { recursive: true, force: true }); }
}

function runGate({ missingTool, missingTarget, rustupFails = false, module, component } = {}) {
  return temporary((dir) => {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
    for (const tool of tools) {
      if (tool === missingTool) continue;
      let body = 'exit 0';
      if (tool === 'cargo') {
        body = 'echo "unexpected cargo invocation" >&2; exit 73';
        if (component) {
          body = `if [ "$1" = '${component}' ] && [ "$2" = --version ]; then exit 9; fi\n`
            + 'if [ "$2" = --version ]; then exit 0; fi\n' + body;
        }
      }
      if (tool === 'rustup') {
        body = rustupFails ? 'exit 9'
          : `printf '%s\\n' ${targets.filter((target) => target !== missingTarget).join(' ')}`;
      }
      if (tool === 'perl' && module?.startsWith('Perl')) {
        body = `case "$1" in *'${module.slice(5)}'*) exit 9;; esac\nexit 0`;
      }
      if (tool === 'python3' && module === 'Python pytest') body = 'exit 9';
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/bash', [gatePath], {
      env: { HOME: dir, PATH: bin }, encoding: 'utf8', timeout: 5000,
    });
  });
}

function failsEarly(result, message) {
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given no ${tool}, when the gate runs, then it fails before cargo`, () => {
    failsEarly(runGate({ missingTool: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given no ${target}, when the gate runs, then it fails before cargo`, () => {
    failsEarly(runGate({ missingTarget: target }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when targets are checked, then the gate reports the failure', () => {
  failsEarly(runGate({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest']) {
  test(`Given missing ${module}, when the gate runs, then it fails before cargo`, () => {
    failsEarly(runGate({ module }), `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`);
  });
}
for (const [component, name] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`Given missing ${name}, when the gate runs, then it fails before builds`, () => {
    failsEarly(runGate({ component }), `required Rust component ${name} is not installed`);
  });
}

function checkWorkflow(contents) {
  const marker = 'step "workflow actions are pinned by full commit hash"';
  assert.ok(gate.includes(marker), 'gate contains the workflow pin check');
  const script = gate.split(marker)[1].split('\nstep "')[0];
  return temporary((dir) => {
    if (contents !== null) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/ci.yml'), contents);
    }
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${script}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  });
}
for (const [name, contents] of [
  ['absent workflows', null],
  ['no workflow files', 'name: checks\n'],
  ['full hash and tag', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`],
  ['nested action path', `steps:\n  - uses: owner/repo/path@${'1'.repeat(40)} # v1\n`],
]) {
  test(`Given ${name}, when workflow pins are checked, then they pass`, () => {
    const result = checkWorkflow(contents);
    assert.ifError(result.error);
    assert.equal(result.status, 0, result.stderr);
  });
}
for (const line of ['  - uses: actions/checkout@v4',
  `  - uses: actions/checkout@${'a'.repeat(40)}`,
  '  - uses: actions/checkout@abc # v4']) {
  test(`Given ${line.trim()}, when workflow pins are checked, then they fail`, () => {
    const result = checkWorkflow(`${line}\n`);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /gate: ERROR:.*full commit hash/);
  });
}

function checkRetiredRunners(contents) {
  const marker = 'step "retired macOS runners (macos-13, macos-14) are not named in workflows"';
  assert.ok(gate.includes(marker), 'gate contains the retired runner check');
  const script = gate.split(marker)[1].split('\nstep "')[0];
  return temporary((dir) => {
    if (contents !== null) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/wheels.yml'), contents);
    }
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\nfail() { echo "gate: ERROR: $*" >&2; exit 1; }\n${script}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  });
}
test('Given absent workflows, when the retired runner check runs, then it passes', () => {
  const result = checkRetiredRunners(null);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
test('Given macos-15-intel and macos-15, when the retired runner check runs, then it passes', () => {
  const result = checkRetiredRunners('matrix:\n  include:\n    - os: macos-15-intel\n    - os: macos-15\n');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
for (const runner of ['macos-13', 'macos-14']) {
  test(`Given a workflow naming ${runner}, when the retired runner check runs, then it fails`, () => {
    const result = checkRetiredRunners(`matrix:\n  include:\n    - os: ${runner}\n`);
    assert.ifError(result.error);
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, /gate: ERROR: retired macOS runner named/);
  });
}

function checkRelease(mutate) {
  const marker = 'step "release files: CITATION.cff and .zenodo.json"';
  assert.ok(gate.includes(marker), 'gate contains the release files check');
  const script = gate.split(marker)[1].split('\nstep "')[0];
  return temporary((dir) => {
    for (const name of ['CITATION.cff', '.zenodo.json']) {
      writeFileSync(join(dir, name), mutate(name, readFileSync(resolve(name), 'utf8')));
    }
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${script}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
  });
}
test('Given the real release files, when the release check runs, then it passes', () => {
  const result = checkRelease((name, text) => text);
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
});
test('Given a filled doi in CITATION.cff, when the release check runs, then it fails', () => {
  const result = checkRelease((name, text) => (name === 'CITATION.cff' ? `${text}doi: "10.1234/x"\n` : text));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /CITATION\.cff: doi must be empty/);
});
test('Given a filled doi in .zenodo.json, when the release check runs, then it fails', () => {
  const result = checkRelease((name, text) => (name === '.zenodo.json' ? text.replace('"doi": ""', '"doi": "10.1234/x"') : text));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /\.zenodo\.json: doi must be empty/);
});

test('Given optional repository files, when the gate is read, then only file guards can skip', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.ok(skips.length > 0);
  for (const line of skips) assert.match(line, /SKIPPED: (?:no (?:C|JavaScript) files|excel\/(?:tools\/addin\.mjs|manifest\.xml) \(added by the add-in build row\))/);
  assert.doesNotMatch(gate, /\bhave(?:_go|_xll)?\b|if .*command -v|if .*rustup target/);
});

function checkPackage(listing, status = 0) {
  const marker = 'step "crates.io package: file list and size"';
  assert.ok(gate.includes(marker), 'gate contains the crates.io package check');
  const script = gate.split(marker)[1].split('\nstep "')[0];
  return temporary((dir) => {
    const bin = join(dir, 'bin');
    mkdirSync(bin);
    writeFileSync(join(dir, 'list.txt'), listing.map((path) => `${path}\n`).join(''));
    writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat '${join(dir, 'list.txt')}'\nexit ${status}\n`, { mode: 0o755 });
    return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${script}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000, env: { PATH: `${bin}:${process.env.PATH}` },
    });
  });
}
function repositoryPackage() {
  const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
    encoding: 'utf8', timeout: 60000,
  });
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  return result.stdout.split('\n').filter((line) => line !== '');
}
test('Given the package list of this repository, when the crates.io check runs, then it passes', () => {
  const result = checkPackage(repositoryPackage());
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});
test('Given an extra path, when the crates.io check runs, then it fails and names the path', () => {
  const result = checkPackage([...repositoryPackage(), 'tools/gate.sh']);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: .*not allowed.*tools\/gate\.sh/);
});
test('Given no LICENSE-MIT, when the crates.io check runs, then it fails', () => {
  const result = checkPackage(repositoryPackage().filter((path) => path !== 'LICENSE-MIT'));
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: .*missing.*LICENSE-MIT/);
});
test('Given a failing cargo, when the crates.io check runs, then it fails', () => {
  const result = checkPackage(['Cargo.toml'], 1);
  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /gate: ERROR: .*cargo package --list failed/);
});

test('Given release.yml, when read, then the trigger, permissions, jobs and pins are safe', () => {
  const text = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\npermissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(text, /pull_request|workflow_dispatch|schedule|branches/);
  assert.doesNotMatch(text, /secrets\./);
  const [top, jobs] = text.split(/^jobs:\n/m);
  assert.doesNotMatch(top, /id-token/);
  const [check, publish] = jobs.split(/^ {2}publish-crate:\n/m);
  assert.match(check, /^ {2}check:\n/);
  assert.doesNotMatch(check, /id-token|environment/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo publish --dry-run --locked/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write\n/m);
  assert.match(publish, /^ {6}- uses: rust-lang\/crates-io-auth-action@[0-9a-f]{40} # v1\.0\.6\n {8}id: auth\n {8}if: steps\.exists\.outputs\.found == 'false'$/m);
  assert.match(publish, /if: steps\.exists\.outputs\.found == 'false'\n {8}run: cargo publish --locked\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}/);
  assert.equal(text.split('id-token: write').length, 2);
  const uses = text.split('\n').filter((line) => /^\s*-?\s*uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) assert.match(line, /uses: [\w.\/-]+@[0-9a-f]{40} # v\S+$/);
});
