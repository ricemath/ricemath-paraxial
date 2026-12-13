// README test (node --test): runs the Node quick start and every function example of wasm/js/README.md on the built
// package and compares the output with the page, then checks the section order, the links and the old repository name.
// Run from the repository root after the WebAssembly build (target/wasm/ricemath_paraxial_wasm.wasm).
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';

const root = resolve(import.meta.dirname, '..', '..');
const js = join(root, 'wasm', 'js');
const lines = readFileSync(join(js, 'README.md'), 'utf8').split('\n');

const sections = [
  '## Install', '## Quick start', '## Words to know', '## Functions', '## Errors', '## Number types', '## Accuracy',
  '## Release notes', '## Help', '## Technical notes',
];

/** Problems: a line that names the old repository, or a link that does not start with https://. */
/** @param {string[]} readmeLines */
function lineProblems(readmeLines) {
  /** @type {string[]} */
  const problems = [];
  readmeLines.forEach((line, i) => {
    if (line.includes('ricemath-paraxial-rust')) problems.push(`line ${i + 1} names ricemath-paraxial-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|(?:^|\s)([a-z][a-z0-9+.-]*:\/\/[^\s)]*)/g)) {
      const url = m[1] ?? m[2];
      if (!url.startsWith('https://') && !url.startsWith('#')) problems.push(`line ${i + 1} link is not absolute or a # link: ${url}`);
    }
  });
  return problems;
}

/** The first js block after "### Node". */
function nodeExample() {
  const start = lines.indexOf('### Node');
  assert.ok(start >= 0, 'Node quick start section');
  const open = lines.indexOf('```js', start);
  const close = lines.indexOf('```', open + 1);
  assert.ok(open > start && close > open, 'js block');
  return lines.slice(open + 1, close);
}

test('README sections are in order', () => {
  assert.equal(lines[0], '# @ricemath/paraxial, for JavaScript and TypeScript');
  let inFence = false;
  /** @type {string[]} */
  const found = [];
  for (const line of lines) {
    if (line.startsWith('```')) inFence = !inFence;
    else if (!inFence && line.startsWith('## ')) found.push(line);
  }
  assert.deepEqual(found, sections);
});

test('README links start with https:// and no line names ricemath-paraxial-rust', () => {
  assert.deepEqual(lineProblems(lines), []);
});

test('the checker names a line with the old repository name or a relative link', () => {
  const bad = lineProblems(['ok', 'see ricemath-paraxial-rust here', '[x](docs/wasm.md)']);
  assert.equal(bad.length, 2);
  assert.match(bad[0], /^line 2 /);
  assert.match(bad[1], /^line 3 /);
});

test('the Node example prints the output of its comments', { timeout: 60_000 }, () => {
  const wasm = join(root, 'target', 'wasm', 'ricemath_paraxial_wasm.wasm');
  assert.ok(existsSync(wasm), `built module ${wasm} (run the WebAssembly build step first)`);
  const code = nodeExample();
  /** @type {string[]} */
  const expected = [];
  for (const line of code) {
    if (line.includes('console.log')) expected.push(line.slice(line.lastIndexOf(' // ') + 4).trim());
  }
  assert.ok(expected.length >= 2, 'expected output in comments');
  const work = mkdtempSync(join(tmpdir(), 'paraxial-readme-'));
  try {
    // The example runs as written, except that the package name maps to the built wrapper and load() gets the built bytes.
    const source = code.join('\n')
      .replace("from '@ricemath/paraxial'", `from '${pathToFileURL(join(js, 'paraxial.js')).href}'`)
      .replace('await load()', 'await load(readFileSync(process.argv[2]))');
    writeFileSync(join(work, 'example.mjs'), `import { readFileSync } from 'node:fs';\n${source}\n`);
    const out = execFileSync('node', [join(work, 'example.mjs'), wasm], { encoding: 'utf8' });
    assert.deepEqual(out.trimEnd().split('\n'), expected);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

/** Each function example: the js block after "**Example:**" and the text block after it. */
function functionExamples() {
  /** @type {{ name: string, code: string, expected: string }[]} */
  const found = [];
  let name = '';
  for (let i = 0; i < lines.length; i++) {
    const h = /^### `(\w+)`$/.exec(lines[i]);
    if (h) name = h[1];
    if (name && lines[i] === '**Example:**') {
      const open = lines.indexOf('```js', i);
      const close = lines.indexOf('```', open + 1);
      const tOpen = lines.indexOf('```text', close);
      const tClose = lines.indexOf('```', tOpen + 1);
      found.push({ name, code: lines.slice(open + 1, close).join('\n'), expected: lines.slice(tOpen + 1, tClose).join('\n') });
    }
  }
  return found;
}

test('every function example prints the result that the page shows', { timeout: 60_000 }, async () => {
  const wasm = join(root, 'target', 'wasm', 'ricemath_paraxial_wasm.wasm');
  assert.ok(existsSync(wasm), `built module ${wasm} (run the WebAssembly build step first)`);
  const { load, ParaxialError } = await import(pathToFileURL(join(js, 'paraxial.js')).href);
  const m = await load(readFileSync(wasm));
  const examples = functionExamples();
  assert.ok(examples.length >= 49, `found ${examples.length} function examples`);
  const AsyncFunction = Object.getPrototypeOf(async function () {}).constructor;
  for (const { name, code, expected } of examples) {
    /** @type {string[]} */
    const printed = [];
    await new AsyncFunction('m', 'ParaxialError', 'console', code)(m, ParaxialError, { log: (/** @type {unknown[]} */ ...a) => printed.push(a.join(' ')) });
    assert.equal(printed.join('\n'), expected, name);
  }
});

test('every public function has an example', () => {
  const names = new Set(functionExamples().map((e) => e.name));
  const declared = [...readFileSync(join(js, 'paraxial.d.ts'), 'utf8').matchAll(/^  (\w+)\(\.\.\.args: Arg\[\]\)/gm)].map((x) => x[1]);
  assert.equal(declared.length, 49);
  assert.deepEqual(declared.filter((n) => !names.has(n)), []);
});
