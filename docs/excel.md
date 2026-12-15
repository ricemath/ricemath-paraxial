# Excel Office.js add-in

## Status

The Office.js add-in is private; nothing in this add-in is published to npm or AppSource.
The five Office.js parts are complete: dispatch and errors, function wrappers, fixture replay,
metadata and runtime build, and this reference with a checked example. The native
[Excel XLL chain](excel-xll.md) follows as the alternative C-library binding.

## Functions

All names use the `PARAXIAL` namespace and double precision (`f64`) only.
Use one consistent length unit throughout each call (for example metres); curvatures and
powers use its reciprocal. Indices, matrix a/d and slopes are dimensionless; phases are radians.
Light travels toward increasing z. A slope is the slope in the medium, not index times slope.
Matrices are supplied as four cells `[a,b,c,d]` in row order. Rays are `[height,slope]`,
complex beam parameters `[re,im]`, and waists `[radius,position]`. Ranges flatten in row order.
Scalar results occupy one cell; array results spill, so leave the destination cells empty.

Arguments below are in formula order. The Rust column names the core function called through
wasm. Curvature is inverse radius, with zero for a flat surface. For stable two-mirror cavity
calls require `0 < g1*g2 < 1`, or the symmetric confocal limit `g1 = g2 = 0`.
Results of paraxial functions require small ray angles; the exact ray functions are identified
by `REAL_`. No glass catalog is bundled: supply indices and dispersion data yourself.

| Excel name | Arguments, units and ranges | Rust function | Result |
| --- | --- | --- | --- |
| `PARAXIAL.TRANSFORM_Q` | `m`: Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `q`: Beam [re,im] in the same length unit; finite parts, im positive. | `transform_q` | Beam [re,im] as one row, in the input length unit. |
| `PARAXIAL.WAIST_AFTER_SYSTEM` | `m`: Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `waist`: Input [radius,position], common length unit; radius positive, position finite.<br> `wavelength`: Finite positive vacuum wavelength, same length unit.<br> `index_in`: Finite positive input refractive index, dimensionless.<br> `index_out`: Finite positive output refractive index, dimensionless. | `waist_after_system` | Waist [radius,position] as one row, in the input length unit. |
| `PARAXIAL.MODE_OVERLAP` | `q1`: First [re,im], common length unit; finite parts, im positive.<br> `q2`: Second [re,im], common length unit; finite parts, im positive. | `mode_overlap` | Dimensionless power coupling. |
| `PARAXIAL.MODE_MATCHING_DISTANCES` | `waist_in`: Finite positive input waist radius, common length unit.<br> `waist_out`: Finite positive output waist radius, common length unit.<br> `focal_length`: Finite positive focal length, same length unit; at least pi*n*w1*w2/wavelength.<br> `wavelength`: Finite positive vacuum wavelength, same length unit.<br> `index`: Finite positive refractive index, dimensionless. | `mode_matching_distances` | Column of waist-to-lens and lens-to-waist distances, same length unit. |
| `PARAXIAL.CARDINAL_POINTS` | `m`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `index_in`: Finite positive input index, dimensionless.<br> `index_out`: Finite positive output index, dimensionless. | `cardinal_points` | One row [power,front_focal_point,back_focal_point,front_principal_point,back_principal_point,front_nodal_point,back_nodal_point]; power inverse length, points length. |
| `PARAXIAL.SYSTEM_IMAGE` | `m`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `object_distance`: Finite object distance, length; positive before the input plane. | `system_image` | One row [distance,magnification]; distance length, positive after output; magnification dimensionless. |
| `PARAXIAL.MATRIX_FROM_CARDINAL` | `power`: Finite nonzero power, inverse length.<br> `front_principal_point`: Finite front coordinate from input plane, length along light travel.<br> `back_principal_point`: Finite back coordinate from output plane, same length unit.<br> `index_in`: Finite positive input index, dimensionless.<br> `index_out`: Finite positive output index, dimensionless. | `matrix_from_cardinal` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.G_PARAMETER` | `length`: Finite positive mirror separation, common length unit.<br> `curvature`: Finite inverse length; zero is flat. | `g_parameter` | Dimensionless g parameter. |
| `PARAXIAL.CAVITY_WAIST` | `length`: Finite positive mirror separation, common length unit.<br> `curvature_1`: Finite first curvature, inverse length; zero is flat.<br> `curvature_2`: Finite second curvature, inverse length; zero is flat.<br> `wavelength`: Finite positive vacuum wavelength, common length unit. | `cavity_waist` | One row [radius,position], lengths; position measured from mirror 1 toward mirror 2. |
| `PARAXIAL.MIRROR_SPOT_RADII` | `length`: Finite positive mirror separation, common length unit.<br> `curvature_1`: Finite first curvature, inverse length; zero is flat.<br> `curvature_2`: Finite second curvature, inverse length; zero is flat.<br> `wavelength`: Finite positive vacuum wavelength, common length unit. | `mirror_spot_radii` | Column of radii at mirror 1 then mirror 2, lengths. |
| `PARAXIAL.GOUY_PHASE_ONE_PASS` | `length`: Finite positive mirror separation, common length unit.<br> `curvature_1`: Finite first curvature, inverse length; zero is flat.<br> `curvature_2`: Finite second curvature, inverse length; zero is flat. | `gouy_phase_one_pass` | One-pass Gouy phase, radians in [0,pi]. |
| `PARAXIAL.ROUND_TRIP_STABILITY` | `m`: Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | `round_trip_stability` | Dimensionless half-trace in (-1,1). |
| `PARAXIAL.ROUND_TRIP_Q` | `m`: Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | `round_trip_q` | One row [re,im], lengths; im positive. |
| `PARAXIAL.ROUND_TRIP_GOUY` | `m`: Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | `round_trip_gouy` | Round-trip phase, radians in [0,2*pi). |
| `PARAXIAL.RAYLEIGH_RANGE` | `waist_radius`: Finite positive 1/e^2 intensity waist radius, common length unit.<br> `wavelength`: Finite positive vacuum wavelength, common length unit.<br> `index`: Finite positive refractive index, dimensionless. | `rayleigh_range` | Rayleigh range, length. |
| `PARAXIAL.BEAM_RADIUS` | `waist_radius`: Finite positive 1/e^2 intensity waist radius, common length unit.<br> `rayleigh_range`: Finite positive Rayleigh range, common length unit.<br> `z`: Finite distance from waist along propagation, same length unit. | `beam_radius` | 1/e^2 intensity radius, length. |
| `PARAXIAL.WAVEFRONT_CURVATURE` | `rayleigh_range`: Finite positive Rayleigh range, common length unit.<br> `z`: Finite distance from waist along propagation, same length unit. | `wavefront_curvature` | Curvature 1/R, inverse length. |
| `PARAXIAL.GOUY_PHASE` | `rayleigh_range`: Finite positive Rayleigh range, common length unit.<br> `z`: Finite distance from waist along propagation, same length unit. | `gouy_phase` | Gouy phase, radians. |
| `PARAXIAL.DIVERGENCE_HALF_ANGLE` | `waist_radius`: Finite positive 1/e^2 intensity waist radius, common length unit.<br> `wavelength`: Finite positive vacuum wavelength, common length unit.<br> `index`: Finite positive refractive index, dimensionless. | `divergence_half_angle` | Divergence half-angle, radians; valid for small angles. |
| `PARAXIAL.WAIST_FROM_BEAM` | `beam_radius`: Finite positive 1/e^2 intensity radius, common length unit.<br> `curvature`: Finite inverse length; zero is flat.<br> `wavelength`: Finite positive vacuum wavelength, common length unit.<br> `index`: Finite positive refractive index, dimensionless. | `waist_from_beam` | One row [radius,position], lengths; position is waist minus measurement plane. |
| `PARAXIAL.RAYLEIGH_RANGE_M2` | `waist_radius`: Finite positive 1/e^2 intensity waist radius, common length unit.<br> `wavelength`: Finite positive vacuum wavelength, common length unit.<br> `index`: Finite positive refractive index, dimensionless.<br> `m2`: Finite beam quality factor at least one, dimensionless. | `rayleigh_range_m2` | Rayleigh range, length. |
| `PARAXIAL.DIVERGENCE_HALF_ANGLE_M2` | `waist_radius`: Finite positive 1/e^2 intensity waist radius, common length unit.<br> `wavelength`: Finite positive vacuum wavelength, common length unit.<br> `index`: Finite positive refractive index, dimensionless.<br> `m2`: Finite beam quality factor at least one, dimensionless. | `divergence_half_angle_m2` | Divergence half-angle, radians; valid for small angles. |
| `PARAXIAL.GOUY_PHASE_HERMITE_GAUSS` | `rayleigh_range`: Finite positive Rayleigh range, common length unit.<br> `z`: Finite distance from waist along propagation, same length unit.<br> `m`: Whole mode order, dimensionless, 0 to 4294967295.<br> `n`: Whole mode order, dimensionless, 0 to 4294967295. | `gouy_phase_hermite_gauss` | Mode Gouy phase, radians. |
| `PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS` | `rayleigh_range`: Finite positive Rayleigh range, common length unit.<br> `z`: Finite distance from waist along propagation, same length unit.<br> `p`: Whole radial order, dimensionless, 0 to 4294967295.<br> `l`: Whole azimuthal order, dimensionless, -2147483648 to 2147483647. | `gouy_phase_laguerre_gauss` | Mode Gouy phase, radians. |
| `PARAXIAL.THICK_LENS_MATRIX` | `curvature_1`: Finite first curvature, inverse length; zero is flat.<br> `curvature_2`: Finite second curvature, inverse length; zero is flat.<br> `thickness`: Finite nonnegative thickness, common length unit.<br> `lens_index`: Finite positive lens index, dimensionless.<br> `medium_index`: Finite positive surrounding index, dimensionless. | `thick_lens_matrix` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.THICK_LENS_FOCAL_LENGTH` | `curvature_1`: Finite first curvature, inverse length; zero is flat.<br> `curvature_2`: Finite second curvature, inverse length; zero is flat.<br> `thickness`: Finite nonnegative thickness, common length unit.<br> `lens_index`: Finite positive lens index, dimensionless.<br> `medium_index`: Finite positive surrounding index, dimensionless. | `thick_lens_focal_length` | Effective focal length, length; negative for diverging lenses. |
| `PARAXIAL.THIN_LENS_IMAGE` | `focal_length`: Finite nonzero focal length, common length unit.<br> `object_distance`: Finite object distance, length; positive before the input plane. | `thin_lens_image` | One row [distance,magnification]; distance length, positive behind lens; magnification dimensionless. |
| `PARAXIAL.ABBE_NUMBER` | `index_d`: Finite positive refractive index, dimensionless.<br> `index_f`: Finite positive refractive index, dimensionless.<br> `index_c`: Finite positive refractive index, dimensionless. Must differ from index_f. | `abbe_number` | Dimensionless Abbe number. |
| `PARAXIAL.PARTIAL_DISPERSION` | `index_short`: Finite positive refractive index, dimensionless.<br> `index_long`: Finite positive refractive index, dimensionless.<br> `index_f`: Finite positive refractive index, dimensionless.<br> `index_c`: Finite positive refractive index, dimensionless. Must differ from index_f. | `partial_dispersion` | Dimensionless partial dispersion. |
| `PARAXIAL.AXIAL_COLOUR` | `focal_length`: Finite nonzero focal length, length.<br> `abbe`: Finite nonzero Abbe number, dimensionless. | `axial_colour` | Axial colour, same length unit. |
| `PARAXIAL.ACHROMAT_POWERS` | `power`: Finite nonzero total power, inverse length.<br> `abbe_1`: Finite nonzero Abbe number, dimensionless.<br> `abbe_2`: Finite nonzero Abbe number, dimensionless; differs from abbe_1. | `achromat_powers` | Column of first and second powers, inverse length. |
| `PARAXIAL.SECONDARY_SPECTRUM` | `focal_length`: Finite nonzero focal length, length.<br> `partial_1`: Finite partial dispersion, dimensionless.<br> `abbe_1`: Finite nonzero Abbe number, dimensionless.<br> `partial_2`: Finite partial dispersion, dimensionless.<br> `abbe_2`: Finite nonzero Abbe number, dimensionless; differs from abbe_1. | `secondary_spectrum` | Secondary spectrum, same length unit. |
| `PARAXIAL.PROPAGATION` | `distance`: Finite signed distance, length. | `propagation` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.THIN_LENS` | `focal_length`: Finite nonzero focal length, length; negative for diverging. | `thin_lens` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.CURVED_MIRROR` | `curvature`: Finite curvature, inverse length; zero is flat. Positive for concave. | `curved_mirror` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.CURVED_INTERFACE` | `curvature`: Finite curvature, inverse length; zero is flat. Positive for centre after surface.<br> `index_before`: Finite positive refractive index, dimensionless.<br> `index_after`: Finite positive refractive index, dimensionless. | `curved_interface` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.COMPOSE` | `second`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `first`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | `compose` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.GRIN_MEDIUM` | `length`: Finite signed medium length, length.<br> `gradient`: Finite nonnegative gradient, inverse length. | `grin_medium` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.MATRIX_POWER` | `m`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `n`: Integer pass count in [0,4294967295], dimensionless. | `matrix_power` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.SYSTEM_MATRIX` | `elements`: Finite matrices [a,b,c,d] in row order; a,d dimensionless, b length, c inverse length. | `system_matrix` | One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. |
| `PARAXIAL.TRACE_RAY` | `m`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.<br> `ray`: Finite [height,slope]; height length, slope dimensionless. | `trace_ray` | One row [height,slope]; height length, slope dimensionless. |
| `PARAXIAL.REAL_REFRACT` | `curvature`: Finite curvature, inverse length; zero is flat. Positive for centre after surface.<br> `index_before`: Finite positive refractive index, dimensionless.<br> `index_after`: Finite positive refractive index, dimensionless.<br> `ray`: Finite [height,slope]; height length, slope dimensionless. Slope is tan U, with \|U\| < pi/2. | `real_refract` | One row [height,slope]; height length, slope dimensionless. |
| `PARAXIAL.REAL_TRANSFER` | `distance`: Finite signed axial distance, length.<br> `ray`: Finite [height,slope]; height length, slope dimensionless. Slope is tan U. | `real_transfer` | One row [height,slope]; height length, slope dimensionless. |
| `PARAXIAL.DETERMINANT` | `m`: Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | `determinant` | Dimensionless determinant. |
| `PARAXIAL.SURFACE_SEIDEL` | `curvature`: Finite curvature, inverse length; zero is flat.<br> `index_before`: Finite positive refractive index, dimensionless.<br> `index_after`: Finite positive refractive index, dimensionless.<br> `marginal`: Finite [height,slope]; height length, slope dimensionless. Before refraction.<br> `chief`: Finite [height,slope]; height length, slope dimensionless. Before refraction. | `surface_seidel` | One row [spherical,coma,astigmatism,petzval,distortion], all length. |
| `PARAXIAL.SYSTEM_SEIDEL` | `curvatures`: Finite curvatures, inverse length; s surfaces.<br> `indices`: Finite positive indices, dimensionless; s+1 values.<br> `gaps`: Finite signed gaps, length; max(s-1,0) values.<br> `marginal`: Finite [height,slope]; height length, slope dimensionless. Before surface 1.<br> `chief`: Finite [height,slope]; height length, slope dimensionless. Before surface 1. | `system_seidel` | One row [spherical,coma,astigmatism,petzval,distortion], all length. |
| `PARAXIAL.STOP_SHIFT_SEIDEL` | `sums`: Finite [spherical,coma,astigmatism,petzval,distortion], all length.<br> `e`: Finite stop shift factor, dimensionless. | `stop_shift_seidel` | One row [spherical,coma,astigmatism,petzval,distortion], all length. |
| `PARAXIAL.THIN_LENS_SEIDEL` | `power`: Finite nonzero power, inverse length.<br> `lens_index`: Finite refractive index greater than one, dimensionless.<br> `shape`: Finite (c1+c2)/(c1-c2), dimensionless.<br> `position`: Finite (u+u')/(u-u'), dimensionless.<br> `height`: Finite marginal height, length.<br> `lagrange`: Finite invariant n*(h*ubar-hbar*u), length. | `thin_lens_seidel` | One row [spherical,coma,astigmatism,petzval,distortion], all length. |
| `PARAXIAL.BEST_FORM_SHAPE` | `lens_index`: Finite refractive index greater than one, dimensionless.<br> `position`: Finite (u+u')/(u-u'), dimensionless. | `best_form_shape` | Dimensionless stationary shape. |

## Errors

| Condition | Cell | Hover message |
| --- | --- | --- |
| Core invalid input (kind 1), including nonfinite values and invalid domains | `#NUM!` | `field: reason` from the core |
| Core no value (kind 2), such as an unstable cavity or image at infinity | `#NUM!` | `field: reason` from the core |
| Bad call (100), including a fractional or out-of-range integer mode order, or another mapped status | `#VALUE!` | `field: reason` from the wrapper |

The error kind is the low byte of the C ABI status; the remaining bits can encode the argument
position. `engine.ts` maps it to a cell error, and `register.ts` constructs a
`CustomFunctions.Error`. Hover over the error cell to see its message. A missing field gives
a leading colon. `#N/A` is supported by the runtime error factory but no current core status
maps to it. Unexpected JavaScript errors and wasm traps propagate rather than becoming a
mapped numeric error. The Node example uses the default Error factory to print the same code
and message without an Excel host.

## How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and `register.js`;
after `Office.onReady`, registration fetches the wasm module, calls `setEngine`, installs the
Excel error factory, and associates each exported function with its uppercase id.
The manifest selects the namespace `PARAXIAL` and a long-lived shared runtime.
`excel/generated/functions.json` is generated from the wrappers' `@customfunction`, `@param`
and `@returns` JSDoc by `excel/tools/addin.mjs`. Reserved ABI members are excluded.

The TypeScript wrappers reshape cell ranges and results; Rust computes the numeric results.
The JavaScript wrapper in `wasm/js/paraxial.js` calls the Rust wasm exports, using the core
crate and `libm`. The gate replays generated fixtures through Excel's wrappers and compares
successful values bit for bit with the native Rust fixture-results producer. No numeric
formula is reimplemented in Office.js. Use a module instance sequentially: its call buffers
are shared. See [the wasm ABI and wrapper](wasm.md) for details.

## Build and sideload

These are **owner steps**, not sideload operations run by the gate. Use Node 22 or later,
Rust with `wasm32-unknown-unknown`, and TypeScript on PATH. Build the wasm artifact first
(the gate also builds and copies it):

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm target/wasm/ricemath_paraxial_wasm.wasm
node excel/tools/addin.mjs build target/excel/dist
```

Serve `target/excel/dist` as the web root over HTTPS on `localhost:3000`, using a trusted
local development certificate. The manifest URLs are placeholders, not a hosted service.
They point to `/excel/src/functions.html`, `/excel/src/register.js`, and
`/excel/generated/functions.json`; the wasm module sits beside `register.js`, and the wrapper
is under `/wasm/js/`. Keep that directory layout. In an Excel host supporting custom functions
and shared runtime, choose **Insert > Add-ins > Upload My Add-in** and select
`target/excel/dist/excel/manifest.xml`. Then enter a formula from the example below.

The gate checks local manifest paths and resources. The online
`office-addin-manifest validate target/excel/dist/excel/manifest.xml` is a separate owner check;
it is not run by the gate. Test the actual host and certificate as part of owner sideload
validation before distribution. No publish or AppSource submission is part of this build.

## Lint and tests

Install host tools once as an owner step (never as part of the gate):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

The default prefix is `~/.local/share/ricemath-js-tools`; `RICEMATH_JS_TOOLS` can select another
prefix. Put its `node_modules/.bin` on PATH. The package has no runtime dependencies and uses
only erasable TypeScript. Run the full offline project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Excel steps check `functions.json` against JSDoc, run strict TypeScript checks for sources
and tests, scan lint exceptions, run strict typescript-eslint and Prettier, check the manifest,
run every `excel/tests/*.test.ts` under Node over the wasm module, and build the add-in.
Required tools must be installed; a successful gate ends with `GATE GREEN`.
The only lint exception syntax is `// eslint-disable-next-line <rule> -- <reason>` on the
smallest affected line. Keep all Excel files Prettier clean.

To run just the checked document example and its tests after building the wasm artifact:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_paraxial_wasm.wasm
RICEMATH_PARAXIAL_WASM="$PWD/target/wasm/ricemath_paraxial_wasm.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

`docs.test.ts` checks every metadata id and argument, the sections, the source block, and each
output line. A changed output line fails with its line number. These tests need no Excel host.

## Example

The complete source is [excel/examples/example.ts](../excel/examples/example.ts).
The first argument is the wasm module path. Five formulas cover matrix, Gaussian beam,
q transformation, cavity, and lens calls, followed by two error cells. Numeric values are
printed with 12 significant digits. Array entries show spilled cells in order. Formula
separators below use the English Excel locale; adapt them for your Excel locale.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Result (12 significant digits; spilled rows separated by ;)
=PARAXIAL.PROPAGATION(0.5) | 1.00000000000, 0.500000000000, 0.00000000000, 1.00000000000
=PARAXIAL.RAYLEIGH_RANGE(0.001,0.000001,1) | 3.14159265359
=PARAXIAL.TRANSFORM_Q({1,0,-2,1},{0,1}) | -0.400000000000, 0.200000000000
=PARAXIAL.CAVITY_WAIST(0.5,1,1,0.0000006328) | 0.000295330715056, 0.250000000000
=PARAXIAL.THIN_LENS_IMAGE(0.5,1.5) | 0.750000000000, -0.500000000000
=PARAXIAL.THIN_LENS(0) | #NUM! (focal_length: must not be 0)
=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(1,1,0.5,0) | #VALUE! (: mode order out of range)
```

```ts
// Print the same cells as the documented Excel formulas, using the f64 wasm engine.
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine } from "../src/engine.ts";
import {
  propagation,
  rayleigh_range,
  transform_q,
  cavity_waist,
  thin_lens_image,
  thin_lens,
  gouy_phase_hermite_gauss,
} from "../src/functions.ts";

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const result = evaluate();
    const value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(", "),
            )
            .join("; ");
    console.log(`${formula} | ${value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    console.log(`${formula} | ${String(error.code)} (${error.message})`);
  }
}

export async function main(module: string): Promise<void> {
  setEngine(await load(await readFile(module)));
  console.log("Formula | Result (12 significant digits; spilled rows separated by ;)");
  cell("=PARAXIAL.PROPAGATION(0.5)", (): number[][] => propagation(0.5));
  cell("=PARAXIAL.RAYLEIGH_RANGE(0.001,0.000001,1)", (): number => rayleigh_range(0.001, 1e-6, 1));
  cell("=PARAXIAL.TRANSFORM_Q({1,0,-2,1},{0,1})", (): number[][] =>
    transform_q([[1, 0, -2, 1]], [[0, 1]]),
  );
  cell("=PARAXIAL.CAVITY_WAIST(0.5,1,1,0.0000006328)", (): number[][] =>
    cavity_waist(0.5, 1, 1, 632.8e-9),
  );
  cell("=PARAXIAL.THIN_LENS_IMAGE(0.5,1.5)", (): number[][] => thin_lens_image(0.5, 1.5));
  cell("=PARAXIAL.THIN_LENS(0)", (): number[][] => thin_lens(0));
  cell("=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(1,1,0.5,0)", (): number =>
    gouy_phase_hermite_gauss(1, 1, 0.5, 0),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const module = process.argv[2];
  if (!module) throw new Error("Usage: node excel/examples/example.ts <wasm module>");
  await main(module);
}
```
