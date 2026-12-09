# @ricemath/paraxial

This package calculates paraxial optics: ray transfer matrices, Gaussian beams, cavities, cardinal points and Seidel sums.
Every number comes from the packaged `paraxial.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/paraxial
```

Use Node 22 or later. The package is an ES module only. It has no `require` entry.

## Example (Node)

```js
import { load, ParaxialError } from '@ricemath/paraxial';

// load() with no argument loads the paraxial.wasm file of the package.
const m = await load();
const lens = m.f64.thinLens(0.5);
console.log(JSON.stringify(lens)); // {"a":1,"b":0,"c":-2,"d":1}
console.log(JSON.stringify(m.f64.systemMatrix([lens, m.f64.propagation(0.5)]))); // {"a":0,"b":0.5,"c":-2,"d":1}
try { m.f64.thinLens(0); } catch (e) { if (e instanceof ParaxialError) console.log(e.code, e.input); } // invalid_input focal_length
```

## Example (browser)

`load()` with no argument fetches `paraxial.wasm` from the folder of `paraxial.js`.
Keep the two files together.
When a bundler moves the file, fetch the bytes yourself and pass them to `load`.
`load` also accepts a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/paraxial';

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl: where your bundler puts paraxial.wasm
const m = await load(bytes);
// Or: const m = await load(await WebAssembly.compileStreaming(fetch(wasmUrl)));
```

## Functions

Use the `f64` or `f32` member of the loaded module. Each has one camelCase member for each function.
Each also has `call(name, args)`, which calls a function by its name.

| Group | Members |
| --- | --- |
| Matrices | `propagation`, `thinLens`, `curvedMirror`, `curvedInterface`, `compose`, `systemMatrix`, `thickLensMatrix`, `matrixFromCardinal`, `matrixPower`, `grinMedium`, `determinant` |
| Rays | `traceRay`, `realRefract`, `realTransfer` |
| Gaussian beams | `rayleighRange`, `beamRadius`, `wavefrontCurvature`, `gouyPhase`, `divergenceHalfAngle`, `waistFromBeam`, `transformQ`, `waistAfterSystem`, `modeOverlap`, `modeMatchingDistances`, `rayleighRangeM2`, `divergenceHalfAngleM2`, `gouyPhaseHermiteGauss`, `gouyPhaseLaguerreGauss` |
| Cavities | `gParameter`, `cavityWaist`, `gouyPhaseOnePass`, `mirrorSpotRadii`, `roundTripStability`, `roundTripQ`, `roundTripGouy` |
| Lenses and imaging | `thickLensFocalLength`, `thinLensImage`, `systemImage`, `cardinalPoints` |
| Seidel sums | `surfaceSeidel`, `systemSeidel`, `stopShiftSeidel`, `thinLensSeidel`, `bestFormShape` |
| Colour | `abbeNumber`, `partialDispersion`, `axialColour`, `achromatPowers`, `secondarySpectrum` |

## Errors

A core input error throws `ParaxialError`. It extends `Error` and has `status`, `code`, `input` and `reason`.
`input` names the detail field. `code` is the name of the status:

| Status | Code |
| --- | --- |
| 0 | `OK` |
| 1 | `INVALID_INPUT` |
| 2 | `NO_VALUE` |
| 3 | `NULL_POINTER` |
| 4 | `PANIC` |
| 100 | `BAD_CALL` |

The frozen `STATUS` object holds these numbers. An unknown function name or a wrong argument count gives status 100.
A panic in the module traps as a `WebAssembly.RuntimeError`.

## Numbers and accuracy

Use metres for every length and wavelength. Curvatures are inverse metres.
`f64` computes in binary64. `f32` rounds the inputs to f32, computes in f32 and widens the results to JavaScript numbers.
The module uses `libm` for transcendental functions, so the result bits are the same on every platform.
The tests compare every result bit with the native build.
A result with one value is a number. A result with two unnamed values is a frozen array. Other results are frozen objects.

## Documentation

All functions, argument names, result shapes and error codes:
https://github.com/ricemath/ricemath-paraxial/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
