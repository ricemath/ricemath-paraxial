// Run from the repository root with the path to the built WebAssembly module.
import { readFileSync } from 'node:fs';
import { load, ParaxialError } from './paraxial.js';

const m = await load(readFileSync(process.argv[2]));
// Use metres for every length and wavelength; curvatures are inverse metres.
const lens = m.f64.thinLens(0.5);
console.log('systemMatrix:', JSON.stringify(m.f64.systemMatrix([lens, m.f64.propagation(0.5)])));
console.log('rayleighRange (f32):', m.f32.rayleighRange(0.001, 633e-9, 1));
console.log('transformQ:', JSON.stringify(m.f64.transformQ(lens, { re: 0, im: 1 })));
console.log('cavityWaist:', JSON.stringify(m.f64.cavityWaist(0.5, 1, 1, 633e-9)));
console.log('thinLensImage:', JSON.stringify(m.f64.thinLensImage(0.5, 1.5)));
try {
  m.f64.thinLens(0);
  throw new Error('expected thinLens to reject zero focal length');
} catch (e) {
  if (!(e instanceof ParaxialError)) throw e;
  console.log('thinLens error:', e.status, e.code, e.input, e.reason);
}
