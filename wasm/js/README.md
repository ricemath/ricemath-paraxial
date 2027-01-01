# @ricemath/paraxial, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This package gives you these functions in JavaScript and TypeScript. It has type declarations.
Every number comes from the packaged `paraxial.wasm` file (the library, built as WebAssembly). The JavaScript wrapper computes nothing.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

```sh
npm install @ricemath/paraxial
```

- Version: 0.1.1 on npm (released 2026-12-12).
- Use Node 22 or later. Browsers that run ES modules and WebAssembly also work.
- The package has no dependency. It runs on every platform that has Node 22 or a browser, because the module is WebAssembly.
- The package is an ES module only. It has no `require` entry.

Import line:

```js
import { load, ParaxialError } from '@ricemath/paraxial';
```

## Quick start

Run this program in Node. `load()` with no argument loads the `paraxial.wasm` file of the package.

```js
import { load } from '@ricemath/paraxial';

const m = await load();
const lens = m.f64.thinLens(0.5);
console.log(JSON.stringify(lens));
console.log(JSON.stringify(m.f64.systemMatrix([lens, m.f64.propagation(0.5)])));
```

```text
{"a":1,"b":0,"c":-2,"d":1}
{"a":0,"b":0.5,"c":-2,"d":1}
```

This program shows an error. A focal length of 0 is not valid, so the call throws `ParaxialError`:

```js
import { load, ParaxialError } from '@ricemath/paraxial';

const m = await load();
try {
  m.f64.thinLens(0);
} catch (e) {
  if (e instanceof ParaxialError) console.log(e.status, e.code, e.input, e.reason);
}
```

```text
257 invalid_input focal_length must not be 0
```

In a browser, `load()` with no argument fetches `paraxial.wasm` from the folder of `paraxial.js`.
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

Use the `f64` or `f32` member of the loaded module `m`. Each has one camelCase member for each function.
Each also has `call(name, args)`, which calls a function by its snake_case name and gives back an array of numbers.
Arguments go in the order of the table of each function. A number, an array or a result object (for example a `Matrix`) is flattened into the argument list.
Use metres for every length and wavelength. Curvatures are in 1/m. Angles are in radians.
The example of each function uses the loaded module `m` of the Quick start and prints the result with `JSON.stringify`.

Words to know:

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

Index of the functions:

| Group | Functions |
| --- | --- |
| Ray matrices | [`propagation`](#propagation), [`thin_lens`](#thinlens), [`curved_mirror`](#curvedmirror), [`curved_interface`](#curvedinterface), [`compose`](#compose), [`grin_medium`](#grinmedium), [`matrix_power`](#matrixpower), [`system_matrix`](#systemmatrix), [`trace_ray`](#traceray), [`real_refract`](#realrefract), [`real_transfer`](#realtransfer), [`determinant`](#determinant) |
| Gaussian beams | [`rayleigh_range`](#rayleighrange), [`beam_radius`](#beamradius), [`wavefront_curvature`](#wavefrontcurvature), [`gouy_phase`](#gouyphase), [`divergence_half_angle`](#divergencehalfangle), [`waist_from_beam`](#waistfrombeam), [`rayleigh_range_m2`](#rayleighrangem2), [`divergence_half_angle_m2`](#divergencehalfanglem2), [`gouy_phase_hermite_gauss`](#gouyphasehermitegauss), [`gouy_phase_laguerre_gauss`](#gouyphaselaguerregauss) |
| Beams through systems | [`transform_q`](#transformq), [`waist_after_system`](#waistaftersystem), [`mode_overlap`](#modeoverlap), [`mode_matching_distances`](#modematchingdistances) |
| Cavities | [`g_parameter`](#gparameter), [`cavity_waist`](#cavitywaist), [`mirror_spot_radii`](#mirrorspotradii), [`gouy_phase_one_pass`](#gouyphaseonepass), [`round_trip_stability`](#roundtripstability), [`round_trip_q`](#roundtripq), [`round_trip_gouy`](#roundtripgouy) |
| Lenses | [`thick_lens_matrix`](#thicklensmatrix), [`thick_lens_focal_length`](#thicklensfocallength), [`thin_lens_image`](#thinlensimage), [`abbe_number`](#abbenumber), [`partial_dispersion`](#partialdispersion), [`axial_colour`](#axialcolour), [`achromat_powers`](#achromatpowers), [`secondary_spectrum`](#secondaryspectrum) |
| Focal, principal and nodal points | [`cardinal_points`](#cardinalpoints), [`system_image`](#systemimage), [`matrix_from_cardinal`](#matrixfromcardinal) |
| Seidel aberrations | [`surface_seidel`](#surfaceseidel), [`system_seidel`](#systemseidel), [`stop_shift_seidel`](#stopshiftseidel), [`thin_lens_seidel`](#thinlensseidel), [`best_form_shape`](#bestformshape) |
| Laser modes | [`hermite_gauss_amplitude`](#hermitegaussamplitude), [`hermite_gauss_intensity`](#hermitegaussintensity), [`laguerre_gauss_amplitude`](#laguerregaussamplitude), [`laguerre_gauss_intensity`](#laguerregaussintensity), [`elliptical_gauss_amplitude`](#ellipticalgaussamplitude) |

### Ray matrices

#### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `m.f64.propagation(distance)` returns `Matrix`. Single precision: `m.f32.propagation(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('propagation', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | `number` | m | length of the gap, in metres. | Any finite number. A negative number moves the ray backward. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when `distance` is NaN (not a number) or infinite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.propagation(0.5)));
```

```text
{"a":1,"b":0.5,"c":0,"d":1}
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

#### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `m.f64.thinLens(focal_length)` returns `Matrix`. Single precision: `m.f32.thinLens(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('thin_lens', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | `number` | m | focal length, in metres. | Any finite number except 0. A negative number is a diverging lens. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when `focal_length` is 0, NaN or infinite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLens(0.5)));
```

```text
{"a":1,"b":0,"c":-2,"d":1}
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

#### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `m.f64.curvedMirror(curvature)` returns `Matrix`. Single precision: `m.f32.curvedMirror(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('curved_mirror', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1/m | one divided by the mirror radius, in 1/m. | Any finite number. 0 is a flat mirror. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when `curvature` is NaN or infinite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.curvedMirror(0.4)));
```

```text
{"a":1,"b":0,"c":-0.8,"d":1}
```

**Method:** The slope changes by minus two times the curvature times the height.

#### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `m.f64.curvedInterface(curvature, index_before, index_after)` returns `Matrix`. Single precision: `m.f32.curvedInterface(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('curved_interface', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1/m | one divided by the radius, in 1/m. | Any finite number. 0 is flat. |
| `index_before` | `number` | none | refractive index in front of the surface, above 0. | As in the meaning. |
| `index_after` | `number` | none | refractive index behind the surface, above 0. | As in the meaning. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when `curvature` is not finite, or an index is not finite or is not above 0. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.curvedInterface(0.5, 1, 1.5)));
```

```text
{"a":1,"b":0,"c":-0.16666666666666666,"d":0.6666666666666666}
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

#### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `m.f64.compose(second, first)` returns `Matrix`. Single precision: `m.f32.compose(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('compose', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `second` | `Matrix` | none | the matrix of the part that light meets second. | As in the meaning. |
| `first` | `Matrix` | none | the matrix of the part that light meets first. | All elements are finite. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an element is not finite, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.compose(m.f64.thinLens(0.5), m.f64.propagation(0.5))));
```

```text
{"a":1,"b":0.5,"c":-2,"d":0}
```

**Method:** The two matrices are multiplied, with `second` on the left.

#### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `m.f64.grinMedium(length, gradient)` returns `Matrix`. Single precision: `m.f32.grinMedium(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('grin_medium', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | m | length of the rod, in metres. | Finite. |
| `gradient` | `number` | 1/m | strength of the index change, in 1/m. | Finite. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an input is not finite, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.grinMedium(0.1, 2)));
```

```text
{"a":0.9800665778412416,"b":0.09933466539753061,"c":-0.39733866159012243,"d":0.9800665778412416}
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

#### `matrix_power`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:** `m.f64.matrixPower(matrix, n)` returns `Matrix`. Single precision: `m.f32.matrixPower(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('matrix_power', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the matrix of one pass, with finite elements. | As in the meaning. |
| `n` | `number (whole)` | none | the number of passes, a whole number of 0 or more. | As in the meaning. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an element of `m` is not finite, or a product is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.matrixPower(m.f64.propagation(0.1), 5)));
```

```text
{"a":1,"b":0.5,"c":0,"d":1}
```

**Method:** The matrix is multiplied by itself `n` times.

#### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `m.f64.systemMatrix(elements:, any)` returns `Matrix`. Single precision: `m.f32.systemMatrix(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('system_matrix', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `elements` | `Matrix[]` | none | a list of matrices in the order that the light meets them. | Each element is finite. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an element is not finite, or a product is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemMatrix([m.f64.thinLens(0.5), m.f64.propagation(0.5)])));
```

```text
{"a":0,"b":0.5,"c":-2,"d":1}
```

**Method:** The matrices are multiplied in order, with the first part on the right.

#### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `m.f64.traceRay(matrix, ray)` returns `Ray`. Single precision: `m.f32.traceRay(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('trace_ray', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the system matrix, with finite elements. | As in the meaning. |
| `ray` | `Ray` | rad | the start height, in metres, and the start slope, in radians. | Both are finite. |

**Result:** A ray with the new height and slope. Type: `Ray`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `height` | m | Height above the axis. |
| `slope` | rad | Slope of the ray (the tangent of the angle for real rays). |

**Errors:** It throws `ParaxialError` when the matrix or the ray is not finite, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.traceRay(m.f64.thinLens(0.5), { height: 0.01, slope: 0 })));
```

```text
{"height":0.01,"slope":-0.02}
```

**Method:** The matrix is multiplied by the height and slope of the ray.

#### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `m.f64.realRefract(curvature, index_before, index_after, ray)` returns `Ray`. Single precision: `m.f32.realRefract(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('real_refract', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1/m | one divided by the radius, in 1/m. | Finite. |
| `index_before` | `number` | none | index before the surface, above 0. | As in the meaning. |
| `index_after` | `number` | none | index after the surface, above 0. | As in the meaning. |
| `ray` | `Ray` | none | the height and the tangent of the slope angle. | Both are finite. |

**Result:** A ray after the surface. Type: `Ray`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `height` | m | Height above the axis. |
| `slope` | rad | Slope of the ray (the tangent of the angle for real rays). |

**Errors:** It throws `ParaxialError` when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.realRefract(10, 1, 1.5, { height: 0.01, slope: 0.05 })));
```

```text
{"height":0.010025380273833123,"slope":-0.00037856169403926564}
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

#### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `m.f64.realTransfer(distance, ray)` returns `Ray`. Single precision: `m.f32.realTransfer(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('real_transfer', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | `number` | m | length of the gap, in metres. | Finite. |
| `ray` | `Ray` | none | the height and the tangent of the slope angle. | Both are finite. |

**Result:** A ray at the end of the gap. Type: `Ray`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `height` | m | Height above the axis. |
| `slope` | rad | Slope of the ray (the tangent of the angle for real rays). |

**Errors:** It throws `ParaxialError` when an input is not finite, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.realTransfer(0.1, { height: 0.01, slope: 0.05 })));
```

```text
{"height":0.015000000000000001,"slope":0.05}
```

**Method:** The height grows by the tangent of the slope times the distance.

#### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `m.f64.determinant(matrix)` returns `number`. Single precision: `m.f32.determinant(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('determinant', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | a matrix with finite elements. | As in the meaning. |

**Result:** One number. Type: `number`.

**Errors:** It throws `ParaxialError` when an element is not finite, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.determinant(m.f64.thinLens(0.5))));
```

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### Gaussian beams

#### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `m.f64.rayleighRange(waist_radius, wavelength, index)` returns `number`. Single precision: `m.f32.rayleighRange(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('rayleigh_range', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | `number` | m | radius of the waist, in metres. | Finite and above 0. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index` | `number` | none | refractive index of the medium. | Finite and above 0. |

**Result:** The Rayleigh range, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0, or the result is too large for the number type. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.rayleighRange(0.0005, 1.064e-6, 1)));
```

```text
0.7381561686066243
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

#### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `m.f64.beamRadius(waist_radius, rayleigh_range, z)` returns `number`. Single precision: `m.f32.beamRadius(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('beam_radius', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | `number` | m | radius at the waist, in metres. | Finite and above 0. |
| `rayleigh_range` | `number` | m | the Rayleigh range, in metres. | Finite and above 0. |
| `z` | `number` | m | distance from the waist, in metres. | Finite. Positive is after the waist. |

**Result:** The beam radius at `z`, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.beamRadius(0.0005, 0.74, 1)));
```

```text
0.0008405579210856209
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

#### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `m.f64.wavefrontCurvature(rayleigh_range, z)` returns `number`. Single precision: `m.f32.wavefrontCurvature(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('wavefront_curvature', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | `number` | m | the Rayleigh range, in metres. | Finite and above 0. |
| `z` | `number` | m | distance from the waist, in metres. | Finite. |

**Result:** The curvature, in 1/m. It is 0 at the waist. Type: `number`.

**Errors:** It throws `ParaxialError` when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.wavefrontCurvature(0.74, 1)));
```

```text
0.6461617989144482
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

#### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `m.f64.gouyPhase(rayleigh_range, z)` returns `number`. Single precision: `m.f32.gouyPhase(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('gouy_phase', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | `number` | m | the Rayleigh range, in metres. | Finite and above 0. |
| `z` | `number` | m | distance from the waist, in metres. | Finite. |

**Result:** The phase, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhase(0.74, 1)));
```

```text
0.933725997519213
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

#### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `m.f64.divergenceHalfAngle(waist_radius, wavelength, index)` returns `number`. Single precision: `m.f32.divergenceHalfAngle(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('divergence_half_angle', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | `number` | m | radius of the waist, in metres. | Finite and above 0. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index` | `number` | none | refractive index. | Finite and above 0. |

**Result:** The half angle, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.divergenceHalfAngle(0.0005, 1.064e-6, 1)));
```

```text
0.0006773634377991066
```

**Method:** The wavelength divided by pi, the index and the waist radius.

#### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `m.f64.waistFromBeam(beam_radius, curvature, wavelength, index)` returns `Waist`. Single precision: `m.f32.waistFromBeam(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('waist_from_beam', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beam_radius` | `number` | m | radius at the measured place, in metres. | Finite and above 0. |
| `curvature` | `number` | 1/m | wave front curvature there, in 1/m. | Finite. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index` | `number` | none | refractive index. | Finite and above 0. |

**Result:** A waist: its radius and its distance from the measured place. Type: `Waist`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `radius` | m | Radius of the waist. |
| `position` | m | Distance of the waist from the reference place. |

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0 where it must be, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.waistFromBeam(0.001, 0.5, 1.064e-6, 1)));
```

```text
{"radius":0.0005608164112185832,"position":-1.3709699058158178}
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

#### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `m.f64.rayleighRangeM2(waist_radius, wavelength, index, m2)` returns `number`. Single precision: `m.f32.rayleighRangeM2(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('rayleigh_range_m2', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | `number` | m | radius of the waist, in metres. | Finite and above 0. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index` | `number` | none | refractive index. | Finite and above 0. |
| `m2` | `number` | none | the M squared value. | Finite and at least 1. |

**Result:** The Rayleigh range, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0, or `m2` is below 1. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.rayleighRangeM2(0.0005, 1.064e-6, 1, 1.3)));
```

```text
0.567812437389711
```

**Method:** The ideal Rayleigh range divided by `m2`.

#### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `m.f64.divergenceHalfAngleM2(waist_radius, wavelength, index, m2)` returns `number`. Single precision: `m.f32.divergenceHalfAngleM2(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('divergence_half_angle_m2', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | `number` | m | radius of the waist, in metres. | Finite and above 0. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index` | `number` | none | refractive index. | Finite and above 0. |
| `m2` | `number` | none | the M squared value. | Finite and at least 1. |

**Result:** The half angle, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0, or `m2` is below 1. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.divergenceHalfAngleM2(0.0005, 1.064e-6, 1, 1.3)));
```

```text
0.0008805724691388386
```

**Method:** The ideal half angle times `m2`.

#### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `m.f64.gouyPhaseHermiteGauss(rayleigh_range, z, m, n)` returns `number`. Single precision: `m.f32.gouyPhaseHermiteGauss(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('gouy_phase_hermite_gauss', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | `number` | m | the Rayleigh range, in metres. | Finite and above 0. |
| `z` | `number` | m | distance from the waist, in metres. | Finite. |
| `m` | `number (whole)` | none | mode number across, a whole number of 0 or more. | As in the meaning. |
| `n` | `number (whole)` | none | mode number up and down, a whole number of 0 or more. | As in the meaning. |

**Result:** The phase, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseHermiteGauss(0.74, 1, 2, 1)));
```

```text
3.734903990076852
```

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

#### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `m.f64.gouyPhaseLaguerreGauss(rayleigh_range, z, p, l)` returns `number`. Single precision: `m.f32.gouyPhaseLaguerreGauss(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('gouy_phase_laguerre_gauss', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | `number` | m | the Rayleigh range, in metres. | Finite and above 0. |
| `z` | `number` | m | distance from the waist, in metres. | Finite. |
| `p` | `number (whole)` | none | ring number, a whole number of 0 or more. | As in the meaning. |
| `l` | `number (whole)` | none | twist number, any whole number. | As in the meaning. |

**Result:** The phase, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseLaguerreGauss(0.74, 1, 1, 2)));
```

```text
4.6686299875960655
```

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### Beams through systems

#### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `m.f64.transformQ(matrix, q)` returns `Complex`. Single precision: `m.f32.transformQ(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('transform_q', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the system matrix. | All elements are finite. |
| `q` | `Complex` | none | the q parameter of the beam before the system, a complex number with finite parts. | The imaginary part must describe a real beam. |

**Result:** The q parameter after the system. Type: `Complex`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `re` | m | Real part. |
| `im` | m | Imaginary part. |

**Errors:** It throws `ParaxialError` when an element of `m` or a part of `q` is not finite, or the result has no finite value. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.transformQ(m.f64.thinLens(0.5), { re: -0.2, im: 0.74 })));
```

```text
{"re":-0.3313415574402468,"im":0.17829606784888202}
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

#### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `m.f64.waistAfterSystem(matrix, waist, wavelength, index_in, index_out)` returns `Waist`. Single precision: `m.f32.waistAfterSystem(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('waist_after_system', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the system matrix. | All elements are finite. |
| `waist` | `Waist` | none | the waist before the system: its radius and its position. | As in the meaning. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Finite and above 0. |
| `index_in` | `number` | none | index before the system, above 0. | As in the meaning. |
| `index_out` | `number` | none | index after the system, above 0. | As in the meaning. |

**Result:** The new waist: its radius and its position. Type: `Waist`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `radius` | m | Radius of the waist. |
| `position` | m | Distance of the waist from the reference place. |

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0 where it must be, or the result has no finite value. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.waistAfterSystem(m.f64.thinLens(0.5), { radius: 0.0005, position: 0.2 }, 1.064e-6, 1, 1)));
```

```text
{"radius":0.00024575148999624356,"position":0.33089737446095335}
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

#### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `m.f64.modeOverlap(q1, q2)` returns `number`. Single precision: `m.f32.modeOverlap(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('mode_overlap', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q1` | `Complex` | none | the q parameter of the first beam. | As in the meaning. |
| `q2` | `Complex` | none | the q parameter of the second beam. | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

**Result:** A number from 0 to 1. A value of 1 means a perfect fit. Type: `number`.

**Errors:** It throws `ParaxialError` when `q1` or `q2` is not valid, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.modeOverlap({ re: 0, im: 0.74 }, { re: 0.1, im: 0.8 })));
```

```text
0.9942895532415184
```

**Method:** The overlap integral of two Gaussian beams in closed form.

#### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `m.f64.modeMatchingDistances(waist_in, waist_out, focal_length, wavelength, index)` returns `Pair`. Single precision: `m.f32.modeMatchingDistances(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('mode_matching_distances', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_in` | `number` | m | radius of the first waist, in metres. | Above 0. |
| `waist_out` | `number` | m | radius of the wanted waist, in metres. | Above 0. |
| `focal_length` | `number` | m | focal length of the lens, in metres. | Above 0. |
| `wavelength` | `number` | m | vacuum wavelength, in metres. | Above 0. |
| `index` | `number` | none | refractive index. | Above 0. |

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist. Type: `Pair`, a frozen array `[first, second]` of two numbers.

**Errors:** It throws `ParaxialError` when an input is not finite or is not above 0, or the focal length is too short for this pair of waists. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.modeMatchingDistances(0.0005, 0.0003, 0.5, 1.064e-6, 1)));
```

```text
[0.8867426989516846,0.6392273716226065]
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### Cavities

#### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `m.f64.gParameter(length, curvature)` returns `number`. Single precision: `m.f32.gParameter(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('g_parameter', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | m | distance between the mirrors, in metres. | Finite and above 0. |
| `curvature` | `number` | 1/m | mirror curvature, in 1/m. | Finite. |

**Result:** The g number. Type: `number`.

**Errors:** It throws `ParaxialError` when `length` is not finite or not above 0, or `curvature` is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gParameter(0.3, 2.5)));
```

```text
0.25
```

**Method:** One minus the length times the curvature.

#### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `m.f64.cavityWaist(length, curvature_1, curvature_2, wavelength)` returns `Waist`. Single precision: `m.f32.cavityWaist(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('cavity_waist', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | m | distance between the mirrors, in metres. | Finite and above 0. |
| `curvature_1` | `number` | 1/m | curvature of the first mirror, in 1/m. | Finite. |
| `curvature_2` | `number` | 1/m | curvature of the second mirror, in 1/m. | Finite. |
| `wavelength` | `number` | m | wavelength in the cavity, in metres. | Finite and above 0. |

**Result:** A waist: its radius and its distance from the first mirror. Type: `Waist`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `radius` | m | Radius of the waist. |
| `position` | m | Distance of the waist from the reference place. |

**Errors:** It throws `ParaxialError` when an input is not valid, or the cavity is not stable and has no steady beam. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.cavityWaist(0.3, 2, 2, 1.064e-6)));
```

```text
{"radius":0.00027857087189393646,"position":0.15}
```

**Method:** The waist comes from the g numbers of the two mirrors.

#### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `m.f64.mirrorSpotRadii(length, curvature_1, curvature_2, wavelength)` returns `Pair`. Single precision: `m.f32.mirrorSpotRadii(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('mirror_spot_radii', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | m | distance between the mirrors, in metres. | Finite and above 0. |
| `curvature_1` | `number` | 1/m | curvature of the first mirror, in 1/m. | Finite. |
| `curvature_2` | `number` | 1/m | curvature of the second mirror, in 1/m. | Finite. |
| `wavelength` | `number` | m | wavelength in the cavity, in metres. | Finite and above 0. |

**Result:** Two radii: on the first mirror and on the second mirror. Type: `Pair`, a frozen array `[first, second]` of two numbers.

**Errors:** It throws `ParaxialError` when an input is not valid, or the cavity is not stable. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.mirrorSpotRadii(0.3, 2, 2, 1.064e-6)));
```

```text
[0.0003329558758148591,0.0003329558758148591]
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

#### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `m.f64.gouyPhaseOnePass(length, curvature_1, curvature_2)` returns `number`. Single precision: `m.f32.gouyPhaseOnePass(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('gouy_phase_one_pass', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | `number` | m | distance between the mirrors, in metres. | Finite and above 0. |
| `curvature_1` | `number` | 1/m | curvature of the first mirror, in 1/m. | Finite. |
| `curvature_2` | `number` | 1/m | curvature of the second mirror, in 1/m. | Finite. |

**Result:** The phase, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not valid, or the cavity is not stable. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.gouyPhaseOnePass(0.3, 2, 2)));
```

```text
1.1592794807274085
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

#### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `m.f64.roundTripStability(matrix)` returns `number`. Single precision: `m.f32.roundTripStability(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('round_trip_stability', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the matrix of one full round trip. | All elements are finite. |

**Result:** A number. The cavity is stable when its size is below 1. Type: `number`.

**Errors:** It throws `ParaxialError` when an element of `m` is not finite, or the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
const rt = m.f64.systemMatrix([m.f64.propagation(0.3), m.f64.curvedMirror(2), m.f64.propagation(0.3), m.f64.curvedMirror(2)]);
console.log(JSON.stringify(m.f64.roundTripStability(rt)));
```

```text
-0.6799999999999999
```

**Method:** Half of the sum of A and D of the round trip matrix.

#### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `m.f64.roundTripQ(matrix)` returns `Complex`. Single precision: `m.f32.roundTripQ(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('round_trip_q', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the matrix of one full round trip. | All elements are finite. |

**Result:** The q parameter of the repeating beam, a complex number. Type: `Complex`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `re` | m | Real part. |
| `im` | m | Imaginary part. |

**Errors:** It throws `ParaxialError` when an element of `m` is not finite, or the cavity is not stable. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
const rt = m.f64.systemMatrix([m.f64.propagation(0.3), m.f64.curvedMirror(2), m.f64.propagation(0.3), m.f64.curvedMirror(2)]);
console.log(JSON.stringify(m.f64.roundTripQ(rt)));
```

```text
{"re":-0.14999999999999997,"im":0.22912878474779202}
```

**Method:** The q law is set equal to q, and the result is solved for q.

#### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `m.f64.roundTripGouy(matrix)` returns `number`. Single precision: `m.f32.roundTripGouy(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('round_trip_gouy', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the matrix of one full round trip. | All elements are finite. |

**Result:** The phase, in radians. Type: `number`.

**Errors:** It throws `ParaxialError` when an element of `m` is not finite, or the cavity is not stable. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
const rt = m.f64.systemMatrix([m.f64.propagation(0.3), m.f64.curvedMirror(2), m.f64.propagation(0.3), m.f64.curvedMirror(2)]);
console.log(JSON.stringify(m.f64.roundTripGouy(rt)));
```

```text
2.318558961454817
```

**Method:** The arc cosine of half of the sum of A and D.

### Lenses

#### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `m.f64.thickLensMatrix(curvature_1, curvature_2, thickness, lens_index, medium_index)` returns `Matrix`. Single precision: `m.f32.thickLensMatrix(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('thick_lens_matrix', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature_1` | `number` | 1/m | curvature of the first face, in 1/m. | Finite. |
| `curvature_2` | `number` | 1/m | curvature of the second face, in 1/m. | Finite. |
| `thickness` | `number` | m | thickness on the axis, in metres. | Finite. |
| `lens_index` | `number` | none | index of the glass, above 0. | As in the meaning. |
| `medium_index` | `number` | none | index around the lens, above 0. | As in the meaning. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an input is not valid, or an element of the result is too large. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thickLensMatrix(10, -10, 0.005, 1.5, 1)));
```

```text
{"a":0.9833333333333333,"b":0.0033333333333333335,"c":-9.916666666666666,"d":0.9833333333333333}
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

#### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `m.f64.thickLensFocalLength(curvature_1, curvature_2, thickness, lens_index, medium_index)` returns `number`. Single precision: `m.f32.thickLensFocalLength(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('thick_lens_focal_length', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature_1` | `number` | 1/m | curvature of the first face, in 1/m. | Finite. |
| `curvature_2` | `number` | 1/m | curvature of the second face, in 1/m. | Finite. |
| `thickness` | `number` | m | thickness on the axis, in metres. | Finite. |
| `lens_index` | `number` | none | index of the glass, above 0. | As in the meaning. |
| `medium_index` | `number` | none | index around the lens, above 0. | As in the meaning. |

**Result:** The focal length, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thickLensFocalLength(10, -10, 0.005, 1.5, 1)));
```

```text
0.10084033613445378
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

#### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `m.f64.thinLensImage(focal_length, object_distance)` returns `Image`. Single precision: `m.f32.thinLensImage(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('thin_lens_image', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | `number` | m | focal length, in metres. | Finite and not 0. |
| `object_distance` | `number` | m | distance from the object to the lens, in metres. | Finite. |

**Result:** An image: its distance behind the lens and its magnification. Type: `Image`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `distance` | m | Distance of the image from the system. |
| `magnification` | none | Magnification. A negative value means an inverted image. |

**Errors:** It throws `ParaxialError` when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLensImage(0.1, 0.2)));
```

```text
{"distance":0.2,"magnification":-1}
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

#### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `m.f64.abbeNumber(index_d, index_f, index_c)` returns `number`. Single precision: `m.f32.abbeNumber(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('abbe_number', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index_d` | `number` | none | index at the yellow d line. | Finite and above 0. |
| `index_f` | `number` | none | index at the blue F line. | Finite and above 0. |
| `index_c` | `number` | none | index at the red C line. | Finite and above 0, and not equal to `index_f`. |

**Result:** The Abbe number. A high number means little colour spread. Type: `number`.

**Errors:** It throws `ParaxialError` when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.abbeNumber(1.5168, 1.5224, 1.5143)));
```

```text
63.80246913580249
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

#### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `m.f64.partialDispersion(index_short, index_long, index_f, index_c)` returns `number`. Single precision: `m.f32.partialDispersion(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('partial_dispersion', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index_short` | `number` | none | index at the shorter wavelength. | Finite and above 0. |
| `index_long` | `number` | none | index at the longer wavelength. | Finite and above 0. |
| `index_f` | `number` | none | index at the F line. | Finite and above 0. |
| `index_c` | `number` | none | index at the C line. | Finite and above 0, and not equal to `index_f`. |

**Result:** The partial dispersion, a number without a unit. Type: `number`.

**Errors:** It throws `ParaxialError` when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.partialDispersion(1.529, 1.5168, 1.5224, 1.5143)));
```

```text
1.5061728395061722
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

#### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `m.f64.axialColour(focal_length, abbe)` returns `number`. Single precision: `m.f32.axialColour(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('axial_colour', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | `number` | m | focal length, in metres. | Finite and not 0. |
| `abbe` | `number` | none | Abbe number of the glass. | Finite and not 0. |

**Result:** The focus shift, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite or is 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.axialColour(0.1, 64)));
```

```text
0.0015625
```

**Method:** The focal length divided by the Abbe number.

#### `achromat_powers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:** `m.f64.achromatPowers(power, abbe_1, abbe_2)` returns `Pair`. Single precision: `m.f32.achromatPowers(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('achromat_powers', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1/m | the wanted power of the pair, in 1/m. | Finite and not 0. |
| `abbe_1` | `number` | none | Abbe number of the first glass. | Finite and not 0. |
| `abbe_2` | `number` | none | Abbe number of the second glass. | Finite, not 0 and not equal to `abbe_1`. |

**Result:** Two powers: one for each lens. Type: `Pair`, a frozen array `[first, second]` of two numbers.

**Errors:** It throws `ParaxialError` when an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.achromatPowers(10, 64, 36)));
```

```text
[22.857142857142858,-12.857142857142858]
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

#### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `m.f64.secondarySpectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)` returns `number`. Single precision: `m.f32.secondarySpectrum(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('secondary_spectrum', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | `number` | m | focal length of the pair, in metres. | Finite and not 0. |
| `partial_1` | `number` | none | partial dispersion of the first glass. | Finite. |
| `abbe_1` | `number` | none | Abbe number of the first glass. | Finite and not 0. |
| `partial_2` | `number` | none | partial dispersion of the second glass. | Finite. |
| `abbe_2` | `number` | none | Abbe number of the second glass. | Finite, not 0 and not equal to `abbe_1`. |

**Result:** The focus shift that stays, in metres. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not valid, the two Abbe numbers are equal, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.secondarySpectrum(0.1, 0.54, 64, 0.57, 36)));
```

```text
-0.00010714285714285685
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### Focal, principal and nodal points

#### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `m.f64.cardinalPoints(matrix, index_in, index_out)` returns `CardinalPoints`. Single precision: `m.f32.cardinalPoints(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('cardinal_points', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the system matrix. | All elements are finite. |
| `index_in` | `number` | none | index in front of the system. | Finite and above 0. |
| `index_out` | `number` | none | index behind the system. | Finite and above 0. |

**Result:** The power and the places of the focal, principal and nodal points. Type: `CardinalPoints`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `power` | 1/m | Power of the system. |
| `front_focal_point` | m | Place of the front focal point. |
| `back_focal_point` | m | Place of the back focal point. |
| `front_principal_point` | m | Place of the front principal point. |
| `back_principal_point` | m | Place of the back principal point. |
| `front_nodal_point` | m | Place of the front nodal point. |
| `back_nodal_point` | m | Place of the back nodal point. |

**Errors:** It throws `ParaxialError` when an input is not valid, or the system has no power (an afocal system has no finite points). Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.cardinalPoints(m.f64.thickLensMatrix(10, -10, 0.005, 1.5, 1), 1, 1)));
```

```text
{"power":9.916666666666666,"front_focal_point":-0.09915966386554621,"back_focal_point":0.09915966386554621,"front_principal_point":0.0016806722689075683,"back_principal_point":-0.0016806722689075683,"front_nodal_point":0.0016806722689075683,"back_nodal_point":-0.0016806722689075683}
```

**Method:** The points are read from the elements of the matrix and the two indices.

#### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `m.f64.systemImage(matrix, object_distance)` returns `Image`. Single precision: `m.f32.systemImage(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('system_image', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `Matrix` | none | the system matrix, from the object plane to the image plane. | All elements are finite. |
| `object_distance` | `number` | m | distance from the front of the system to the object, in metres. | Finite. |

**Result:** An image: its distance and its magnification. Type: `Image`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `distance` | m | Distance of the image from the system. |
| `magnification` | none | Magnification. A negative value means an inverted image. |

**Errors:** It throws `ParaxialError` when an input is not finite, or the image is at infinity. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemImage(m.f64.thinLens(0.1), 0.2)));
```

```text
{"distance":0.2,"magnification":-1}
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

#### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `m.f64.matrixFromCardinal(power, front_principal_point, back_principal_point, index_in, index_out)` returns `Matrix`. Single precision: `m.f32.matrixFromCardinal(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('matrix_from_cardinal', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1/m | the power of the system, in 1/m. | Finite and not 0. |
| `front_principal_point` | `number` | m | place of the front principal point, in metres. | Finite. |
| `back_principal_point` | `number` | m | place of the back principal point, in metres. | Finite. |
| `index_in` | `number` | none | index in front. | Finite and above 0. |
| `index_out` | `number` | none | index behind. | Finite and above 0. |

**Result:** A ray matrix. Type: `Matrix`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `a` | none | Row 1, column 1. |
| `b` | m | Row 1, column 2. |
| `c` | 1/m | Row 2, column 1. |
| `d` | none | Row 2, column 2. |

**Errors:** It throws `ParaxialError` when an input is not valid, the power is 0, or a result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.matrixFromCardinal(2, 0, 0, 1, 1)));
```

```text
{"a":1,"b":0,"c":-2,"d":1}
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### Seidel aberrations

#### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `m.f64.surfaceSeidel(curvature, index_before, index_after, marginal, chief)` returns `SeidelSums`. Single precision: `m.f32.surfaceSeidel(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('surface_seidel', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | `number` | 1/m | curvature of the surface, in 1/m. | Finite. |
| `index_before` | `number` | none | index before the surface, above 0. | As in the meaning. |
| `index_after` | `number` | none | index after the surface, above 0. | As in the meaning. |
| `marginal` | `Ray` | none | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. | Finite. |
| `chief` | `Ray` | none | the chief ray (a ray through the centre of the opening), as height and slope. | Finite. |

**Result:** The five Seidel sums for the surface. Type: `SeidelSums`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `spherical` | none | Spherical aberration sum. |
| `coma` | none | Coma sum. |
| `astigmatism` | none | Astigmatism sum. |
| `petzval` | none | Petzval (field curvature) sum. |
| `distortion` | none | Distortion sum. |

**Errors:** It throws `ParaxialError` when an input is not finite, an index is not above 0, or a sum is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.surfaceSeidel(10, 1, 1.5, { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 })));
```

```text
{"spherical":0.000002222222222222223,"coma":0.000002222222222222223,"astigmatism":0.000002222222222222223,"petzval":0.000003333333333333333,"distortion":0.0000055555555555555575}
```

**Method:** The third-order formulas of Seidel for a spherical surface.

#### `system_seidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:** `m.f64.systemSeidel(s, curvatures, indices, gaps, none, marginal, chief)` returns `SeidelSums`. Single precision: `m.f32.systemSeidel(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('system_seidel', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvatures` | `number[]` | 1/m | a list with the curvature of each surface, in 1/m. | Finite. |
| `indices` | `number[]` | none | a list with the index after each surface. | Above 0. |
| `gaps` | `number[]` | m | a list with the distance from each surface to the next one, in metres. | Finite. |
| `marginal` | `Ray` | none | the marginal ray at the first surface. | As in the meaning. |
| `chief` | `Ray` | none | the chief ray at the first surface. | As in the meaning. |

**Result:** The five Seidel sums for the whole system. Type: `SeidelSums`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `spherical` | none | Spherical aberration sum. |
| `coma` | none | Coma sum. |
| `astigmatism` | none | Astigmatism sum. |
| `petzval` | none | Petzval (field curvature) sum. |
| `distortion` | none | Distortion sum. |

**Errors:** It throws `ParaxialError` when the lists have lengths that do not fit, an input is not valid, or a sum is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.systemSeidel([10, -10], [1, 1.5, 1], [0.005], { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 })));
```

```text
{"spherical":0.000031735145543981476,"coma":-0.00001197386747685185,"astigmatism":0.000009050721064814816,"petzval":0.000006666666666666666,"distortion":6.675856481481501e-7}
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

#### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `m.f64.stopShiftSeidel(sums, e)` returns `SeidelSums`. Single precision: `m.f32.stopShiftSeidel(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('stop_shift_seidel', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sums` | `SeidelSums` | none | the five Seidel sums for the first stop place. | Finite. |
| `e` | `number` | none | the stop shift, a number without a unit. | Finite. |

**Result:** The five Seidel sums for the new stop place. Type: `SeidelSums`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `spherical` | none | Spherical aberration sum. |
| `coma` | none | Coma sum. |
| `astigmatism` | none | Astigmatism sum. |
| `petzval` | none | Petzval (field curvature) sum. |
| `distortion` | none | Distortion sum. |

**Errors:** It throws `ParaxialError` when an input is not finite, or a result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.stopShiftSeidel(m.f64.surfaceSeidel(10, 1, 1.5, { height: 0.01, slope: 0 }, { height: 0, slope: 0.1 }), 0.5)));
```

```text
{"spherical":0.000002222222222222223,"coma":0.000003333333333333334,"astigmatism":0.000005000000000000001,"petzval":0.000003333333333333333,"distortion":0.000012500000000000004}
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

#### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `m.f64.thinLensSeidel(power, lens_index, shape, position, height, lagrange)` returns `SeidelSums`. Single precision: `m.f32.thinLensSeidel(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('thin_lens_seidel', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | `number` | 1/m | power of the lens, in 1/m. | Finite and not 0. |
| `lens_index` | `number` | none | index of the glass. | Finite and above 1. |
| `shape` | `number` | none | the shape factor of the lens. | Finite. |
| `position` | `number` | none | the object position factor. | Finite. |
| `height` | `number` | m | marginal ray height at the lens, in metres. | Finite. |
| `lagrange` | `number` | none | the Lagrange invariant of the system. | Finite. |

**Result:** The five Seidel sums for the lens. Type: `SeidelSums`, a frozen object with these fields:

| Field | Unit | Meaning |
| --- | --- | --- |
| `spherical` | none | Spherical aberration sum. |
| `coma` | none | Coma sum. |
| `astigmatism` | none | Astigmatism sum. |
| `petzval` | none | Petzval (field curvature) sum. |
| `distortion` | none | Distortion sum. |

**Errors:** It throws `ParaxialError` when an input is not valid, or a sum is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.thinLensSeidel(10, 1.5, 0.5, 0, 0.01, 0.001)));
```

```text
{"spherical":0.000028333333333333332,"coma":0.000008333333333333334,"astigmatism":0.000009999999999999999,"petzval":0.000006666666666666666,"distortion":0}
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

#### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `m.f64.bestFormShape(lens_index, position)` returns `number`. Single precision: `m.f32.bestFormShape(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('best_form_shape', [...])`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lens_index` | `number` | none | index of the glass. | Finite and above 1. |
| `position` | `number` | none | the object position factor. | Finite. |

**Result:** The shape factor of the best lens. Type: `number`.

**Errors:** It throws `ParaxialError` when an input is not finite, `lens_index` is not above 1, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.bestFormShape(1.5, 0)));
```

```text
0
```

**Method:** The shape that sets the spherical sum to its smallest value.

### Laser modes

#### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Call:** `m.f64.hermiteGaussAmplitude(l, m, x, y, z, waist_radius, wavelength, index)` returns `Complex`. Single precision: `m.f32.hermiteGaussAmplitude(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('hermite_gauss_amplitude', [...])`. This function has no measured version: pass plain numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `number` | none | order across, a whole number. | 0 to 10000. |
| `m` | `number` | none | order up and down, a whole number. | 0 to 10000. |
| `x` | `number` | length | offset across. | Finite. |
| `y` | `number` | length | offset up and down. | Finite. |
| `z` | `number` | length | distance from the waist. | Finite. |
| `waist_radius` | `number` | length | the 1/e^2 intensity radius of the waist. | Finite and above 0. |
| `wavelength` | `number` | length | the vacuum wavelength. | Finite and above 0. |
| `index` | `number` | none | the refractive index. | Finite and above 0. |

**Result:** The field as `{ re, im }`, in 1 per length unit. The total power over a plane is 1. The time factor is exp(-i k z) with the plane wave left out, so the Gouy phase is plus.

**Errors:** It throws `ParaxialError` when an order is above 10000, `x`, `y` or `z` is not finite, `waist_radius`, `wavelength` or `index` is not finite or not above 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments, or an order that is not a whole number, throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.hermiteGaussAmplitude(1, 0, 0.0005, 0, 0, 1e-3, 1e-6, 1)));
```

```text
{"re":621.3931207538554,"im":0}
```

**Method:** A recurrence on scaled Hermite polynomials.

#### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Call:** `m.f64.hermiteGaussIntensity(l, m, x, y, z, waist_radius, wavelength, index)` returns `number`. Single precision: `m.f32.hermiteGaussIntensity(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('hermite_gauss_intensity', [...])`. This function has no measured version: pass plain numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `l` | `number` | none | order across, a whole number. | 0 to 10000. |
| `m` | `number` | none | order up and down, a whole number. | 0 to 10000. |
| `x` | `number` | length | offset across. | Finite. |
| `y` | `number` | length | offset up and down. | Finite. |
| `z` | `number` | length | distance from the waist. | Finite. |
| `waist_radius` | `number` | length | the 1/e^2 intensity radius of the waist. | Finite and above 0. |
| `wavelength` | `number` | length | the vacuum wavelength. | Finite and above 0. |
| `index` | `number` | none | the refractive index. | Finite and above 0. |

**Result:** The intensity, in 1 per length unit squared. Type: `number`.

**Errors:** It throws `ParaxialError` when an order is above 10000, `x`, `y` or `z` is not finite, `waist_radius`, `wavelength` or `index` is not finite or not above 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments, or an order that is not a whole number, throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.hermiteGaussIntensity(0, 0, 0, 0, 0, 1e-3, 1e-6, 1)));
```

```text
636619.7723675813
```

**Method:** The square of the size of the field.

#### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Call:** `m.f64.laguerreGaussAmplitude(p, l, r, phi, z, waist_radius, wavelength, index)` returns `Complex`. Single precision: `m.f32.laguerreGaussAmplitude(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('laguerre_gauss_amplitude', [...])`. This function has no measured version: pass plain numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | none | radial order, a whole number. | 0 to 10000. |
| `l` | `number` | none | signed azimuthal order, a whole number. | -10000 to 10000. |
| `r` | `number` | length | radius. | Finite and 0 or more. |
| `phi` | `number` | radian | angle. | Finite. |
| `z` | `number` | length | distance from the waist. | Finite. |
| `waist_radius` | `number` | length | the 1/e^2 intensity radius of the waist. | Finite and above 0. |
| `wavelength` | `number` | length | the vacuum wavelength. | Finite and above 0. |
| `index` | `number` | none | the refractive index. | Finite and above 0. |

**Result:** The field as `{ re, im }`, in 1 per length unit. The total power over a plane is 1. The time factor is exp(-i k z) with the plane wave left out, so the Gouy phase is plus.

**Errors:** It throws `ParaxialError` when an order is above 10000, `r` is not finite or is below 0, `phi` or `z` is not finite, `waist_radius`, `wavelength` or `index` is not finite or not above 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments, or an order that is not a whole number, throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.laguerreGaussAmplitude(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1)));
```

```text
{"re":301.8441385226945,"im":-92.70049118091593}
```

**Method:** A recurrence on scaled Laguerre polynomials.

#### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Call:** `m.f64.laguerreGaussIntensity(p, l, r, phi, z, waist_radius, wavelength, index)` returns `number`. Single precision: `m.f32.laguerreGaussIntensity(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('laguerre_gauss_intensity', [...])`. This function has no measured version: pass plain numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | `number` | none | radial order, a whole number. | 0 to 10000. |
| `l` | `number` | none | signed azimuthal order, a whole number. | -10000 to 10000. |
| `r` | `number` | length | radius. | Finite and 0 or more. |
| `phi` | `number` | radian | angle. | Finite. |
| `z` | `number` | length | distance from the waist. | Finite. |
| `waist_radius` | `number` | length | the 1/e^2 intensity radius of the waist. | Finite and above 0. |
| `wavelength` | `number` | length | the vacuum wavelength. | Finite and above 0. |
| `index` | `number` | none | the refractive index. | Finite and above 0. |

**Result:** The intensity, in 1 per length unit squared. Type: `number`.

**Errors:** It throws `ParaxialError` when an order is above 10000, `r` is not finite or is below 0, `phi` or `z` is not finite, `waist_radius`, `wavelength` or `index` is not finite or not above 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments, or an order that is not a whole number, throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.laguerreGaussIntensity(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1)));
```

```text
99703.26502569065
```

**Method:** The square of the size of the field.

#### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Call:** `m.f64.ellipticalGaussAmplitude(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)` returns `Complex`. Single precision: `m.f32.ellipticalGaussAmplitude(...)` takes the same arguments, rounds them to f32, computes in f32 and widens the result to JavaScript numbers. Also: `m.f64.call('elliptical_gauss_amplitude', [...])`. This function has no measured version: pass plain numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `x` | `number` | length | offset across. | Finite. |
| `y` | `number` | length | offset up and down. | Finite. |
| `z` | `number` | length | distance from the waist. | Finite. |
| `waist_x` | `number` | length | 1/e^2 intensity radius on the x axis. | Finite and above 0. |
| `waist_y` | `number` | length | 1/e^2 intensity radius on the y axis. | Finite and above 0. |
| `z0_x` | `number` | length | focus position on the x axis. | Finite. |
| `z0_y` | `number` | length | focus position on the y axis. | Finite. |
| `wavelength` | `number` | length | the vacuum wavelength. | Finite and above 0. |
| `index` | `number` | none | the refractive index. | Finite and above 0. |

**Result:** The field as `{ re, im }`, in 1 per length unit. The total power over a plane is 1. The time factor is exp(-i k z) with the plane wave left out, so the Gouy phase is plus.

**Errors:** It throws `ParaxialError` when `x`, `y`, `z`, `z0_x` or `z0_y` is not finite, a waist, `wavelength` or `index` is not finite or not above 0, or the result is not finite. Read `e.input` for the input field and `e.reason` for the cause, then correct that input. A wrong count of arguments, or an order that is not a whole number, throws the code `BAD_CALL`.

**Example:**

```js
console.log(JSON.stringify(m.f64.ellipticalGaussAmplitude(0.0005, 0, 0.2, 1e-3, 2e-3, 0, 0, 1e-6, 1)));
```

```text
{"re":439.23715756055043,"im":10.497092864120024}
```

**Method:** The product of two one-dimensional Gaussian factors, each with half of the Gouy phase.

## Measured inputs

Plain calls, shown in the sections above, do not change. This section is only for inputs that you measured and know with an uncertainty.

Give a measured input as a record `{ value, stdDev }` in place of a number. A record and a plain number can be mixed in any call, under the same function name. A plain number is exact (its deviation is 0). The result is then an object with `value`, `stdDev` and `gradient`, in the shape of the plain result, and the order of `gradient` is the order of the arguments. The `value` has the same bits as the plain call.

Here are the two calls side by side. The first is the plain call. The second is the same call with a measured object distance.

```js
const plain = m.f64.thinLensImage(0.1, 0.3);
const measured = m.f64.thinLensImage({ value: 0.1, stdDev: 0.001 }, 0.3);
console.log(JSON.stringify(plain));
console.log(JSON.stringify(measured.value), JSON.stringify(measured.stdDev));
```

```text
{"distance":0.15000000000000002,"magnification":-0.5000000000000001}
{"distance":0.15000000000000002,"magnification":-0.5000000000000001} {"distance":0.0022500000000000003,"magnification":0.0075000000000000015}
```

**The inputs are independent.** The standard deviation of the result is the square root of the sum of `(gradient[i] * stdDev[i])` squared, which is right only when the errors of the inputs do not depend on each other. If two inputs are correlated, use the `gradient` to get the variance yourself: the variance is the sum over all pairs of `gradient[i] * stdDev[i] * correlation[i][j] * gradient[j] * stdDev[j]`.

```js
const r = m.f64.rayleighRange({ value: 1e-3, stdDev: 1e-5 }, { value: 5e-7, stdDev: 1e-8 }, 1);
console.log(r.value, r.stdDev);
const u = [1e-5, 1e-8, 0];
const rho = [[1, 0.5, 0], [0.5, 1, 0], [0, 0, 1]]; // waist and wavelength have a correlation of 0.5
let variance = 0;
for (let i = 0; i < 3; i += 1) for (let j = 0; j < 3; j += 1) variance += r.gradient[i] * u[i] * rho[i][j] * r.gradient[j] * u[j];
console.log(Math.sqrt(variance));
```

```text
6.283185307179587 0.17771531752633468
0.12566370614359174
```

- A near limit: when the input is within two standard deviations of the edge of its range, or of a formula seam, the result has a `near_limit` entry in `warnings` and the wrapper calls `console.warn` with the name of the input.
- A jump: when a seam is too close for a safe estimate, an affected output is `null` and its reason is in `unavailable`. The other outputs stay usable. If every output is lost, the call throws `ParaxialError` with status 2.
- A bad deviation (negative, infinite or NaN) throws status 1 and `input` is the name of the field, for example `wavelength.stdDev`.
- An object of the RiceMath `Uncertain` kind is refused, because it can lose the correlation between inputs. Pass records and use the `gradient`.
- Integer arguments (such as the order `n` of `matrixPower`) are exact. `systemMatrix` and `systemSeidel` take lists and do not take measured inputs.
- `f.callMeasured(name, values, stdDevs)` is the shared calculation. It gives `{ outputs, gradient }` for values and deviations in the plain argument order.

## Errors

A core input error throws `ParaxialError`. It extends `Error` and has these properties:

- `status`: the number of the status.
- `code`: the name of the status.
- `input`: the name of the input that caused the error.
- `reason`: a short text that tells the cause.

| Status | Code | When it is thrown |
| --- | --- | --- |
| 0 | `OK` | Never thrown. The call worked. |
| 1 | `INVALID_INPUT` | An input is not valid. Read `input` and `reason`. |
| 2 | `NO_VALUE` | The inputs are valid, but the result has no finite value. |
| 3 | `NULL_POINTER` | A null pointer reached the module. It does not happen with the wrapper. |
| 4 | `PANIC` | A panic inside the module. |
| 100 | `BAD_CALL` | An unknown function name, a wrong count of arguments, a list above 16,777,216 values, or a whole-number argument that is not a whole number in range. |

The frozen `STATUS` object holds these numbers.
A panic in the module traps as a `WebAssembly.RuntimeError`, not as `ParaxialError`.

## Number types

Plain functions take JavaScript numbers. For example, `m.f64.gParameter(1, 0.5)` returns `0.5`.
The `F32` ending rounds every input with `Math.fround`, computes in single precision, and returns single precision numbers (including fields of results).
For example, `m.f64.gParameterF32(1, 0.5)` returns `0.5`. The existing `m.f32` functions also remain available.
Values outside single precision cause an error when they overflow the input or result.

The `Ratio` ending accepts a `bigint` or `{ num, den }` with bigint parts for each real scalar input, mixed in one call.
Both parts must fit signed 64-bit integers, and the denominator must be nonzero.
For example, `m.f64.gParameterRatio(1n, { num: 1n, den: 2n })` returns `{ num: 1n, den: 2n }`.
An exact form returns a reduced ratio; other forms return the plain result shape with numbers.
For example, `m.f64.propagationRatio({ num: 1n, den: 4n })` returns `{ a: 1, b: 0.25, c: 0, d: 1 }`.
A rounded form rejects an integer that cannot be held exactly as a JavaScript number, such as `9007199254740993n`.
Structure fields and integer order arguments keep their existing number types.
The `I64` ending is an alias of `Ratio` and also accepts mixed integers and ratios.
For example, `m.f64.gParameterI64(1n, 1n)` returns `{ num: 0n, den: 1n }`.
Suffix forms are available on both `m.f64` and `m.f32`; `Ratio` always uses the shared exact or f64 ratio method.

The following forms are absent because of the shared index or the present transport:

<!-- BEGIN NUMBER FORM EXCLUSIONS -->
`rayleigh_range_batch`: the present wasm binding has no plain entry.

`divergence_half_angle_batch`: the present wasm binding has no plain entry.

`batch_kernel`: the present wasm binding has no plain entry.

`transform_qRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`mode_overlapRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`round_trip_stabilityRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`round_trip_qRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`round_trip_gouyRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`composeRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`matrix_powerRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`system_matrixRatio`: the present C list binding has no exact-number array representation.

`trace_rayRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`determinantRatio`: ratio and integer: inputs are floating-point structures; no scalar exact-number input.

`elliptical_gauss_amplitudeRatio`: ratio and integer: generated nine-argument wrapper needs a lint exception, but the lint baseline may only shrink; uncertain: to do.

`system_seidelRatio`: the present C list binding has no exact-number array representation.
<!-- END NUMBER FORM EXCLUSIONS -->


- `f64` computes in binary64 (the JavaScript number type).
- `f32` rounds the inputs to f32, computes in f32 and widens the results to JavaScript numbers.
- All inputs are JavaScript numbers. A whole-number input (`m` and `n` of `gouyPhaseHermiteGauss`, `p` and `l` of `gouyPhaseLaguerreGauss`, `n` of `matrixPower`) must be a whole number in range.
- A result with one value is a `number`. A result with two unnamed values is a frozen array (`Pair`). Other results are frozen objects (`Matrix`, `Ray`, `Waist`, `Complex`, `Image`, `CardinalPoints`, `SeidelSums`). The file `paraxial.d.ts` declares them.
- The loaded module also has `version`, `exports`, `functionNames`, `f64` and `f32`.

## Accuracy

The module uses `libm` for transcendental functions, so the result bits are the same on every platform.
The tests compared 6,658 test rows, in both precisions, with the native Rust build. Each status, error field and result bit is equal. The largest difference to the Rust build is 0.
The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) compares the first 25 functions of the Rust core with mpmath at 60 digits.
The bound is |y − o| ≤ 16 eps scale, where y is the result and o is the reference. The value of eps is 2⁻⁵² for f64 and 2⁻²³ for f32. The scale includes input sensitivity.
The largest reported fractions of the bound are 0.927 (f64) and 0.770 (f32).
These are results for the test cases. They do not guarantee a uniform relative error.

## Release notes

- **0.1.1 (2026-12-12):** the first release of `@ricemath/paraxial` on npm. It runs the library as WebAssembly in Node and in browsers, with type declarations, `f64` and `f32`, and all functions of this page.
- **0.1.0 (2026-12-08):** Rust only. This package did not exist.
- **Unreleased:** plain-language pages for the library and for each function (this page).

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

This section is for maintainers. The full text is in [docs/wasm.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/wasm.md).

Layers: the crate `wasm/` (`ricemath-paraxial-wasm`) has a plain C ABI and no import (the import list is `[]`; no WASI). `wasm/js/paraxial.js` is the ES module wrapper. `wasm/js/paraxial.d.ts` holds the hand-written declarations. The wrapper computes nothing and has no table of function numbers: it finds a number by name in `functionNames`.

Rules:

- Use one module instance per thread. The argument, result and error buffers are shared by the calls of one instance. Finish a call and read its results before the next call.
- An argument list has at most 16,777,216 values. A longer list gives status 100 (`bad_call`).
- A panic traps as a `WebAssembly.RuntimeError`.
- Call order in the ABI: `rm_paraxial_wasm_args(count)`, write the values at the address, `rm_paraxial_wasm_call(function)` (or `rm_paraxial_wasm_call_f32`), read the status, then read `rm_paraxial_wasm_result_len()` values at `rm_paraxial_wasm_result_ptr()`. An address is valid until the next call that allocates.
- Function `system_seidel` (number 45) also accepts the explicit-length form `-1, nc, nn, ng, curvatures, indices, gaps, marginal, chief`. The original surface-count form and the named member stay supported.

Build, from the repository root, with Rust and Node 22:

```sh
rustup target add wasm32-unknown-unknown
cargo build --offline --locked -j 2 --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
```

The output is `target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm`. The gate copies it to `target/wasm/`.

Checks that the gate runs:

- `wasm/tests/check-types.mjs`: the exports, all `Functions` members and `call` against both precisions, and no dependency in the package.
- `wasm/tests/replay.mjs`: every status, detail field and result bit against the native stream of `wasm/examples/fixture_results.rs` (6,658 rows, both precisions, signed zero and NaN bits included). It rejects module imports.
- `wasm/tests/readme.mjs`: the sections, the links, and every example block of this page. It runs each example on the built module and compares the output with the text block after it.
- `wasm/js/example.mjs` against the block in `docs/wasm.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
