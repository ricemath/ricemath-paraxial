// Replay the mode reference file tests/data/modes.tsv (read in place) through the JavaScript API.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { load, ParaxialError, STATUS } from '../js/paraxial.js';

const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/ricemath_paraxial_wasm.wasm'));
const api = m.f64;
const eps = 2 ** -52;
let rows = 0;
for (const line of readFileSync('tests/data/modes.tsv', 'utf8').split('\n')) {
  if (line === '' || line.startsWith('#')) continue;
  const [name, text, re, im, , , scale] = line.split('\t');
  const a = text.split(';').map(Number);
  const member = name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
  const got = api[member](...a);
  const [yr, yi] = typeof got === 'number' ? [got, 0] : [got.re, got.im];
  const err = Math.max(Math.abs(yr - Number(re)), Math.abs(yi - Number(im))) / (eps * Number(scale));
  assert.ok(err <= 256, `${line}: ${err} eps*scale`);
  rows += 1;
}
assert.equal(rows, 164 + 160);

// One invalid input per function family: the error names the input and no exception crosses the call.
const refuse = (f, input) => assert.throws(f, (e) => e instanceof ParaxialError && e.code === 'invalid_input' && e.input === input);
refuse(() => api.hermiteGaussAmplitude(10001, 0, 0, 0, 0, 1e-3, 1e-6, 1), 'l');
refuse(() => api.laguerreGaussIntensity(0, 0, -1, 0, 0, 1e-3, 1e-6, 1), 'r');
refuse(() => api.ellipticalGaussAmplitude(0, 0, 0, 0, 1e-3, 0, 0, 1e-6, 1), 'waist_x');
// An order that is not whole is a refused call.
assert.throws(() => api.hermiteGaussIntensity(0.5, 0, 0, 0, 0, 1e-3, 1e-6, 1), (e) => e instanceof ParaxialError && e.status === STATUS.BAD_CALL);
console.log(`modes replay: ${rows} rows`);
