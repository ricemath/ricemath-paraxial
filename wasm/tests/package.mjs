// npm package test (node --test, under 1 minute): build, pack, install the tarball, load() with no argument.
// Run from the repository root. The fixture results come from the fixture_results example
// (argument 1 or target/wasm/fixture_results.tsv; the test makes the file when it is missing).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

const root = resolve(import.meta.dirname, '..', '..');
const js = join(root, 'wasm', 'js');
const manifest = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const cargoVersion = /^version = "([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1];

/** First f64 row with status 0 of the recorded fixture results: function number, arguments, result bits. */
function fixtureRow() {
  const path = process.argv[2] ?? join(root, 'target', 'wasm', 'fixture_results.tsv');
  if (!existsSync(path)) {
    mkdirSync(join(root, 'target', 'wasm'), { recursive: true });
    writeFileSync(path, execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-paraxial-wasm', '--example', 'fixture_results'], { cwd: root, maxBuffer: 1 << 28 }));
  }
  for (const line of readFileSync(path, 'utf8').split('\n')) {
    const [tag, type, number, , args, expected, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && args !== '-' && expected !== '-') {
      return { number: Number(number), args: args.split(';'), expected: expected.split(';') };
    }
  }
  throw new Error(`no f64 row with status 0 in ${path}`);
}

const view = new DataView(new ArrayBuffer(8));
/** @param {string} hex */
function decode(hex) {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
/** @param {number} value */
function bits(value) {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
}

test('package.json: no private key, version of Cargo.toml, files list', () => {
  assert.equal('private' in manifest, false);
  assert.equal(manifest.version, cargoVersion);
  assert.deepEqual([...manifest.files].sort(), ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'paraxial.d.ts', 'paraxial.js', 'paraxial.wasm']);
});

const cargoRepository = /^repository = "([^"]+)"/m.exec(readFileSync(join(root, 'Cargo.toml'), 'utf8'))?.[1];

test('package.json: repository, homepage, bugs and keywords name the root Cargo.toml repository', () => {
  assert.ok(cargoRepository, 'Cargo.toml repository field');
  assert.equal(manifest.repository?.url, `git+${cargoRepository}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(manifest.repository?.directory, 'wasm/js', 'repository.directory');
  assert.ok(String(manifest.homepage).startsWith(cargoRepository), 'homepage must start with the Cargo.toml repository');
  assert.ok(String(manifest.bugs?.url).startsWith(cargoRepository), 'bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(manifest.keywords) && manifest.keywords.length > 0, 'keywords must be a non-empty list');
  assert.equal(manifest.version, cargoVersion, 'version must equal the Cargo.toml version');
});

test('npm pack tarball installs; load() with no argument and load(bytes) give the fixture bits', { timeout: 60_000 }, async () => {
  execFileSync('bash', [join(root, 'wasm', 'build-npm.sh')], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] });
  for (const file of ['paraxial.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) assert.ok(existsSync(join(js, file)), `build-npm.sh output ${file}`);
  const row = fixtureRow();

  const work = mkdtempSync(join(tmpdir(), 'paraxial-npm-'));
  try {
    const packed = JSON.parse(execFileSync('npm', ['pack', '--json', '--pack-destination', work], { cwd: js, encoding: 'utf8' }));
    const listed = packed[0].files.map((/** @type {{path: string}} */ f) => f.path).sort();
    // npm always adds package.json; every other file is in the "files" list, and the list is complete.
    assert.deepEqual(listed, [...manifest.files, 'package.json'].sort(), 'tarball file list');
    assert.ok(listed.includes('paraxial.wasm'), 'tarball holds the .wasm file');
    const tarball = join(work, packed[0].filename);
    // No file of the tarball may name the old repository (the npm page links to the repository).
    const oldName = 'ricemath-paraxial-rust';
    for (const entry of listed) {
      const text = execFileSync('tar', ['-xOzf', tarball, `package/${entry}`], { encoding: 'latin1', maxBuffer: 1 << 28 });
      assert.ok(!text.includes(oldName), `tarball file ${entry} must not contain ${oldName}`);
    }

    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"name":"probe","private":true,"type":"module"}\n');
    execFileSync('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', tarball], { cwd: app, stdio: 'ignore' });
    // The probe imports the package by its name, so the "exports" map of the installed package is used.
    writeFileSync(join(app, 'probe.mjs'), "export * from '@ricemath/paraxial';\n");
    const pkg = await import(pathToFileURL(join(app, 'probe.mjs')).href);

    const fromFile = await pkg.load();
    const bytes = readFileSync(join(app, 'node_modules', '@ricemath', 'paraxial', 'paraxial.wasm'));
    const fromBytes = await pkg.load(bytes);
    for (const m of [fromFile, fromBytes]) {
      assert.equal(m.version, cargoVersion, 'module version');
      const name = m.functionNames[row.number];
      assert.deepEqual(m.f64.call(name, row.args.map(decode)).map(bits), row.expected, `${name} bits`);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
