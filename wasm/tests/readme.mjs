// README test (node --test): runs every example block of wasm/js/README.md on the built package and compares its
// output with the text block after it. It also checks the title, the section order, the links and the old repository name.
// A block with an import line is a whole program and runs alone (the package name maps to the built wrapper and
// load() gets the built bytes). The other blocks use the module `m` and run together in one program.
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
const measuredStart = lines.indexOf('## Measured inputs');
const measuredEnd = lines.indexOf('## Errors');

const sections = [
  '## Install', '## Quick start', '## Functions', '## Measured inputs', '## Errors', '## Number types', '## Accuracy',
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
      if (!url.startsWith('https://') && !url.startsWith('#')) problems.push(`line ${i + 1} link does not start with https:// or #: ${url}`);
    }
  });
  return problems;
}

/** Pairs of a js block and the text block that follows it (the expected output). */
function exampleBlocks() {
  /** @type {{ code: string, expected: string, line: number }[]} */
  const found = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.indexOf('```', i + 1);
    assert.ok(close > i, `unclosed js block at line ${i + 1}`);
    let k = close + 1;
    while (k < lines.length && lines[k].trim() === '') k++;
    if (lines[k] === '```text') {
      const end = lines.indexOf('```', k + 1);
      assert.ok(end > k, `unclosed text block at line ${k + 1}`);
      found.push({ code: lines.slice(i + 1, close).join('\n'), expected: lines.slice(k + 1, end).join('\n'), line: i + 1 });
    }
    i = close;
  }
  return found;
}

test('README title and sections are in order', () => {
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

test('README links start with https:// or # and no line names ricemath-paraxial-rust', () => {
  assert.deepEqual(lineProblems(lines), []);
});

test('the checker names a line with the old repository name or a relative link', () => {
  const bad = lineProblems(['ok', 'see ricemath-paraxial-rust here', '[x](docs/wasm.md)', '[y](#install)']);
  assert.equal(bad.length, 2);
  assert.match(bad[0], /^line 2 /);
  assert.match(bad[1], /^line 3 /);
});

test('every function has an example, and every example prints the output that the page shows', { timeout: 120_000 }, () => {
  const wasm = join(root, 'target', 'wasm', 'ricemath_paraxial_wasm.wasm');
  assert.ok(existsSync(wasm), `built module ${wasm} (run the WebAssembly build step first)`);
  const blocks = exampleBlocks();
  const programs = blocks.filter((b) => b.code.includes('import '));
  const snippets = blocks.filter((b) => !b.code.includes('import '));
  assert.equal(programs.length, 2, 'Quick start has one program with a result and one with an error');
  const functionSections = lines.filter((l) => l.startsWith('#### `')).length;
  assert.ok(functionSections >= 49, `function sections: ${functionSections}`);
  const inMeasured = (b) => b.line > measuredStart && b.line < measuredEnd;
  assert.equal(snippets.filter((b) => !inMeasured(b)).length, functionSections, 'one example for each function section');
  assert.ok(snippets.some(inMeasured), 'the measured inputs section has examples');
  const wrapper = pathToFileURL(join(js, 'paraxial.js')).href;
  const work = mkdtempSync(join(tmpdir(), 'paraxial-readme-'));
  /** @param {string} name @param {string} source */
  const run = (name, source) => {
    writeFileSync(join(work, name), `import { readFileSync } from 'node:fs';\n${source}\n`);
    return execFileSync('node', [join(work, name), wasm], { encoding: 'utf8' }).trimEnd();
  };
  try {
    programs.forEach((b, i) => {
      const source = b.code
        .replace("from '@ricemath/paraxial'", `from '${wrapper}'`)
        .replace('await load()', 'await load(readFileSync(process.argv[2]))');
      assert.equal(run(`program${i}.mjs`, source), b.expected, `program at line ${b.line}`);
    });
    const head = `import { load } from '${wrapper}';\nconst m = await load(readFileSync(process.argv[2]));\n`;
    const body = snippets.map((b) => `{\n${b.code}\n}\nconsole.log('@@@');`).join('\n');
    const chunks = run('snippets.mjs', head + body).split(/@@@\n?/);
    snippets.forEach((b, i) => {
      assert.equal(chunks[i].trimEnd(), b.expected, `example at line ${b.line}`);
    });
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
