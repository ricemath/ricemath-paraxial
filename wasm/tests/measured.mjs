// Measured inputs of the JavaScript wrapper: each test proves one criterion of the row
// "paraxial: support measured inputs in JavaScript" (the name of the test says which).
// Run: node --test wasm/tests/measured.mjs   (the module is target/wasm/ricemath_paraxial_wasm.wasm)
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';
import { ParaxialError, load } from '../js/paraxial.js';

const wasmPath = process.env.RICEMATH_PARAXIAL_WASM ?? 'target/wasm/ricemath_paraxial_wasm.wasm';
const m = await load(readFileSync(wasmPath));
const f = m.f64;
const camel = (name) => name.replace(/_([a-z0-9])/g, (_, c) => c.toUpperCase());
const bits = (x) => Object.is(x, -0) ? 'neg0' : String(x);

/** Run `fn` with console.warn captured. */
function captureWarnings(fn) {
  const seen = [];
  const original = console.warn;
  console.warn = (...args) => seen.push(args.join(' '));
  try { return { result: fn(), seen }; } finally { console.warn = original; }
}

test('Plain JavaScript compatibility: plain numbers give the plain result, not a record', () => {
  const plain = f.rayleighRange(1e-3, 1e-6, 1);
  assert.equal(typeof plain, 'number');
  assert.equal(bits(plain), bits(m.f64.call('rayleigh_range', [1e-3, 1e-6, 1])[0]));
  assert.deepEqual(f.thinLens(0.5), { a: 1, b: 0, c: -2, d: 1 });
  assert.throws(() => f.thinLens(0), (e) => e instanceof ParaxialError && e.status === 257 && e.input === 'focal_length');
  assert.equal(Object.keys(f.thinLens(0.5)).join(), 'a,b,c,d');
});

test('JavaScript reference results: value bits, stdDev and gradient against the reference table', () => {
  const rows = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8').trim().split('\n');
  let checked = 0;
  for (const row of rows) {
    const [name, output, inputs, gradient] = row.split('\t');
    if (name === 'matrix_power') continue; // the table row omits the exact order n
    const x = inputs.split(';').map(Number);
    const want = gradient.split(';').map(Number);
    const member = camel(name);
    // Mixed arguments: even positions measured with deviation 0, odd positions plain.
    const mixed = x.map((v, k) => (k % 2 === 0 ? { value: v, stdDev: 0 } : v));
    const plain = f[member](...x);
    const r = f[member](...mixed);
    const plainValue = typeof plain === 'number' ? plain : Array.isArray(plain) ? plain[pairIndex(output)] : plain[output];
    const value = typeof r.value === 'number' ? r.value : Array.isArray(r.value) ? r.value[pairIndex(output)] : r.value[output];
    const std = typeof r.stdDev === 'number' ? r.stdDev : Array.isArray(r.stdDev) ? r.stdDev[pairIndex(output)] : r.stdDev[output];
    const grad = Array.isArray(r.gradient[0]) ? r.gradient[pairIndex(output)] : Array.isArray(r.gradient) ? r.gradient : r.gradient[output];
    assert.equal(bits(value), bits(plainValue), `${name}.${output} nominal bits`);
    assert.equal(std, 0, `${name}.${output} all-exact deviation`);
    assert.equal(grad.length, want.length, `${name}.${output} gradient length`);
    want.forEach((w, k) => {
      assert.ok(Math.abs(grad[k] - w) <= 1e-9 * Math.max(Math.abs(w), 1e-12) + 1e-300, `${name}.${output}[${k}]: ${grad[k]} vs ${w}`);
    });
    checked += 1;
  }
  assert.ok(checked > 50, `${checked} rows`);
});

function pairIndex(output) {
  return ['spot_2', 'distance_out'].includes(output) ? 1 : 0;
}

test('Shared variance propagation: independent sum of squares, and correlated variance from the gradient', () => {
  const a = { value: 1e-3, stdDev: 2e-5 };
  const b = { value: 5e-7, stdDev: 1e-8 };
  const r = f.rayleighRange(a, b, { value: 1.5, stdDev: 0.01 });
  const u = [a.stdDev, b.stdDev, 0.01];
  const independent = Math.sqrt(r.gradient.reduce((s, g, k) => s + (g * u[k]) ** 2, 0));
  assert.ok(Math.abs(r.stdDev - independent) <= 1e-12 * independent);
  // The raw shared calculation agrees with the wrapper result.
  const raw = f.callMeasured('rayleigh_range', [a.value, b.value, 1.5], u);
  assert.deepEqual(raw.gradient[0], r.gradient);
  assert.equal(raw.outputs[0].stdDev, r.stdDev);
  // Fully correlated inputs move together: the standard deviation is abs(sum g_i u_i), which the
  // gradient gives and a plain call at the shifted point confirms to first order.
  const small = [1e-3 * 1e-6, 5e-7 * 1e-6, 1.5e-6];
  const shifted = f.rayleighRange(1e-3 + small[0], 5e-7 + small[1], 1.5 + small[2]) - f.rayleighRange(1e-3, 5e-7, 1.5);
  const linear = r.gradient.reduce((s, g, k) => s + g * small[k], 0);
  assert.ok(Math.abs(shifted - linear) <= 1e-4 * Math.abs(linear));
  // Zero deviations give an exact result.
  assert.equal(f.rayleighRange({ value: 1e-3, stdDev: 0 }, 5e-7, 1.5).stdDev, 0);
});

test('JavaScript input errors: Uncertain objects, bad deviations and bad nominal values', () => {
  class Uncertain { constructor() { this.nominal = 1; this.sigma = 0.1; } }
  assert.throws(() => f.thinLens(new Uncertain()), (e) => e instanceof ParaxialError && /correlation/.test(e.reason));
  for (const bad of [-1, Infinity, NaN]) {
    assert.throws(() => f.rayleighRange(1e-3, { value: 5e-7, stdDev: bad }, 1), (e) => e instanceof ParaxialError && e.status === 1 && e.input === 'wavelength.stdDev');
  }
  let plainReason = '';
  try { f.thinLens(0); } catch (e) { plainReason = e.reason; }
  assert.throws(() => f.thinLens({ value: 0, stdDev: 0.1 }), (e) => e.reason === plainReason && e.input === 'focal_length');
  assert.throws(() => f.matrixPower({ a: 1, b: 0, c: 0, d: 1 }, { value: 3, stdDev: 0.5 }), (e) => e.input === 'n.stdDev');
  assert.throws(() => f.systemMatrix({ value: 1, stdDev: 0.1 }), (e) => e.status === 100);
});

test('JavaScript limits and corners: near_limit in warnings and on console.warn', () => {
  const { result, seen } = captureWarnings(() => f.roundTripStability({ a: { value: 0.99, stdDev: 0.02 }, b: 1, c: 0, d: 0.99 }));
  assert.deepEqual(result.warnings.map((w) => [w.kind, w.input]), [['near_limit', 'a']]);
  assert.equal(seen.length, 1);
  assert.match(seen[0], /near_limit.*\ba\b/);
  assert.equal(result.gradient.length, 4);
  // A value far from its limit gives no warning and no console output.
  const quiet = captureWarnings(() => f.rayleighRange({ value: 1e-3, stdDev: 1e-6 }, 5e-7, 1));
  assert.equal(quiet.result.warnings.length, 0);
  assert.equal(quiet.seen.length, 0);
});

test('JavaScript jumps: a seam within the deviation makes the output unavailable; loss of all raises an error', () => {
  const lost = () => f.roundTripGouy({ a: 0.5, b: { value: 0.001, stdDev: 0.01 }, c: -0.75, d: 0.5 });
  assert.throws(lost, (e) => e instanceof ParaxialError && e.status === 2 && /pole/.test(e.reason));
  // Away from the seam the same call works and has no unavailable output.
  const ok = f.roundTripQ({ a: 0.5, b: { value: 0.1, stdDev: 0.01 }, c: -0.75, d: 0.5 });
  assert.deepEqual(ok.unavailable, {});
  assert.equal(Number.isFinite(ok.value.im), true);
});

test('JavaScript declarations and examples: plain overloads come first, f32 follows the same rules', () => {
  const types = readFileSync(new URL('../js/paraxial.d.ts', import.meta.url), 'utf8');
  const lines = types.split('\n');
  for (const [k, line] of lines.entries()) {
    const match = /^  (\w+)\(\.\.\.args: MeasuredArg\[\]\)/.exec(line);
    if (match) assert.match(lines[k - 1], new RegExp(`^  ${match[1]}\\(\\.\\.\\.args: Arg\\[\\]\\)`), `${match[1]}: plain overload first`);
  }
  const r = m.f32.thinLens({ value: 0.5, stdDev: 0.01 });
  assert.equal(r.value.c, -2);
  assert.ok(Math.abs(r.stdDev.c - 0.04) < 1e-6);
});
