// Replay the native transport stream through the public JavaScript call API.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ParaxialError, STATUS } from '../js/paraxial.js';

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
// D5.3: each named member gives the bits of the generic call (the route tolerance is zero).
const memberOf = new Map();
for (const member of Object.keys(m.f64)) {
  if (member !== 'call' && !/(F32|Ratio|I64)$/.test(member)) memberOf.set(member.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`), member);
}
assert.deepEqual([...memberOf.keys()].sort(), [...m.functionNames].sort(), 'one named member per function');
const memberRows = new Map();
function memberParity(type, name, values, expectedBits, label) {
  const member = memberOf.get(name);
  let input = values;
  if (name === 'system_seidel') {
    // Member form: (curvatures, indices, gaps, marginal_height, marginal_slope, chief_height, chief_slope).
    // Stream form: -1, the three list lengths, the lists, then the two rays.
    const [nc, nn, ng] = values.slice(1, 4);
    if (!(values[0] === -1 && nc > 0 && nn === nc + 1 && ng === nc - 1 && values.length === 8 + nc + nn + ng)) return;
    const at = [4, 4 + nc, 4 + nc + nn, 4 + nc + nn + ng];
    input = [values.slice(at[0], at[1]), values.slice(at[1], at[2]), values.slice(at[2], at[3]), ...values.slice(at[3])];
  }
  const result = m[type][member](...input);
  const got = (typeof result === 'number' ? [result] : Object.values(result)).map(bits);
  memberRows.set(`${type}:${name}`, (memberRows.get(`${type}:${name}`) ?? 0) + 1);
  if (got.join(';') !== expectedBits.join(';')) difference(`${type}.${member} ${label}: member bits ${got} differ from call bits ${expectedBits}`);
}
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
  if (gotStatus === 0) memberParity(type, name, list(args).map(decode), actualBits, label);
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
for (const type of ['f64', 'f32']) {
  for (const name of m.functionNames) assert.ok(memberRows.get(`${type}:${name}`) > 0, `no member parity row for ${type}.${name}`);
}

// D5.4: refused calls give BAD_CALL; the rare codes decode to their names.
for (const type of ['f64', 'f32']) {
  const api = m[type];
  const refused = (f, input, why) => assert.throws(f, (error) => error instanceof ParaxialError && error.status === STATUS.BAD_CALL && error.code === 'bad_call' && error.input === input, `${type} ${why}`);
  refused(() => api.call('no_such_function', [1]), '', 'unknown name');
  refused(() => api.call('thin_lens', []), '', 'too few values');
  refused(() => api.call('thin_lens', [1, 2]), '', 'too many values for the function');
  refused(() => api.call('gouy_phase_hermite_gauss', [1, 2, 0.5, 1]), '', 'mode index not whole');
  refused(() => api.call('system_seidel', [2, 1]), '', 'wrong seidel list length');
  refused(() => api.thinLens(), '', 'member with no argument');
  refused(() => api.thinLens(null, null), '', 'member with null arguments');
  assert.throws(() => api.call('thin_lens', null), TypeError, `${type} null argument list`);
  const raw = type === 'f64' ? m.exports.rm_paraxial_wasm_call : m.exports.rm_paraxial_wasm_call_f32;
  m.exports.rm_paraxial_wasm_args(1);
  assert.equal(raw(m.functionNames.length), STATUS.BAD_CALL, `${type} unknown function number`);
  assert.equal(raw(0xFFFFFFFF), STATUS.BAD_CALL, `${type} largest function number`);
  // A null pointer of the module: an unknown function number has no name (address 0).
  assert.equal(m.exports.rm_paraxial_wasm_function_name(m.functionNames.length), 0, 'null name address');
  assert.equal(m.exports.rm_paraxial_wasm_args(0x7FFFFFFF), 0, 'null argument address for too many values');
}
const statusText = (status) => {
  const bytes = new Uint8Array(m.exports.memory.buffer);
  let end = m.exports.rm_paraxial_wasm_status_name(status);
  const start = end;
  while (bytes[end] !== 0) end += 1;
  return new TextDecoder().decode(bytes.subarray(start, end));
};
for (const [status, name] of [[STATUS.OK, 'ok'], [STATUS.INVALID_INPUT, 'invalid_input'], [STATUS.NO_VALUE, 'no_value'], [STATUS.NULL_POINTER, 'null_pointer'], [STATUS.PANIC, 'panic'], [STATUS.BAD_CALL, 'bad_call'], [99, 'unknown_error']]) {
  assert.equal(statusText(status), name, `status name ${status}`);
}
if (differences) throw new Error(`${differences} differing rows`);
console.log(`wasm replay: ${count} fixture rows with equal bits; ${[...memberRows.values()].reduce((a, b) => a + b, 0)} named member rows equal`);
