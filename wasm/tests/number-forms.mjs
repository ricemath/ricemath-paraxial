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
