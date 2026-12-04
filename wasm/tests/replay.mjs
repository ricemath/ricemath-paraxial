// Replay the native transport stream through the public JavaScript call API.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ParaxialError } from '../js/paraxial.js';

const module = new WebAssembly.Module(readFileSync(process.argv[3] ?? 'target/wasm/ricemath_paraxial_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
function decode(hex) {
  assert.match(hex, /^[0-9a-f]{16}$/);
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
function bits(value) {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, '0');
}
const list = (text) => text === '-' ? [] : text.split(';');
let count = 0;
let end;
let differences = 0;
const seen = new Set();
function difference(message) {
  if (differences < 20) console.error(message);
  differences += 1;
}
for (const line of readFileSync(process.argv[2] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END [0-9]+$/);
    end = Number(line.slice(4));
    assert.ok(Number.isSafeInteger(end) && end > 0, 'positive END count');
    continue;
  }
  assert.equal(end, undefined, 'row after END');
  const cells = line.split('\t');
  assert.equal(cells.length, 8, 'R column count');
  const [tag, type, number, label, args, expected, status, field] = cells;
  assert.equal(tag, 'R');
  assert.ok(type === 'f64' || type === 'f32', 'precision');
  assert.match(number, /^(?:0|[1-9][0-9]*)$/, 'function number');
  assert.match(status, /^(?:0|[1-9][0-9]*)$/, 'status');
  const name = m.functionNames[Number(number)];
  assert.ok(name, `unknown function ${number}`);
  seen.add(`${type}:${number}`);
  count += 1;
  let actual = [];
  let gotStatus = 0;
  let gotField = '-';
  try { actual = m[type].call(name, list(args).map(decode)); }
  catch (error) {
    if (!(error instanceof ParaxialError)) throw error;
    gotStatus = error.status;
    gotField = error.input || '-';
  }
  const actualBits = actual.map(bits);
  if (gotStatus !== Number(status) || gotField !== field || actualBits.join(';') !== list(expected).join(';')) {
    difference(`${type} ${name} ${label}: status ${gotStatus}/${status}, field ${gotField}/${field}, bits ${actualBits}/${expected}`);
  }
}
assert.equal(count, end, 'row count differs from END');
for (const type of ['f64', 'f32']) {
  for (let k = 0; k < m.functionNames.length; k += 1) assert.ok(seen.has(`${type}:${k}`), `missing ${type} function ${k}`);
  for (const [member, name, args] of [
    ['thinLens', 'thin_lens', [0.5]],
    ['beamRadius', 'beam_radius', [0.001, 2, 3]],
    ['realTransfer', 'real_transfer', [2, 0.1, 0.2]],
  ]) {
    const result = m[type][member](...args);
    const values = typeof result === 'number' ? [result] : Object.values(result);
    assert.deepEqual(values.map(bits), m[type].call(name, args).map(bits), `${type}.${member}`);
  }
}
if (differences) throw new Error(`${differences} differing rows`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
