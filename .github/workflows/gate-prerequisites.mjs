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
  'aarch64-linux-gnu-gcc', 'c++', 'cargo', 'cc', 'clang-tidy', 'cobc', 'cppcheck', 'dotnet', 'g++', 'gcc', 'go',
  'gofumpt', 'goimports', 'golangci-lint', 'java', 'javac', 'javadoc', 'mh_lint', 'mh_metric', 'mh_style',
  'mkoctfile', 'node', 'octave', 'perl', 'perlcritic', 'perltidy', 'prove',
  'python3', 'pyright', 'qemu-aarch64', 'R', 'Rscript', 'ruff', 'rustup', 'staticcheck', 'tsc', 'wine', 'x86_64-w64-mingw32-gcc',
];
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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
      if (tool === 'python3' && module?.startsWith('Python ')) {
        body = `case "$*" in *'import ${module.slice(7)}'*) exit 9;; esac\nexit 0`;
      }
      if (tool === 'Rscript' && module === 'R testthat') body = 'exit 9';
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
for (const module of ['Perl FFI::Platypus', 'Perl Test2::V0', 'Python pytest', 'Python maturin']) {
  test(`Given missing ${module}, when the gate runs, then it fails before cargo`, () => {
    failsEarly(runGate({ module }), `required ${module.split(' ')[0]} module ${module.split(' ')[1]} is missing`);
  });
}
test('Given missing R testthat, when the gate runs, then it fails before cargo', () => {
  failsEarly(runGate({ module: 'R testthat' }), 'required R package testthat is missing');
});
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

// No stored secret: the crates.io token comes only from the short-lived token of the auth step,
// in the env of the one cargo publish step.
function checkReleaseToken(text) {
  assert.doesNotMatch(text, /secrets\./);
  assert.equal(text.split('CARGO_REGISTRY_TOKEN').length, 2, 'CARGO_REGISTRY_TOKEN occurs exactly once');
  const publish = text.split(/^ {2}publish-crate:\n/m)[1];
  assert.ok(publish, 'publish-crate job exists');
  assert.match(
    publish,
    /^ {6}- name: Get a short-lived crates\.io token\n {8}id: auth\n/m,
  );
  assert.match(
    publish,
    /^ {6}- run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/m,
  );
}

test('Given release.yml, when the token check runs, then it passes', () => {
  checkReleaseToken(readFileSync(resolve('.github/workflows/release.yml'), 'utf8'));
});
test('Given a stored secret at job level, when the token check runs, then it fails', () => {
  const text = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  const jobLevel = text.replace(
    '    environment: crates-io\n',
    '    environment: crates-io\n    env:\n      CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}\n',
  );
  assert.notEqual(jobLevel, text);
  assert.throws(() => checkReleaseToken(jobLevel));
});
test('Given a stored secret in a second step, when the token check runs, then it fails', () => {
  const text = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  const secondStep = `${text}      - name: Other\n        run: echo\n        env:\n          CARGO_REGISTRY_TOKEN: \${{ secrets.CARGO_REGISTRY_TOKEN }}\n`;
  assert.throws(() => checkReleaseToken(secondStep));
});

test('Given release.yml, when read, then the trigger, permissions, jobs and pins are safe', () => {
  const text = readFileSync(resolve('.github/workflows/release.yml'), 'utf8');
  assert.match(text, /^name: release$/m);
  assert.match(text, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\npermissions:\n {2}contents: read\n/m);
  assert.doesNotMatch(text, /pull_request|schedule|branches/);
  const [top, jobs] = text.split(/^jobs:\n/m);
  assert.doesNotMatch(top, /id-token/);
  const [check, publish] = jobs.split(/^ {2}publish-crate:\n/m);
  assert.match(check, /^ {2}check:\n/);
  // The check job has no token, no environment and no full gate (gate.sh runs in ci.yml).
  assert.doesNotMatch(check, /id-token|environment|secrets\.|gate\.sh/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {4}permissions:\n {6}contents: read\n {6}id-token: write\n {6}attestations: write\n {4}steps:\n/m);
  checkReleaseToken(text);
  const uses = text.split('\n').filter((line) => /^\s*-?\s*uses:/.test(line));
  assert.ok(uses.length > 0);
  for (const line of uses) assert.match(line, /uses: [\w.\/-]+@[0-9a-f]{40} # \S+$/);
});

// The gate job runs in the shared tool image, so the workflow and setup script must not install tools.
const ci = readFileSync(resolve('.github/workflows/ci.yml'), 'utf8');
const setup = readFileSync(resolve('.github/workflows/gate-setup.sh'), 'utf8');
const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed';

test('Given ci.yml, when the gate job is read, then it runs in the gate image by sha256 digest', () => {
  assert.match(ci, /^ {4}container:\n {6}image: (\S+)$/m);
  assert.equal(ci.match(/^ {6}image: (\S+)$/m)[1], gateImage);
  assert.match(gateImage, /@sha256:[0-9a-f]{64}$/);
});
test('Given ci.yml, when the checkout is read, then it uses fetch-depth 0', () => {
  assert.match(ci, /uses: actions\/checkout@[0-9a-f]{40} # v\S+\n {8}with:\n {10}fetch-depth: 0\n/);
});
test('Given ci.yml, when the steps are read, then safe.directory is set for the workspace', () => {
  assert.match(ci, /^ {6}- run: git config --global --add safe\.directory "\$GITHUB_WORKSPACE"$/m);
});
test('Given ci.yml, when the steps are read, then no step installs a tool or language', () => {
  assert.doesNotMatch(ci, /apt-get|rustup|setup-node|setup-go|setup-python|pip install|npm install|go install|cargo install/);
});
test('Given gate-setup.sh, when read, then it installs no tool', () => {
  assert.doesNotMatch(setup, /\b(apt-get|apt|rustup|sudo|pip3?|npm|install|curl|wget)\b|go install|cargo install/);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
  assert.match(setup, /git ls-files '\*Cargo\.lock'/);
  assert.match(setup, /core_version=\$\(sed -n .*ricemath-core.*Cargo\.toml\)/);
  assert.match(setup, /mktemp -d/);
  assert.match(setup, /ricemath-core = "%s"/);
  assert.match(setup, /cargo fetch --manifest-path "\$fetch_dir\/Cargo\.toml"/);
  assert.match(setup, /trap 'rm -rf "\$fetch_dir"' EXIT/);
});
