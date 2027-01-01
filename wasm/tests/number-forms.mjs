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
  assert.deepEqual(m.f64.gParameterRatio(1n, -(1n << 63n)), { num: (1n << 63n) + 1n, den: 1n });
  assert.deepEqual(m.f64.gParameterRatio((1n << 63n) - 1n, 0n), { num: 1n, den: 1n });
  assert.deepEqual(m.f64.propagationRatio(9007199254740994n), m.f64.propagation(9007199254740994));
  assert.deepEqual(m.f64.propagationRatio({ num: 9007199254740993n, den: 2n }), m.f64.propagation(4503599627370496));
  assert.throws(() => m.f64.gParameterRatio(1n), ParaxialError);
  assert.throws(() => m.f64.curvedMirrorF32(3e38), ParaxialError);
});

const page = readFileSync(new URL('../js/README.md', import.meta.url), 'utf8');
const list = readFileSync(new URL('../../docs/number-forms.tsv', import.meta.url), 'utf8').trimEnd().split('\n');
const columns = list.shift().split('\t');
const rows = list.map((line) => Object.fromEntries(line.split('\t').map((value, i) => [columns[i], value])));
const memberOf = (name) => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const { examples } = await import('./number-forms-generated.mjs');
const generated = new Map(examples(m).map(([name, plain, ratio, exact]) => [name, { plain, ratio, exact }]));
const nativeText = readFileSync(process.env.RICEMATH_PARAXIAL_RESULTS ?? 'target/wasm/fixture_results.tsv', 'utf8');
const sample = new Map();
const view = new DataView(new ArrayBuffer(8));
function decode(hex) {
  view.setBigUint64(0, BigInt(`0x${hex}`));
  return view.getFloat64(0);
}
for (const line of nativeText.split('\n')) {
  const [tag, type, id, , args, , status] = line.split('\t');
  if (tag !== 'R' || type !== 'f64' || status !== '0' || args === '-') continue;
  const name = m.functionNames[Number(id)];
  if (!sample.has(name)) sample.set(name, args.split(';').map(decode));
}
function fields(value) { return typeof value === 'number' ? [value] : Object.values(value); }
function transport(name, args) {
  if (name !== 'system_seidel') return args;
  const [nc, nn, ng] = args.slice(1, 4);
  return [args.slice(4, 4 + nc), args.slice(4 + nc, 4 + nc + nn), args.slice(4 + nc + nn, 4 + nc + nn + ng), ...args.slice(-4)];
}

for (const row of rows) {
  const name = row.function;
  const member = memberOf(name);
  test(`Given ${name} forms, when coverage runs, then bindings or technical exclusions exist`, () => {
    if (!m.functionNames.includes(name)) {
      assert.ok(page.includes(`\`${name}\``), name);
      return;
    }
    const example = generated.get(name);
    const plain = example?.plain ?? transport(name, sample.get(name));
    assert.ok(plain, `${name}: example or native fixture`);
    for (const api of [m.f64, m.f32]) {
      assert.equal(typeof api[`${member}F32`], row.f32 === '-' ? 'undefined' : 'function');
      if (row.f32 !== '-') assert.deepEqual(api[`${member}F32`](...plain), m.f32[member](...plain));
      if (typeof api[`${member}Ratio`] !== 'function') {
        assert.ok(page.includes(`\`${name}Ratio\``), `${name}: exclusion reason`);
        assert.ok(page.includes('input') || page.includes('binding'));
        continue;
      }
      assert.notEqual(row.ratio, '-');
      assert.ok(example, `${name}: shared table example`);
      const got = api[`${member}Ratio`](...example.ratio);
      if (example.exact !== null) assert.deepEqual(got, example.exact);
      else assert.deepEqual(got, m.f64[member](...example.plain));
      // Every scalar can be supplied as a mixed bigint/ratio argument.
      const mixed = example.ratio.map((v) => v && typeof v === 'object' && 'num' in v && v.den === 1n ? v.num : v);
      assert.deepEqual(api[`${member}I64`](...mixed), got);
      const index = example.ratio.findIndex((v) => v && typeof v === 'object' && 'num' in v);
      const zero = [...example.ratio]; zero[index] = { num: 1n, den: 0n };
      assert.throws(() => api[`${member}Ratio`](...zero), ParaxialError);
      if (row.ratio === 'rounded') {
        const big = [...example.ratio]; big[index] = 9007199254740993n;
        assert.throws(() => api[`${member}Ratio`](...big), ParaxialError);
      }
    }
    assert.ok(fields(m.f64[member](...plain)).length > 0);
  });
}
