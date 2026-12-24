// Check the deliberately small declaration grammar against runtime exports and members.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/paraxial.js';

const source = readFileSync(new URL('../js/paraxial.js', import.meta.url), 'utf8');
const types = readFileSync(new URL('../js/paraxial.d.ts', import.meta.url), 'utf8');
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
const sorted = (values) => [...values].sort();
const names = (text, pattern) => [...text.matchAll(pattern)].map((match) => match[1]);
assert.doesNotMatch(source, /export\s*(?:\{|default\b)/);
const exports = names(source, /^export\s+(?:async\s+)?(?:const|let|var|class|function)\s+(\w+)/gm);
const declarations = names(types, /^export\s+declare\s+(?:const|let|var|class|function)\s+(\w+)/gm);
assert.deepEqual(sorted(exports), sorted(Object.keys(wrapper)), 'JavaScript exports');
assert.deepEqual(sorted(exports), sorted(declarations), 'declared value exports');
const functions = types.match(/export interface Functions \{([\s\S]*?)^\}/m);
assert.ok(functions, 'Functions interface');
const members = names(functions[1], /^\s+(\w+)\(/gm);
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_paraxial_wasm.wasm'));
assert.deepEqual(sorted(new Set(members.filter((name) => name !== 'callMeasured'))), sorted(Object.keys(m.f64)), 'Functions members');
assert.deepEqual(sorted(new Set(members.filter((name) => name !== 'callMeasured'))), sorted(Object.keys(m.f32)), 'f32 members');
// The package is published as @ricemath/paraxial (wasm/tests/package.mjs checks the packed files).
assert.equal('private' in pkg, false, 'package is not private');
assert.equal(pkg.publishConfig?.access, 'public', 'package is public');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${exports.length} value exports, ${members.length} Functions members`);
