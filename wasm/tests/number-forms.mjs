// Given the shared form list, each supported binding must exist and preserve its number type.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { load, ParaxialError } from '../js/paraxial.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_paraxial_wasm.wasm'));
test('Given suffix forms, when called, then precision and exact integers are preserved', () => {
  assert.deepEqual(m.f64.propagationF32(0.1), m.f32.propagation(Math.fround(0.1)));
  assert.deepEqual(m.f64.gParameterRatio(9007199254740993n, 1n), { num: -9007199254740992n, den: 1n });
  assert.throws(() => m.f64.propagationRatio(9007199254740993n), ParaxialError);
  assert.throws(() => m.f64.gParameterRatio({ num: 1n, den: 0n }, 1n), ParaxialError);
  assert.throws(() => m.f64.propagationF32(1e39), ParaxialError);
});

test('Given invalid ratio inputs, when called, then the wrapper rejects loss and range errors', () => {
  for (const value of [1n << 63n, -(1n << 63n) - 1n, 1, { num: 1, den: 2n }, { num: 1n, den: 1n << 63n }]) {
    assert.throws(() => m.f64.gParameterRatio(value, 1n), ParaxialError);
  }
  assert.throws(() => m.f64.propagationRatio({ num: 9007199254740993n, den: 1n }), ParaxialError);
  assert.deepEqual(m.f64.gParameterRatio(1n, { num: 1n, den: -2n }), { num: 3n, den: 2n });
  assert.deepEqual(m.f64.gParameterRatio(-(1n << 63n), 0n), { num: 1n, den: 1n });
  assert.deepEqual(m.f64.gParameterRatio((1n << 63n) - 1n, 0n), { num: 1n, den: 1n });
  assert.deepEqual(m.f64.propagationRatio(9007199254740994n), m.f64.propagation(9007199254740994));
  assert.deepEqual(m.f64.propagationRatio({ num: 9007199254740993n, den: 2n }), m.f64.propagation(4503599627370496));
  assert.throws(() => m.f64.gParameterRatio(1n), ParaxialError);
  assert.throws(() => m.f64.curvedMirrorF32(3e38), ParaxialError);
});
