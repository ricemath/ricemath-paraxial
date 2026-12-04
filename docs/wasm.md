# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | `wasm/` crate, call exports, 24 calls (beam, cardinal, cavity, gaussian), this file | written |
| 2 | the other 25 calls (lens, matrix, seidel) | written |
| 3 | JavaScript wrapper | done |
| 4 | gate step: types check and fixture replay | done |
| 5 | document and example | open |

## Module ABI

The module `wasm/` (crate `ricemath-paraxial-wasm`, not published) has a plain C ABI and no import.
Argument and result lists are f64 values in module memory. The f32 call rounds each float
argument to f32 and gives the result as f64.

Exports:

| Export | Meaning |
| --- | --- |
| `rm_paraxial_wasm_args(count) -> u32` | set the argument list to `count` zeros; give its address (0 if `count` is above 16777216) |
| `rm_paraxial_wasm_call(function) -> i32` | call in f64; give the status |
| `rm_paraxial_wasm_call_f32(function) -> i32` | call in f32; give the status |
| `rm_paraxial_wasm_result_ptr() -> u32` | address of the result list |
| `rm_paraxial_wasm_result_len() -> u32` | number of result values (0 after an error) |
| `rm_paraxial_wasm_error_ptr() -> u32` | address of the detail struct (layout of `RmParaxialErrorDetail`, `docs/c-api.md`) |
| `rm_paraxial_wasm_function_count() -> u32` | number of functions (49) |
| `rm_paraxial_wasm_function_name(function) -> u32` | address of a NUL-terminated name; 0 if unknown |
| `rm_paraxial_wasm_status_name(status) -> u32` | address of a NUL-terminated status name |
| `rm_paraxial_wasm_version() -> u32` | address of a NUL-terminated version |

Call order: `args(count)`, write the values at the address, `call(function)`, read the status,
then read `result_len` values at `result_ptr`. Call `args` again after a call that grew memory:
an address is valid until the next call that allocates.

Record layout: a result struct gives its fields in field order. A matrix is `a, b, c, d`; a
complex number is `re, im`; a waist is `radius, position`. An image is `distance, magnification`.
Cardinal points are `power, front_focal_point, back_focal_point, front_principal_point,
back_principal_point, front_nodal_point, back_nodal_point`.

Status codes: 0 is success. A core error gives the code of the C library (`docs/c-api.md`: kind in
the low byte, one-based argument position times 256). 100 (`RM_PARAXIAL_WASM_BAD_CALL`, name
`bad_call`) is a wrong argument count, an unknown function number, a list above 16777216 values,
or an integer argument (`m`, `n`, `p`, `l`) that is not a whole number in range. A function
number that a later part adds also gives 100 until that part.

Function numbers (numbers 0 to 24 are the C library order; part 1 gives calls for the rows marked):

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `propagation` | distance | matrix (4) |
| 1 | `thin_lens` | focal_length | matrix (4) |
| 2 | `curved_mirror` | curvature | matrix (4) |
| 3 | `curved_interface` | curvature, index_before, index_after | matrix (4) |
| 4 | `compose` | second (4), first (4) | matrix (4) |
| 5 | `trace_ray` | matrix (4), ray (2) | ray (2) |
| 6 | `determinant` | matrix (4) | 1 |
| 7 | `rayleigh_range` | waist_radius, wavelength, index | 1 |
| 8 | `beam_radius` | waist_radius, rayleigh_range, z | 1 |
| 9 | `wavefront_curvature` | rayleigh_range, z | 1 |
| 10 | `gouy_phase` | rayleigh_range, z | 1 |
| 11 | `divergence_half_angle` | waist_radius, wavelength, index | 1 |
| 12 | `waist_from_beam` | beam_radius, curvature, wavelength, index | waist (2) |
| 13 | `transform_q` | matrix (4), q (2) | complex (2) |
| 14 | `waist_after_system` | matrix (4), waist (2), wavelength, index_in, index_out | waist (2) |
| 15 | `g_parameter` | length, curvature | 1 |
| 16 | `cavity_waist` | length, curvature_1, curvature_2, wavelength | waist (2) |
| 17 | `gouy_phase_one_pass` | length, curvature_1, curvature_2 | 1 |
| 18 | `thick_lens_matrix` | curvature_1, curvature_2, thickness, lens_index, medium_index | matrix (4) |
| 19 | `thick_lens_focal_length` | curvature_1, curvature_2, thickness, lens_index, medium_index | 1 |
| 20 | `thin_lens_image` | focal_length, object_distance | image (2) |
| 21 | `cardinal_points` | matrix (4), index_in, index_out | 7 |
| 22 | `surface_seidel` | curvature, index_before, index_after, marginal (2), chief (2) | sums (5) |
| 23 | `mirror_spot_radii` | length, curvature_1, curvature_2, wavelength | 2 |
| 24 | `system_matrix` | elements: 4 values each, any number | matrix (4) |
| 25 | `mode_overlap` | q1 (2), q2 (2) | 1 |
| 26 | `mode_matching_distances` | waist_in, waist_out, focal_length, wavelength, index | 2 |
| 27 | `system_image` | matrix (4), object_distance | image (2) |
| 28 | `matrix_from_cardinal` | power, front_principal_point, back_principal_point, index_in, index_out | matrix (4) |
| 29 | `round_trip_stability` | matrix (4) | 1 |
| 30 | `round_trip_q` | matrix (4) | complex (2) |
| 31 | `round_trip_gouy` | matrix (4) | 1 |
| 32 | `rayleigh_range_m2` | waist_radius, wavelength, index, m2 | 1 |
| 33 | `divergence_half_angle_m2` | waist_radius, wavelength, index, m2 | 1 |
| 34 | `gouy_phase_hermite_gauss` | rayleigh_range, z, m, n | 1 |
| 35 | `gouy_phase_laguerre_gauss` | rayleigh_range, z, p, l | 1 |
| 36 | `abbe_number` | index_d, index_f, index_c | 1 |
| 37 | `partial_dispersion` | index_short, index_long, index_f, index_c | 1 |
| 38 | `axial_colour` | focal_length, abbe | 1 |
| 39 | `achromat_powers` | power, abbe_1, abbe_2 | 2 |
| 40 | `secondary_spectrum` | focal_length, partial_1, abbe_1, partial_2, abbe_2 | 1 |
| 41 | `grin_medium` | length, gradient | matrix (4) |
| 42 | `matrix_power` | matrix (4), n | matrix (4) |
| 43 | `real_refract` | curvature, index_before, index_after, ray (2) | ray (2) |
| 44 | `real_transfer` | distance, ray (2) | ray (2) |
| 45 | `system_seidel` | s, curvatures (s), indices (s + 1), gaps (s - 1, none for s = 0), marginal (2), chief (2) | sums (5) |
| 46 | `stop_shift_seidel` | sums (5), e | sums (5) |
| 47 | `thin_lens_seidel` | power, lens_index, shape, position, height, lagrange | sums (5) |
| 48 | `best_form_shape` | lens_index, position | 1 |

A ray is `height, slope`. Seidel sums are `spherical, coma, astigmatism, petzval, distortion`.
Numbers 24 and 45 take a list: a wrong count of values gives 100.

Every number 0 to 48 has a call.

## JavaScript wrapper

`wasm/js/paraxial.js` is an ES module for Node 22 and browsers (no `require`, no import, no network).
`wasm/js/paraxial.d.ts` has the hand-written declarations; `wasm/js/package.json` is private
(`@ricemath/paraxial`, `MIT OR Apache-2.0`, no dependency). The wrapper computes nothing.

Exports:

| Export | Meaning |
| --- | --- |
| `STATUS` | frozen: `OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NULL_POINTER` 3, `PANIC` 4, `BAD_CALL` 100 |
| `ParaxialError` | `extends Error`; `status`, `code` (status name), `input` (detail field), `reason` |
| `load(source)` | async; `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`; gives `version`, `exports`, `functionNames`, `f64`, `f32` |

A function number is found by its name in `functionNames`; the wrapper has no table of numbers.
`f64` and `f32` each have `call(name, args)` and one camelCase member per function. The member
takes the arguments of the table above in order; a number, an array or a result object is
flattened into the list. A single object with the argument names as keys also works. A result
struct becomes a frozen object with the field names of the Rust struct; a result with one value is
a number, and a result with two unnamed values is a frozen array. An unknown name throws status
100 with no call to the module. A core error throws `ParaxialError` with the C code, the detail
field and the reason; a refused call throws status 100 (`bad_call`).

Members (name: function): `propagation`, `thinLens` (`thin_lens`), `curvedMirror`, `curvedInterface`,
`compose`, `traceRay`, `determinant`, `rayleighRange`, `beamRadius`, `wavefrontCurvature`,
`gouyPhase`, `divergenceHalfAngle`, `waistFromBeam`, `transformQ`, `waistAfterSystem`,
`gParameter`, `cavityWaist`, `gouyPhaseOnePass`, `thickLensMatrix`, `thickLensFocalLength`,
`thinLensImage`, `cardinalPoints`, `surfaceSeidel`, `mirrorSpotRadii`, `systemMatrix`,
`modeOverlap`, `modeMatchingDistances`, `systemImage`, `matrixFromCardinal`,
`roundTripStability`, `roundTripQ`, `roundTripGouy`, `rayleighRangeM2`, `divergenceHalfAngleM2`,
`gouyPhaseHermiteGauss`, `gouyPhaseLaguerreGauss`, `abbeNumber`, `partialDispersion`,
`axialColour`, `achromatPowers`, `secondarySpectrum`, `grinMedium`, `matrixPower`, `realRefract`,
`realTransfer`, `systemSeidel` (curvatures, indices, gaps, marginal, chief; `s` comes from the
length of `curvatures`), `stopShiftSeidel`, `thinLensSeidel`, `bestFormShape`.

```js
import { readFileSync } from 'node:fs';
import { load, ParaxialError } from './wasm/js/paraxial.js';

const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm'));
console.log(m.f64.thinLens(0.5)); // { a: 1, b: 0, c: -2, d: 1 }
try { m.f64.thinLens(0); } catch (e) { console.log(e instanceof ParaxialError, e.code, e.input); }
```

## Tests and proof of equal bits

Given Node and the `wasm32-unknown-unknown` target, running `tools/gate.sh` builds the module
in release mode and copies it to `target/wasm/`. `wasm/tests/check-types.mjs` checks the
JavaScript value exports against the declarations, all `Functions` members (including `call`)
against both runtime precisions, and the private package's lack of dependencies.

`wasm/examples/fixture_results.rs` includes all 20 fixture files and checks each row's success
or core error before emitting it. Each tab-separated `R` record contains precision, function
number, source case, arguments, results, status and detail field. Argument and result lists use
semicolon-separated, 16-digit binary64 hex words (`-` for an empty list); f32 results are widened
to binary64, as in the ABI. The final `END <count>` records the number of rows.

`wasm/tests/replay.mjs` rejects module imports and compares every status, detail field and result
bit with the native stream, including signed zero and NaN bits. It requires `END` to match and
every function to occur in both precisions, reports at most 20 differing rows, and checks three
named members against `call`. The replay covers 6658 rows. Missing Node or the target prints
`SKIPPED:`; all other gate checks still run.

The exporter flushes stdout explicitly so a failed write exits with an error. The replay
rejects malformed function numbers and statuses, an invalid or mismatched `END` count,
and missing functions in either precision. Failure probes remove a `Functions` member and
swap the `gouy_phase` arguments only for wasm32: the declaration check and fixture replay
must fail, respectively. Restore both changes before running the gate.

Function 45 also accepts `-1, nc, nn, ng, curvatures (nc), indices (nn), gaps (ng), marginal (2),
chief (2)`. Explicit lengths let malformed list fixtures reach core validation. The original
surface-count encoding and the named JavaScript member remain supported. The native unit test
`explicit_seidel_lengths_preserve_legacy_and_core_errors` checks both precisions and encodings.

The acceptance checks are:

- Given Node and the target, when the gate runs, then `wasm/tests/check-types.mjs` reports
  matching exports and members, and `wasm/tests/replay.mjs` reports equal bits for every row.
- Given the native example, when it runs, then it emits one `R` record per included fixture
  row and a matching `END` count; `wasm/tests/replay.mjs` checks the count and function coverage.
- Given a removed declaration member or a wasm32-only argument swap, when the corresponding
  script runs, then it exits with failure. These temporary mutations must be restored.
- Given missing Node or the target, when the gate reaches the WebAssembly step, then it prints
  `SKIPPED:` and continues to the remaining checks and final `GATE GREEN`.
