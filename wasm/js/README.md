# @ricemath/paraxial, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This package runs the library as WebAssembly. It works in Node and in the browser, and it has TypeScript types.
Every number comes from the packaged `paraxial.wasm` file. The JavaScript wrapper computes nothing.

<!-- user-page -->

## Install

```sh
npm install @ricemath/paraxial
```

- Versions: Node 22 or later, or a browser that runs ES modules and WebAssembly.
- Platforms: any. The result bits are the same on every platform.
- The package is an ES module only. It has no `require` entry.
- Import line: `import { load, ParaxialError } from '@ricemath/paraxial';`
- The types are in `paraxial.d.ts`. TypeScript finds them by itself.

## Quick start

### Node

This program gets two results. Run it as an `.mjs` file.

```js
import { load, ParaxialError } from '@ricemath/paraxial';

// load() with no argument loads the paraxial.wasm file of the package.
const m = await load();
const lens = m.f64.thinLens(0.5);
console.log(JSON.stringify(lens)); // {"a":1,"b":0,"c":-2,"d":1}
console.log(JSON.stringify(m.f64.systemMatrix([lens, m.f64.propagation(0.5)]))); // {"a":0,"b":0.5,"c":-2,"d":1}
```

### Browser

`load()` with no argument fetches `paraxial.wasm` from the folder of `paraxial.js`. Keep the two files together.
When a bundler moves the file, fetch the bytes yourself and pass them to `load`.
`load` also accepts a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/paraxial';

const bytes = await (await fetch(wasmUrl)).arrayBuffer(); // wasmUrl: where your bundler puts paraxial.wasm
const m = await load(bytes);
// Or: const m = await load(await WebAssembly.compileStreaming(fetch(wasmUrl)));
```

### An error

```js
import { load, ParaxialError } from '@ricemath/paraxial';

const m = await load();
try { m.f64.thinLens(0); } catch (e) { if (e instanceof ParaxialError) console.log(e.code, e.input); } // INVALID_INPUT focal_length
```

## Words to know

- **Paraxial:** describes light rays that stay close to the main line of the system and make only small angles with it.
- **Optical axis:** the straight line through the centre of the lenses and mirrors.
- **Ray:** one line of light. Here it has a height above the axis and a slope.
- **Slope:** the angle of a ray to the axis, in radians. For small angles it is nearly the same as the angle itself.
- **Radian:** a unit of angle. A half turn is about 3.14159 radians.
- **Ray matrix (ABCD matrix):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **Focal length:** the distance from a lens to the point where parallel light meets.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **Refractive index:** a number that tells how much a material slows light. Vacuum has index 1.
- **Wavelength:** the distance between two crests of a light wave. This library uses the wavelength in vacuum.
- **Gaussian beam:** a laser beam whose brightness is highest in the middle and falls off smoothly to the sides.
- **Waist:** the narrowest place of a beam.
- **Beam radius:** the distance from the beam centre to where the brightness falls to 1/e^2 (about 13.5 percent) of its centre value.
- **Rayleigh range:** the distance from the waist over which the beam area doubles.
- **Divergence:** the angle at which a beam spreads out far from its waist.
- **Wavefront curvature:** how much the surface of equal phase of the beam bends at one place.
- **Gouy phase:** an extra phase shift that a beam gets when it passes through its waist.
- **q parameter:** one complex number that holds both the position and the size of a beam.
- **M squared (M2):** a number, 1 or more, that tells how far a real beam is from an ideal Gaussian beam.
- **Cavity:** a space between two mirrors that traps light.
- **Stable cavity:** a cavity that holds a steady beam. The g parameters tell if it is stable.
- **Principal points and nodal points:** special places on the axis that let you treat a thick system as a thin lens.
- **Abbe number:** a number that tells how much the index of a glass changes with colour.
- **Seidel sums:** five numbers that tell how large the main image errors (aberrations) of an optical surface are.
- **Aberration:** an error that makes an image blurred or bent.

## Functions

Use the `f64` or `f32` member of the loaded module. Each has one camelCase member for each function.
Each also has `call(name, args)`, which calls a function by its snake_case name and gives a list of numbers.
Give each argument as a number, a list of numbers, or an object. The wrapper flattens an object into the argument list.
A single object with the argument names as keys also works.
Use metres for every length and wavelength. Curvatures are inverse metres. Angles are in radians.

| Group | Functions |
| --- | --- |
| Ray matrices | [`propagation`](#propagation), [`thinLens`](#thinlens), [`curvedMirror`](#curvedmirror), [`curvedInterface`](#curvedinterface), [`compose`](#compose), [`grinMedium`](#grinmedium), [`matrixPower`](#matrixpower), [`systemMatrix`](#systemmatrix), [`traceRay`](#traceray), [`realRefract`](#realrefract), [`realTransfer`](#realtransfer), [`determinant`](#determinant) |
| Gaussian beams | [`rayleighRange`](#rayleighrange), [`beamRadius`](#beamradius), [`wavefrontCurvature`](#wavefrontcurvature), [`gouyPhase`](#gouyphase), [`divergenceHalfAngle`](#divergencehalfangle), [`waistFromBeam`](#waistfrombeam), [`rayleighRangeM2`](#rayleighrangem2), [`divergenceHalfAngleM2`](#divergencehalfanglem2), [`gouyPhaseHermiteGauss`](#gouyphasehermitegauss), [`gouyPhaseLaguerreGauss`](#gouyphaselaguerregauss) |
| Beams through systems | [`transformQ`](#transformq), [`waistAfterSystem`](#waistaftersystem), [`modeOverlap`](#modeoverlap), [`modeMatchingDistances`](#modematchingdistances) |
| Cavities | [`gParameter`](#gparameter), [`cavityWaist`](#cavitywaist), [`mirrorSpotRadii`](#mirrorspotradii), [`gouyPhaseOnePass`](#gouyphaseonepass), [`roundTripStability`](#roundtripstability), [`roundTripQ`](#roundtripq), [`roundTripGouy`](#roundtripgouy) |
| Lenses | [`thickLensMatrix`](#thicklensmatrix), [`thickLensFocalLength`](#thicklensfocallength), [`thinLensImage`](#thinlensimage), [`abbeNumber`](#abbenumber), [`partialDispersion`](#partialdispersion), [`axialColour`](#axialcolour), [`achromatPowers`](#achromatpowers), [`secondarySpectrum`](#secondaryspectrum) |
| Focal, principal and nodal points | [`cardinalPoints`](#cardinalpoints), [`systemImage`](#systemimage), [`matrixFromCardinal`](#matrixfromcardinal) |
| Seidel aberrations | [`surfaceSeidel`](#surfaceseidel), [`systemSeidel`](#systemseidel), [`stopShiftSeidel`](#stopshiftseidel), [`thinLensSeidel`](#thinlensseidel), [`bestFormShape`](#bestformshape) |

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `m.f64.propagation(distance)`. For single precision use `m.f32.propagation` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | `number` | your length unit (use metres) | Length of the gap | Any finite number. A negative number moves the ray backward. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: `distance` is NaN (not a number) or infinite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.propagation(0.5)));
```

Printed result:

```text
{"a":1,"b":0.5,"c":0,"d":1}
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### `thinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `m.f64.thinLens(focalLength)`. For single precision use `m.f32.thinLens` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focalLength` | `number` | your length unit (use metres) | Focal length | Any finite number except 0. A negative number is a diverging lens. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: `focal_length` is 0, NaN or infinite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLens(0.5)));
```

Printed result:

```text
{"a":1,"b":0,"c":-2,"d":1}
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `curvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `m.f64.curvedMirror(curvature)`. For single precision use `m.f32.curvedMirror` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1 per your length unit (1/m) | One divided by the mirror radius | Any finite number. 0 is a flat mirror. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: `curvature` is NaN or infinite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.curvedMirror(0.4)));
```

Printed result:

```text
{"a":1,"b":0,"c":-0.8,"d":1}
```

**Method:** The slope changes by minus two times the curvature times the height.

### `curvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `m.f64.curvedInterface(curvature, indexBefore, indexAfter)`. For single precision use `m.f32.curvedInterface` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1 per your length unit (1/m) | One divided by the radius | Any finite number. 0 is flat. |
| `indexBefore` | `number` | none | Refractive index in front of the surface, above 0. | - |
| `indexAfter` | `number` | none | Refractive index behind the surface, above 0. | - |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: `curvature` is not finite, or an index is not finite or is not above 0. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.curvedInterface(2, 1, 1.5)));
```

Printed result:

```text
{"a":1,"b":0,"c":-0.6666666666666666,"d":0.6666666666666666}
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `m.f64.compose(second, first)`. For single precision use `m.f32.compose` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `second` | `Matrix` | - | The matrix of the part that light meets second. | - |
| `first` | `Matrix` | - | The matrix of the part that light meets first | All elements are finite. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an element is not finite, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.compose(m.f64.thinLens(0.5), m.f64.propagation(0.2))));
```

Printed result:

```text
{"a":1,"b":0.2,"c":-2,"d":0.6}
```

**Method:** The two matrices are multiplied, with `second` on the left.

### `grinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `m.f64.grinMedium(length, gradient)`. For single precision use `m.f32.grinMedium` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | your length unit (use metres) | Length of the rod | Finite. |
| `gradient` | `number` | 1 per your length unit (1/m) | Strength of the index change | Finite. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an input is not finite, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.grinMedium(0.1, 4)));
```

Printed result:

```text
{"a":0.9210609940028851,"b":0.09735458557716263,"c":-1.557673369234602,"d":0.9210609940028851}
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `matrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:** `m.f64.matrixPower(m, n)`. For single precision use `m.f32.matrixPower` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The matrix of one pass, with finite elements. | - |
| `n` | `number` | - | The number of passes, a whole number of 0 or more. | - |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an element of `m` is not finite, or a product is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.matrixPower(m.f64.propagation(0.1), 3)));
```

Printed result:

```text
{"a":1,"b":0.30000000000000004,"c":0,"d":1}
```

**Method:** The matrix is multiplied by itself `n` times.

### `systemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `m.f64.systemMatrix(elements)`. For single precision use `m.f32.systemMatrix` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `elements` | `Matrix[]` | - | A list of matrices in the order that the light meets them | Each element is finite. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an element is not finite, or a product is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemMatrix([m.f64.thinLens(0.5), m.f64.propagation(0.5)])));
```

Printed result:

```text
{"a":0,"b":0.5,"c":-2,"d":1}
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### `traceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `m.f64.traceRay(m, ray)`. For single precision use `m.f32.traceRay` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The system matrix, with finite elements. | - |
| `ray` | `Ray` | radians | The start height, in your length unit, and the start slope | Both are finite. |

**Result:** `Ray`. A ray with the new height and slope. Fields: height (in your length unit), slope (in radians).

**Errors:** throws `ParaxialError` when: the matrix or the ray is not finite, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.traceRay(m.f64.thinLens(0.5), { height: 0.01, slope: 0 })));
```

Printed result:

```text
{"height":0.01,"slope":-0.02}
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### `realRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `m.f64.realRefract(curvature, indexBefore, indexAfter, ray)`. For single precision use `m.f32.realRefract` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1 per your length unit (1/m) | One divided by the radius | Finite. |
| `indexBefore` | `number` | none | Index before the surface, above 0. | - |
| `indexAfter` | `number` | none | Index after the surface, above 0. | - |
| `ray` | `Ray` | - | The height and the tangent of the slope angle | Both are finite. |

**Result:** `Ray`. A ray after the surface. Fields: height (in your length unit), slope (in radians).

**Errors:** throws `ParaxialError` when: an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.realRefract(2, 1, 1.5, { height: 0.01, slope: 0.05 })));
```

Printed result:

```text
{"height":0.010002340548172782,"slope":0.02662027273817817}
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### `realTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `m.f64.realTransfer(distance, ray)`. For single precision use `m.f32.realTransfer` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | `number` | your length unit (use metres) | Length of the gap | Finite. |
| `ray` | `Ray` | - | The height and the tangent of the slope angle | Both are finite. |

**Result:** `Ray`. A ray at the end of the gap. Fields: height (in your length unit), slope (in radians).

**Errors:** throws `ParaxialError` when: an input is not finite, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.realTransfer(0.5, { height: 0.01, slope: 0.05 })));
```

Printed result:

```text
{"height":0.035,"slope":0.05}
```

**Method:** The height grows by the tangent of the slope times the distance.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `m.f64.determinant(m)`. For single precision use `m.f32.determinant` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | A matrix with finite elements. | - |

**Result:** `number`. One number.

**Errors:** throws `ParaxialError` when: an element is not finite, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.determinant(m.f64.thinLens(0.5))));
```

Printed result:

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### `rayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `m.f64.rayleighRange(waistRadius, wavelength, index)`. For single precision use `m.f32.rayleighRange` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistRadius` | `number` | your length unit (use metres) | Radius of the waist | Finite and above 0. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Finite and above 0. |
| `index` | `number` | none | Refractive index of the medium | Finite and above 0. |

**Result:** `number`. The Rayleigh range, in your length unit.

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0, or the result is too large for the number type. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.rayleighRange(0.001, 633e-9, 1)));
```

Printed result:

```text
4.963021569652122
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `beamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `m.f64.beamRadius(waistRadius, rayleighRange, z)`. For single precision use `m.f32.beamRadius` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistRadius` | `number` | your length unit (use metres) | Radius at the waist | Finite and above 0. |
| `rayleighRange` | `number` | same as the first length | The Rayleigh range | Finite and above 0. |
| `z` | `number` | same as the first length | Distance from the waist | Finite. Positive is after the waist. |

**Result:** `number`. The beam radius at `z`, in your length unit.

**Errors:** throws `ParaxialError` when: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.beamRadius(0.001, 5, 2)));
```

Printed result:

```text
0.0010770329614269009
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `wavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `m.f64.wavefrontCurvature(rayleighRange, z)`. For single precision use `m.f32.wavefrontCurvature` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleighRange` | `number` | your length unit (use metres) | The Rayleigh range | Finite and above 0. |
| `z` | `number` | same as the first length | Distance from the waist | Finite. |

**Result:** `number`. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:** throws `ParaxialError` when: `rayleigh_range` is not finite or not above 0, or `z` is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.wavefrontCurvature(5, 2)));
```

Printed result:

```text
0.06896551724137931
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `gouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `m.f64.gouyPhase(rayleighRange, z)`. For single precision use `m.f32.gouyPhase` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleighRange` | `number` | your length unit (use metres) | The Rayleigh range | Finite and above 0. |
| `z` | `number` | same as the first length | Distance from the waist | Finite. |

**Result:** `number`. The phase, in radians.

**Errors:** throws `ParaxialError` when: `rayleigh_range` is not finite or not above 0, or `z` is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhase(5, 2)));
```

Printed result:

```text
0.3805063771123649
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### `divergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `m.f64.divergenceHalfAngle(waistRadius, wavelength, index)`. For single precision use `m.f32.divergenceHalfAngle` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistRadius` | `number` | your length unit (use metres) | Radius of the waist | Finite and above 0. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Finite and above 0. |
| `index` | `number` | none | Refractive index | Finite and above 0. |

**Result:** `number`. The half angle, in radians.

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.divergenceHalfAngle(0.001, 633e-9, 1)));
```

Printed result:

```text
0.0002014901579543395
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### `waistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `m.f64.waistFromBeam(beamRadius, curvature, wavelength, index)`. For single precision use `m.f32.waistFromBeam` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beamRadius` | `number` | your length unit (use metres) | Radius at the measured place | Finite and above 0. |
| `curvature` | `number` | 1 per your length unit (1/m) | Wave front curvature there | Finite. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Finite and above 0. |
| `index` | `number` | none | Refractive index | Finite and above 0. |

**Result:** `Waist`. A waist: its radius and its distance from the measured place. Fields: radius (beam radius at the waist, your length unit), position (distance from the measured place, your length unit).

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0 where it must be, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.waistFromBeam(0.002, 0.5, 633e-9, 1)));
```

Printed result:

```text
{"radius":0.0002004753569737918,"position":-1.9799048156231152}
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `rayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `m.f64.rayleighRangeM2(waistRadius, wavelength, index, m2)`. For single precision use `m.f32.rayleighRangeM2` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistRadius` | `number` | your length unit (use metres) | Radius of the waist | Finite and above 0. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Finite and above 0. |
| `index` | `number` | none | Refractive index | Finite and above 0. |
| `m2` | `number` | - | The M squared value | Finite and at least 1. |

**Result:** `number`. The Rayleigh range, in your length unit.

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0, or `m2` is below 1. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.rayleighRangeM2(0.001, 633e-9, 1, 1.5)));
```

Printed result:

```text
3.308681046434748
```

**Method:** The ideal Rayleigh range divided by `m2`.

### `divergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `m.f64.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)`. For single precision use `m.f32.divergenceHalfAngleM2` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistRadius` | `number` | your length unit (use metres) | Radius of the waist | Finite and above 0. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Finite and above 0. |
| `index` | `number` | none | Refractive index | Finite and above 0. |
| `m2` | `number` | - | The M squared value | Finite and at least 1. |

**Result:** `number`. The half angle, in radians.

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0, or `m2` is below 1. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.divergenceHalfAngleM2(0.001, 633e-9, 1, 1.5)));
```

Printed result:

```text
0.0003022352369315092
```

**Method:** The ideal half angle times `m2`.

### `gouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `m.f64.gouyPhaseHermiteGauss(rayleighRange, z, m, n)`. For single precision use `m.f32.gouyPhaseHermiteGauss` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleighRange` | `number` | your length unit (use metres) | The Rayleigh range | Finite and above 0. |
| `z` | `number` | same as the first length | Distance from the waist | Finite. |
| `m` | `Matrix` | - | Mode number across, a whole number of 0 or more. | - |
| `n` | `number` | - | Mode number up and down, a whole number of 0 or more. | - |

**Result:** `number`. The phase, in radians.

**Errors:** throws `ParaxialError` when: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseHermiteGauss(5, 2, 1, 2)));
```

Printed result:

```text
1.5220255084494596
```

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### `gouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `m.f64.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)`. For single precision use `m.f32.gouyPhaseLaguerreGauss` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleighRange` | `number` | your length unit (use metres) | The Rayleigh range | Finite and above 0. |
| `z` | `number` | same as the first length | Distance from the waist | Finite. |
| `p` | `number` | - | Ring number, a whole number of 0 or more. | - |
| `l` | `number` | - | Twist number, any whole number. | - |

**Result:** `number`. The phase, in radians.

**Errors:** throws `ParaxialError` when: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseLaguerreGauss(5, 2, 1, -1)));
```

Printed result:

```text
1.5220255084494596
```

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### `transformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `m.f64.transformQ(m, q)`. For single precision use `m.f32.transformQ` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The system matrix | All elements are finite. |
| `q` | `Complex` | - | The q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. |

**Result:** `Complex`. The q parameter after the system. Fields: re (real part), im (imaginary part).

**Errors:** throws `ParaxialError` when: an element of `m` or a part of `q` is not finite, or the result has no finite value. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.transformQ(m.f64.thinLens(0.5), { re: 0, im: 1 })));
```

Printed result:

```text
{"re":-0.4,"im":0.2}
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `waistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `m.f64.waistAfterSystem(m, waist, wavelength, indexIn, indexOut)`. For single precision use `m.f32.waistAfterSystem` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The system matrix | All elements are finite. |
| `waist` | `Waist` | - | The waist before the system: its radius and its position. | - |
| `wavelength` | `number` | your length unit (use metres) | Vacuum wavelength | Finite and above 0. |
| `indexIn` | `number` | none | Index before the system, above 0. | - |
| `indexOut` | `number` | none | Index after the system, above 0. | - |

**Result:** `Waist`. The new waist: its radius and its position. Fields: radius (beam radius at the waist, your length unit), position (distance from the measured place, your length unit).

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0 where it must be, or the result has no finite value. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.waistAfterSystem(m.f64.thinLens(0.5), { radius: 0.001, position: 0.3 }, 633e-9, 1, 1)));
```

Printed result:

```text
{"radius":0.00009946121955578284,"position":0.49208597264358106}
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `modeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `m.f64.modeOverlap(q1, q2)`. For single precision use `m.f32.modeOverlap` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q1` | `Complex` | - | The q parameter of the first beam. | - |
| `q2` | `Complex` | - | The q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

**Result:** `number`. A number from 0 to 1. A value of 1 means a perfect fit.

**Errors:** throws `ParaxialError` when: `q1` or `q2` is not valid, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.modeOverlap({ re: 0, im: 1 }, { re: 0.1, im: 1.2 })));
```

Printed result:

```text
0.9896907216494845
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### `modeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `m.f64.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)`. For single precision use `m.f32.modeMatchingDistances` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waistIn` | `number` | your length unit (use metres) | Radius of the first waist | Above 0. |
| `waistOut` | `number` | same as the first length | Radius of the wanted waist | Above 0. |
| `focalLength` | `number` | same as the first length | Focal length of the lens | Above 0. |
| `wavelength` | `number` | same as the first length | Vacuum wavelength | Above 0. |
| `index` | `number` | none | Refractive index | Above 0. |

**Result:** `Pair`. Two distances: from the first waist to the lens, and from the lens to the new waist.

**Errors:** throws `ParaxialError` when: an input is not finite or is not above 0, or the focal length is too short for this pair of waists. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.modeMatchingDistances(0.0005, 0.001, 5, 633e-9, 1)));
```

Printed result:

```text
[7.170374634987699,13.681498539950795]
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `gParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `m.f64.gParameter(length, curvature)`. For single precision use `m.f32.gParameter` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | your length unit (use metres) | Distance between the mirrors | Finite and above 0. |
| `curvature` | `number` | 1 per your length unit (1/m) | Mirror curvature | Finite. |

**Result:** `number`. The g number.

**Errors:** throws `ParaxialError` when: `length` is not finite or not above 0, or `curvature` is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gParameter(0.5, 1)));
```

Printed result:

```text
0.5
```

**Method:** One minus the length times the curvature.

### `cavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `m.f64.cavityWaist(length, curvature1, curvature2, wavelength)`. For single precision use `m.f32.cavityWaist` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | your length unit (use metres) | Distance between the mirrors | Finite and above 0. |
| `curvature1` | `number` | 1 per your length unit (1/m) | Curvature of the first mirror | Finite. |
| `curvature2` | `number` | 1 per your length unit (1/m) | Curvature of the second mirror | Finite. |
| `wavelength` | `number` | same as the first length | Wavelength in the cavity | Finite and above 0. |

**Result:** `Waist`. A waist: its radius and its distance from the first mirror. Fields: radius (beam radius at the waist, your length unit), position (distance from the measured place, your length unit).

**Errors:** throws `ParaxialError` when: an input is not valid, or the cavity is not stable and has no steady beam. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.cavityWaist(0.5, 1, 1, 633e-9)));
```

Printed result:

```text
{"radius":0.00029537738183635283,"position":0.25}
```

**Method:** The waist comes from the g numbers of the two mirrors.

### `mirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `m.f64.mirrorSpotRadii(length, curvature1, curvature2, wavelength)`. For single precision use `m.f32.mirrorSpotRadii` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | your length unit (use metres) | Distance between the mirrors | Finite and above 0. |
| `curvature1` | `number` | 1 per your length unit (1/m) | Curvature of the first mirror | Finite. |
| `curvature2` | `number` | 1 per your length unit (1/m) | Curvature of the second mirror | Finite. |
| `wavelength` | `number` | same as the first length | Wavelength in the cavity | Finite and above 0. |

**Result:** `Pair`. Two radii: on the first mirror and on the second mirror.

**Errors:** throws `ParaxialError` when: an input is not valid, or the cavity is not stable. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.mirrorSpotRadii(0.5, 1, 1, 633e-9)));
```

Printed result:

```text
[0.00034107242183149036,0.00034107242183149036]
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `gouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `m.f64.gouyPhaseOnePass(length, curvature1, curvature2)`. For single precision use `m.f32.gouyPhaseOnePass` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | your length unit (use metres) | Distance between the mirrors | Finite and above 0. |
| `curvature1` | `number` | 1 per your length unit (1/m) | Curvature of the first mirror | Finite. |
| `curvature2` | `number` | 1 per your length unit (1/m) | Curvature of the second mirror | Finite. |

**Result:** `number`. The phase, in radians.

**Errors:** throws `ParaxialError` when: an input is not valid, or the cavity is not stable. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseOnePass(0.5, 1, 1)));
```

Printed result:

```text
1.0471975511965976
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `roundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `m.f64.roundTripStability(m)`. For single precision use `m.f32.roundTripStability` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The matrix of one full round trip | All elements are finite. |

**Result:** `number`. A number. The cavity is stable when its size is below 1.

**Errors:** throws `ParaxialError` when: an element of `m` is not finite, or the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
const trip = m.f64.systemMatrix([m.f64.propagation(0.5), m.f64.curvedMirror(1), m.f64.propagation(0.5), m.f64.curvedMirror(1)]);
console.log(JSON.stringify(m.f64.roundTripStability(trip)));
```

Printed result:

```text
-0.5
```

**Method:** Half of the sum of A and D of the round trip matrix.

### `roundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `m.f64.roundTripQ(m)`. For single precision use `m.f32.roundTripQ` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The matrix of one full round trip | All elements are finite. |

**Result:** `Complex`. The q parameter of the repeating beam, a complex number. Fields: re (real part), im (imaginary part).

**Errors:** throws `ParaxialError` when: an element of `m` is not finite, or the cavity is not stable. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
const trip = m.f64.systemMatrix([m.f64.propagation(0.5), m.f64.curvedMirror(1), m.f64.propagation(0.5), m.f64.curvedMirror(1)]);
console.log(JSON.stringify(m.f64.roundTripQ(trip)));
```

Printed result:

```text
{"re":-0.2500000000000001,"im":0.43301270189221946}
```

**Method:** The q law is set equal to q, and the result is solved for q.

### `roundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `m.f64.roundTripGouy(m)`. For single precision use `m.f32.roundTripGouy` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The matrix of one full round trip | All elements are finite. |

**Result:** `number`. The phase, in radians.

**Errors:** throws `ParaxialError` when: an element of `m` is not finite, or the cavity is not stable. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
const trip = m.f64.systemMatrix([m.f64.propagation(0.5), m.f64.curvedMirror(1), m.f64.propagation(0.5), m.f64.curvedMirror(1)]);
console.log(JSON.stringify(m.f64.roundTripGouy(trip)));
```

Printed result:

```text
2.0943951023931957
```

**Method:** The arc cosine of half of the sum of A and D.

### `thickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `m.f64.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)`. For single precision use `m.f32.thickLensMatrix` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature1` | `number` | 1 per your length unit (1/m) | Curvature of the first face | Finite. |
| `curvature2` | `number` | 1 per your length unit (1/m) | Curvature of the second face | Finite. |
| `thickness` | `number` | your length unit (use metres) | Thickness on the axis | Finite. |
| `lensIndex` | `number` | none | Index of the glass, above 0. | - |
| `mediumIndex` | `number` | none | Index around the lens, above 0. | - |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an input is not valid, or an element of the result is too large. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thickLensMatrix(10, -10, 0.005, 1.5, 1)));
```

Printed result:

```text
{"a":0.9833333333333333,"b":0.0033333333333333335,"c":-9.916666666666666,"d":0.9833333333333333}
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### `thickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `m.f64.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)`. For single precision use `m.f32.thickLensFocalLength` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature1` | `number` | 1 per your length unit (1/m) | Curvature of the first face | Finite. |
| `curvature2` | `number` | 1 per your length unit (1/m) | Curvature of the second face | Finite. |
| `thickness` | `number` | your length unit (use metres) | Thickness on the axis | Finite. |
| `lensIndex` | `number` | none | Index of the glass, above 0. | - |
| `mediumIndex` | `number` | none | Index around the lens, above 0. | - |

**Result:** `number`. The focal length, in your length unit.

**Errors:** throws `ParaxialError` when: an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thickLensFocalLength(10, -10, 0.005, 1.5, 1)));
```

Printed result:

```text
0.10084033613445378
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `thinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `m.f64.thinLensImage(focalLength, objectDistance)`. For single precision use `m.f32.thinLensImage` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focalLength` | `number` | your length unit (use metres) | Focal length | Finite and not 0. |
| `objectDistance` | `number` | same as the first length | Distance from the object to the lens | Finite. |

**Result:** `Image`. An image: its distance behind the lens and its magnification. Fields: distance (from the lens to the image, your length unit), magnification (no unit).

**Errors:** throws `ParaxialError` when: an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLensImage(0.1, 0.2)));
```

Printed result:

```text
{"distance":0.2,"magnification":-1}
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `abbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `m.f64.abbeNumber(indexD, indexF, indexC)`. For single precision use `m.f32.abbeNumber` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `indexD` | `number` | none | Index at the yellow d line | Finite and above 0. |
| `indexF` | `number` | none | Index at the blue F line | Finite and above 0. |
| `indexC` | `number` | none | Index at the red C line | Finite and above 0, and not equal to `index_f`. |

**Result:** `number`. The Abbe number. A high number means little colour spread.

**Errors:** throws `ParaxialError` when: an index is not valid, `index_f` equals `index_c`, or the result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.abbeNumber(1.5168, 1.5224, 1.5143)));
```

Printed result:

```text
63.80246913580249
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `partialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `m.f64.partialDispersion(indexShort, indexLong, indexF, indexC)`. For single precision use `m.f32.partialDispersion` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `indexShort` | `number` | none | Index at the shorter wavelength | Finite and above 0. |
| `indexLong` | `number` | none | Index at the longer wavelength | Finite and above 0. |
| `indexF` | `number` | none | Index at the F line | Finite and above 0. |
| `indexC` | `number` | none | Index at the C line | Finite and above 0, and not equal to `index_f`. |

**Result:** `number`. The partial dispersion, a number without a unit.

**Errors:** throws `ParaxialError` when: an index is not valid, `index_f` equals `index_c`, or the result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.partialDispersion(1.5224, 1.5168, 1.5224, 1.5143)));
```

Printed result:

```text
0.6913580246913644
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `axialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `m.f64.axialColour(focalLength, abbe)`. For single precision use `m.f32.axialColour` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focalLength` | `number` | your length unit (use metres) | Focal length | Finite and not 0. |
| `abbe` | `number` | - | Abbe number of the glass | Finite and not 0. |

**Result:** `number`. The focus shift, in your length unit.

**Errors:** throws `ParaxialError` when: an input is not finite or is 0, or the result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.axialColour(0.1, 64.2)));
```

Printed result:

```text
0.001557632398753894
```

**Method:** The focal length divided by the Abbe number.

### `achromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:** `m.f64.achromatPowers(power, abbe1, abbe2)`. For single precision use `m.f32.achromatPowers` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1 per your length unit (1/m) | The wanted power of the pair | Finite and not 0. |
| `abbe1` | `number` | - | Abbe number of the first glass | Finite and not 0. |
| `abbe2` | `number` | - | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

**Result:** `Pair`. Two powers: one for each lens.

**Errors:** throws `ParaxialError` when: an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.achromatPowers(10, 64.2, 36.4)));
```

Printed result:

```text
[23.093525179856112,-13.093525179856114]
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

### `secondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `m.f64.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)`. For single precision use `m.f32.secondarySpectrum` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focalLength` | `number` | your length unit (use metres) | Focal length of the pair | Finite and not 0. |
| `partial1` | `number` | - | Partial dispersion of the first glass | Finite. |
| `abbe1` | `number` | - | Abbe number of the first glass | Finite and not 0. |
| `partial2` | `number` | - | Partial dispersion of the second glass | Finite. |
| `abbe2` | `number` | - | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

**Result:** `number`. The focus shift that stays, in your length unit.

**Errors:** throws `ParaxialError` when: an input is not valid, the two Abbe numbers are equal, or the result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.secondarySpectrum(0.1, 0.5349, 64.2, 0.5760, 36.4)));
```

Printed result:

```text
-0.0001478417266187047
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `cardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `m.f64.cardinalPoints(m, indexIn, indexOut)`. For single precision use `m.f32.cardinalPoints` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The system matrix | All elements are finite. |
| `indexIn` | `number` | none | Index in front of the system | Finite and above 0. |
| `indexOut` | `number` | none | Index behind the system | Finite and above 0. |

**Result:** `CardinalPoints`. The power and the places of the focal, principal and nodal points. Fields: power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point.

**Errors:** throws `ParaxialError` when: an input is not valid, or the system has no power (an afocal system has no finite points). `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.cardinalPoints(m.f64.thickLensMatrix(10, -10, 0.005, 1.5, 1), 1, 1)));
```

Printed result:

```text
{"power":9.916666666666666,"front_focal_point":-0.09915966386554621,"back_focal_point":0.09915966386554621,"front_principal_point":0.0016806722689075683,"back_principal_point":-0.0016806722689075683,"front_nodal_point":0.0016806722689075683,"back_nodal_point":-0.0016806722689075683}
```

**Method:** The points are read from the elements of the matrix and the two indices.

### `systemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `m.f64.systemImage(m, objectDistance)`. For single precision use `m.f32.systemImage` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | - | The system matrix, from the object plane to the image plane | All elements are finite. |
| `objectDistance` | `number` | your length unit (use metres) | Distance from the front of the system to the object | Finite. |

**Result:** `Image`. An image: its distance and its magnification. Fields: distance (from the lens to the image, your length unit), magnification (no unit).

**Errors:** throws `ParaxialError` when: an input is not finite, or the image is at infinity. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemImage(m.f64.thinLens(0.1), 0.2)));
```

Printed result:

```text
{"distance":0.2,"magnification":-1}
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### `matrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `m.f64.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)`. For single precision use `m.f32.matrixFromCardinal` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1 per your length unit (1/m) | The power of the system | Finite and not 0. |
| `frontPrincipalPoint` | `number` | your length unit (use metres) | Place of the front principal point | Finite. |
| `backPrincipalPoint` | `number` | same as the first length | Place of the back principal point | Finite. |
| `indexIn` | `number` | none | Index in front | Finite and above 0. |
| `indexOut` | `number` | none | Index behind | Finite and above 0. |

**Result:** `Matrix`. A ray matrix. Fields: a, b, c, d (the four elements of the ray matrix, row by row).

**Errors:** throws `ParaxialError` when: an input is not valid, the power is 0, or a result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.matrixFromCardinal(10, 0.001, -0.001, 1, 1)));
```

Printed result:

```text
{"a":0.99,"b":0.001990000000000003,"c":-10,"d":0.99}
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `surfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `m.f64.surfaceSeidel(curvature, indexBefore, indexAfter, marginal, chief)`. For single precision use `m.f32.surfaceSeidel` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1 per your length unit (1/m) | Curvature of the surface | Finite. |
| `indexBefore` | `number` | none | Index before the surface, above 0. | - |
| `indexAfter` | `number` | none | Index after the surface, above 0. | - |
| `marginal` | `Ray` | - | The marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
| `chief` | `Ray` | - | The chief ray (a ray through the centre of the opening), as height and slope | Finite. |

**Result:** `SeidelSums`. The five Seidel sums for the surface. Fields: spherical, coma, astigmatism, petzval, distortion.

**Errors:** throws `ParaxialError` when: an input is not finite, an index is not above 0, or a sum is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.surfaceSeidel(10, 1, 1.5, { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 })));
```

Printed result:

```text
{"spherical":0.000002222222222222223,"coma":0.000002222222222222223,"astigmatism":0.000002222222222222223,"petzval":0.000003333333333333333,"distortion":0.0000055555555555555575}
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### `systemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:** `m.f64.systemSeidel(curvatures, indices, gaps, marginal, chief)`. For single precision use `m.f32.systemSeidel` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvatures` | `number[]` | 1 per your length unit (1/m) | A list with the curvature of each surface | Finite. |
| `indices` | `number[]` | - | A list with the index after each surface | Above 0. |
| `gaps` | `number[]` | your length unit (use metres) | A list with the distance from each surface to the next one | Finite. |
| `marginal` | `Ray` | - | The marginal ray at the first surface. | - |
| `chief` | `Ray` | - | The chief ray at the first surface. | - |

**Result:** `SeidelSums`. The five Seidel sums for the whole system. Fields: spherical, coma, astigmatism, petzval, distortion.

**Errors:** throws `ParaxialError` when: the lists have lengths that do not fit, an input is not valid, or a sum is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemSeidel([10, -10], [1, 1.5, 1], [0.005], { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 })));
```

Printed result:

```text
{"spherical":0.000031735145543981476,"coma":-0.00001197386747685185,"astigmatism":0.000009050721064814816,"petzval":0.000006666666666666666,"distortion":6.675856481481501e-7}
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### `stopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `m.f64.stopShiftSeidel(sums, e)`. For single precision use `m.f32.stopShiftSeidel` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sums` | `SeidelSums` | - | The five Seidel sums for the first stop place | Finite. |
| `e` | `number` | - | The stop shift, a number without a unit | Finite. |

**Result:** `SeidelSums`. The five Seidel sums for the new stop place. Fields: spherical, coma, astigmatism, petzval, distortion.

**Errors:** throws `ParaxialError` when: an input is not finite, or a result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
const sums = m.f64.surfaceSeidel(10, 1, 1.5, { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 });
console.log(JSON.stringify(m.f64.stopShiftSeidel(sums, 0.5)));
```

Printed result:

```text
{"spherical":0.000002222222222222223,"coma":0.000003333333333333334,"astigmatism":0.000005000000000000001,"petzval":0.000003333333333333333,"distortion":0.000012500000000000004}
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `thinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `m.f64.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)`. For single precision use `m.f32.thinLensSeidel` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1 per your length unit (1/m) | Power of the lens | Finite and not 0. |
| `lensIndex` | `number` | none | Index of the glass | Finite and above 1. |
| `shape` | `number` | - | The shape factor of the lens | Finite. |
| `position` | `number` | - | The object position factor | Finite. |
| `height` | `number` | your length unit (use metres) | Marginal ray height at the lens | Finite. |
| `lagrange` | `number` | - | The Lagrange invariant of the system | Finite. |

**Result:** `SeidelSums`. The five Seidel sums for the lens. Fields: spherical, coma, astigmatism, petzval, distortion.

**Errors:** throws `ParaxialError` when: an input is not valid, or a sum is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLensSeidel(10, 1.5, 0, 0, 0.01, 0.001)));
```

Printed result:

```text
{"spherical":0.000022499999999999998,"coma":0,"astigmatism":0.000009999999999999999,"petzval":0.000006666666666666666,"distortion":0}
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `bestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `m.f64.bestFormShape(lensIndex, position)`. For single precision use `m.f32.bestFormShape` with the same arguments. It rounds the inputs to f32, computes in f32 and gives the result as a JavaScript number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lensIndex` | `number` | none | Index of the glass | Finite and above 1. |
| `position` | `number` | - | The object position factor | Finite. |

**Result:** `number`. The shape factor of the best lens.

**Errors:** throws `ParaxialError` when: an input is not finite, `lens_index` is not above 1, or the result is not finite. `code` and `input` name the kind of fault and the field. Correct the input that `input` names. A wrong count of arguments gives `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.bestFormShape(1.5, 0)));
```

Printed result:

```text
0
```

**Method:** The shape that sets the spherical sum to its smallest value.

## Errors

A core input error throws `ParaxialError`. It extends `Error` and has `status`, `code`, `input` and `reason`.
`input` names the detail field. `code` is the name of the status:

| Status | Code | Meaning |
| --- | --- | --- |
| 0 | `OK` | No error. |
| 1 | `INVALID_INPUT` | An input breaks a limit. Correct the field in `input`. |
| 2 | `NO_VALUE` | The inputs are valid, but no result exists. Change the inputs. |
| 3 | `NULL_POINTER` | An internal address is missing. |
| 4 | `PANIC` | The module failed inside. |
| 100 | `BAD_CALL` | The call is wrong: unknown function name, wrong argument count, a list of more than 16,777,216 values, or a whole-number argument that is not a whole number in range. |

The frozen `STATUS` object holds these numbers.
A panic in the module traps as a `WebAssembly.RuntimeError`. It is not a `ParaxialError`.

## Number types

- Every length and wavelength is a JavaScript number in metres. Curvatures are inverse metres. Angles are radians.
- `f64` computes in binary64. `f32` rounds the inputs to f32, computes in f32 and widens the results to JavaScript numbers.
- The whole-number arguments are `m`, `n`, `p` (not negative) and `l`. A fraction gives `BAD_CALL`.
- A result with one value is a number. A result with two unnamed values is a frozen array (`Pair`). Other results are frozen objects:
  - `Matrix`: `a`, `b`, `c`, `d`.
  - `Ray`: `height`, `slope`.
  - `Waist`: `radius`, `position`.
  - `Complex`: `re`, `im`.
  - `Image`: `distance`, `magnification`.
  - `CardinalPoints`: `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point`.
  - `SeidelSums`: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`.
- The argument type `Arg` is `number | readonly number[] | Readonly<Record<string, number>>`.

## Accuracy

The module uses `libm` for transcendental functions (sine, logarithm and others), so the result bits are the same on every platform.
The tests ran 6658 cases through the WebAssembly module, in `f64` and in `f32`, for every function.
They compared every result bit, the status and the error field with the native build of the library.
The largest difference is 0: every bit is equal, including the sign of zero and NaN (not a number) bits.

## Release notes

- Unreleased: this page explains each function in plain words, with a checked example for each.
- 0.1.1 (2026-12-12): the package `@ricemath/paraxial` is on npm. It runs the library as WebAssembly, with 49 functions in `f64` and `f32`.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).
More about how the module is built: [docs/wasm.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/wasm.md).

## Technical notes

For maintainers.

- The WebAssembly crate is `wasm/` (`ricemath-paraxial-wasm`). It has a plain C ABI and an empty import list: no WASI or host function is needed.
- Build: `cargo build --offline --locked -j 2 --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown`. The output is `target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm`. The gate copies it to `target/wasm/`.
- Use one module instance per thread. The argument, result and error buffers are shared by the calls on one instance. Read the results of a call before the next call.
- The wrapper has no table of function numbers. It finds a number by name in `functionNames`.
- `systemSeidel` takes `curvatures`, `indices`, `gaps`, `marginal` and `chief`. The number of surfaces comes from the length of `curvatures`.
- Tests: `wasm/tests/check-types.mjs` checks the exports and members against the declarations. `wasm/tests/replay.mjs` compares every result bit with the native stream. `wasm/tests/readme.mjs` runs every example of this page and compares the output with the block after it.
- The full description of the ABI, the function numbers and the tests is in [docs/wasm.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

