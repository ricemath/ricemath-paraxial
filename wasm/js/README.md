# @ricemath/paraxial

JavaScript wrapper of the ricemath-paraxial WebAssembly module: paraxial optics (ray transfer matrices,
Gaussian beams, cavities, cardinal points, Seidel sums). The package holds the module (`paraxial.wasm`);
the wrapper computes nothing, every number comes from the module. Node 22 or later, or a browser.

## Install

```sh
npm install @ricemath/paraxial
```

## Example (Node)

```js
import { load, ParaxialError } from '@ricemath/paraxial';

// load() with no argument loads the paraxial.wasm file of the package.
const m = await load();
// Metres for every length and wavelength; curvatures are inverse metres.
const lens = m.f64.thinLens(0.5);
console.log(m.f64.systemMatrix([lens, m.f64.propagation(0.5)]));
try { m.f64.thinLens(0); } catch (e) { if (e instanceof ParaxialError) console.log(e.code); }
```

`load(bytes)` with the bytes of a module (or a compiled `WebAssembly.Module`) also works.

## Documentation

All functions, argument names, result shapes and error codes:
[docs/wasm.md](https://github.com/ricemath/ricemath-paraxial-rust/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
