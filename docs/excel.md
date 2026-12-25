# ricemath-paraxial for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

Not in this language: rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## About

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This page covers Excel. In Excel, each function is a worksheet function in the `PARAXIAL` name space. You type it in a cell, for example `=PARAXIAL.THIN_LENS_IMAGE(0.1, 0.2)`.

The optical axis is the line through the centres of the lenses and mirrors.
A ray has a height from this line and a slope (height change per unit distance).
A refractive index tells how much a medium slows light; vacuum has index 1.
Curvature is one divided by the radius of a surface; a flat surface has curvature 0.
A Gaussian beam has its greatest brightness at its centre.
Its waist is its narrowest place.
Its radius is measured where brightness falls to about 13.5 percent of the centre value.
The beam parameter `q` stores the beam size and wavefront curvature in two numbers.
The Gouy phase is the extra phase change as the beam passes its waist.
A radian is a unit of angle; a half turn is pi radians.
A Seidel sum measures one of five image errors for rays near the optical axis.

## Install

The add-in is not in AppSource. You build it from a checkout of this repository: `https://github.com/ricemath/ricemath-paraxial`. Nothing is published to npm.

- **Supported:** an Excel that supports Office.js custom functions with a shared runtime (Excel on the web, Microsoft 365 for Windows and Mac). The add-in does its sums with a WebAssembly module, so it uses 64-bit floating-point numbers (`f64`) only.
- **You need:** Node 22 or newer, Rust with the `wasm32-unknown-unknown` target, and TypeScript on your path.
- **Office.js add-in or XLL:** an Office.js add-in is a small web page that Excel loads. It works on the web and on the desktop, and it does not need a Windows-only file. An XLL is a native Windows file that Excel loads as an add-in. It is the second route. It uses the C library and works on Windows desktop Excel only. See [the XLL page](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md). This page covers the Office.js add-in.

Build the add-in. Run this from the root of the checkout:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-paraxial-wasm --target wasm32-unknown-unknown
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_paraxial_wasm.wasm target/wasm/ricemath_paraxial_wasm.wasm
node excel/tools/addin.mjs build target/excel/dist
```

Then serve `target/excel/dist` as a web site over HTTPS at `localhost:3000`. Use a trusted local certificate. In Excel, choose **Insert > Add-ins > Upload My Add-in**. Select `target/excel/dist/excel/manifest.xml`. No import statement is needed. Type `=PARAXIAL.PROPAGATION(0.5)` in a cell to call the add-in. The functions now work in every cell. The import line is the name space: type `=PARAXIAL.` and Excel lists the functions.

## Quick start

Type these formulas in cells `A1` to `A2` of an empty worksheet. They use metres. The first formula gives the Rayleigh range of a 1 mm waist at 632.8 nm (about 4.96 m). The second gives the image of an object 0.2 m before a thin lens of 0.1 m focal length. The result spills into the cell on the right, so leave `B2` empty.

```text
A1: =PARAXIAL.RAYLEIGH_RANGE(0.001, 0.0000006328, 1)
A2: =PARAXIAL.THIN_LENS_IMAGE(0.1, 0.2)
```

With 12 significant digits, Excel shows these values:

```text
A1: 4.96459016054
A2: 0.200000000000   B2: -1.00000000000
```

To catch an error, put the call inside `IFERROR`. A focal length of 0 gives an error, so this formula shows the text instead:

```text
=IFERROR(PARAXIAL.THIN_LENS(0), "focal length must not be 0")
```

Without `IFERROR`, the cell shows `#NUM!`. Hover over the cell to read the reason: `focal_length: must not be 0`.

## Functions

All function names use the `PARAXIAL` name space. Use one length unit (for example metres) in each call. Curvature and power use the inverse of that unit. Indices, slopes and the `a` and `d` of a matrix have no unit. Phases are in radians. Light travels toward increasing z.

Use commas between arguments and columns, and semicolons between rows, in the English Excel locale.
Use the separators for your locale if they differ.
Keep the cells next to each result empty so that Excel can show all of it.
A blocked result shows `#SPILL!`; clear the cells that block it.

A matrix goes in as four cells `a, b, c, d` in row order. A ray is two cells `height, slope`. A beam parameter is two cells `re, im`. In a formula, write a list of numbers as an array constant, for example `{1,0,-2,1}`. A result with more than one number spills into the cells on the right (or below). Leave those cells empty.

The examples use metres for length and inverse metres for curvature and power.
Set the Excel number format to scientific notation with 11 decimal places to see 12 significant digits.
Excel can show fewer digits with its default cell format.
The examples show each result with 12 significant digits. Spilled cells are in order, separated by a comma. A semicolon starts a new row.

| Function | What it does |
| --- | --- |
| [`TRANSFORM_Q`](#transform_q) | Tells you how a lens system changes a laser beam. |
| [`WAIST_AFTER_SYSTEM`](#waist_after_system) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`MODE_OVERLAP`](#mode_overlap) | Tells you how well two beams fit each other. |
| [`MODE_MATCHING_DISTANCES`](#mode_matching_distances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [`CARDINAL_POINTS`](#cardinal_points) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`SYSTEM_IMAGE`](#system_image) | Tells you where a whole system makes the image of an object. |
| [`MATRIX_FROM_CARDINAL`](#matrix_from_cardinal) | Builds the matrix of a system from its power and principal points. |
| [`G_PARAMETER`](#g_parameter) | Gives the g number of one mirror of a cavity. |
| [`CAVITY_WAIST`](#cavity_waist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`MIRROR_SPOT_RADII`](#mirror_spot_radii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`GOUY_PHASE_ONE_PASS`](#gouy_phase_one_pass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`ROUND_TRIP_STABILITY`](#round_trip_stability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`ROUND_TRIP_Q`](#round_trip_q) | Finds the beam that repeats itself after one round trip. |
| [`ROUND_TRIP_GOUY`](#round_trip_gouy) | Tells you the Gouy phase of one full round trip. |
| [`RAYLEIGH_RANGE`](#rayleigh_range) | Tells you how far a laser beam stays narrow after its waist. |
| [`BEAM_RADIUS`](#beam_radius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`WAVEFRONT_CURVATURE`](#wavefront_curvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`GOUY_PHASE`](#gouy_phase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`DIVERGENCE_HALF_ANGLE`](#divergence_half_angle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`WAIST_FROM_BEAM`](#waist_from_beam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`RAYLEIGH_RANGE_M2`](#rayleigh_range_m2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`DIVERGENCE_HALF_ANGLE_M2`](#divergence_half_angle_m2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`GOUY_PHASE_HERMITE_GAUSS`](#gouy_phase_hermite_gauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`GOUY_PHASE_LAGUERRE_GAUSS`](#gouy_phase_laguerre_gauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
<<<<<<< HEAD
| [`HERMITE_GAUSS_AMPLITUDE`](#hermite_gauss_amplitude) | Tells you the complex light field of a Hermite-Gauss laser mode at one point. |
| [`HERMITE_GAUSS_INTENSITY`](#hermite_gauss_intensity) | Tells you how bright a Hermite-Gauss laser mode is at one point. |
=======
| [`HERMITE_GAUSS_AMPLITUDE`](#hermite_gauss_amplitude) | Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles. |
| [`HERMITE_GAUSS_INTENSITY`](#hermite_gauss_intensity) | Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile. |
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
| [`LAGUERRE_GAUSS_AMPLITUDE`](#laguerre_gauss_amplitude) | Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point. |
| [`LAGUERRE_GAUSS_INTENSITY`](#laguerre_gauss_intensity) | Tells you how bright a Laguerre-Gauss laser mode is at one point. |
| [`ELLIPTICAL_GAUSS_AMPLITUDE`](#elliptical_gauss_amplitude) | Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis. |
| [`THICK_LENS_MATRIX`](#thick_lens_matrix) | Gives the matrix for a lens that has a real thickness. |
| [`THICK_LENS_FOCAL_LENGTH`](#thick_lens_focal_length) | Tells you the focal length of a lens that has a real thickness. |
| [`THIN_LENS_IMAGE`](#thin_lens_image) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`ABBE_NUMBER`](#abbe_number) | Tells you how much the colour of the light changes the index of a glass. |
| [`PARTIAL_DISPERSION`](#partial_dispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`AXIAL_COLOUR`](#axial_colour) | Tells you how far the focus of a single lens moves between colours. |
| [`ACHROMAT_POWERS`](#achromat_powers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [`SECONDARY_SPECTRUM`](#secondary_spectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`PROPAGATION`](#propagation) | Gives the matrix for light that travels through free space. |
| [`THIN_LENS`](#thin_lens) | Gives the matrix for a thin lens. |
| [`CURVED_MIRROR`](#curved_mirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`CURVED_INTERFACE`](#curved_interface) | Gives the matrix for one curved surface between two materials. |
| [`COMPOSE`](#compose) | Joins two matrices into one. |
| [`GRIN_MEDIUM`](#grin_medium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`MATRIX_POWER`](#matrix_power) | Repeats the same system many times. |
| [`SYSTEM_MATRIX`](#system_matrix) | Joins a list of parts into one matrix. |
| [`TRACE_RAY`](#trace_ray) | Follows one ray through a system. |
| [`REAL_REFRACT`](#real_refract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`REAL_TRANSFER`](#real_transfer) | Moves one ray straight through free space with no small-angle rule. |
| [`DETERMINANT`](#determinant) | Gives a check number for a matrix. |
| [`SURFACE_SEIDEL`](#surface_seidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`SYSTEM_SEIDEL`](#system_seidel) | Tells you the five main image errors of a whole system of surfaces. |
| [`STOP_SHIFT_SEIDEL`](#stop_shift_seidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`THIN_LENS_SEIDEL`](#thin_lens_seidel) | Tells you the five main image errors of one thin lens. |
| [`BEST_FORM_SHAPE`](#best_form_shape) | Tells you the lens shape that gives the least spherical error. |

### `TRANSFORM_Q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `=PARAXIAL.TRANSFORM_Q(m, q)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `q` | Cell range of numbers | length (one unit for all inputs) | Beam [re,im] in the same length unit; finite parts, im positive. | 2 finite numbers; im > 0 |

**Result:** One row `[re, im]`, the real and imaginary parts of the new `q`. Both use your length unit.

**Errors:** The cell shows `#NUM!` when an element of `m` or a part of `q` is not finite, or the result has no finite value. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. The imaginary part of the input must be positive. A zero q-law denominator also gives `#NUM!`; change the matrix or the input beam.

**Example:**

```text
=PARAXIAL.TRANSFORM_Q({1,0,-2,1},{0,1})
-0.400000000000, 0.200000000000
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `WAIST_AFTER_SYSTEM`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `=PARAXIAL.WAIST_AFTER_SYSTEM(m, waist, wavelength, index_in, index_out)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `waist` | Cell range of numbers | length (one unit for all inputs) | Input [radius,position], common length unit; radius positive, position finite. | 2 finite numbers; radius > 0 |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index_in` | Number | none | Finite positive input refractive index, dimensionless. | finite, positive |
| `index_out` | Number | none | Finite positive output refractive index, dimensionless. | finite, positive |

**Result:** One row `[radius, position]` in your length unit. Position is measured from the output plane. A negative position is before that plane.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0 where it must be, or the result has no finite value. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. A zero q-law denominator or a nonpositive output imaginary part gives `#NUM!`. Check that the matrix describes the beam path and the stated media.

**Example:**

```text
=PARAXIAL.WAIST_AFTER_SYSTEM({1,0.5,0,1},{0.0005,0},0.0000006328,1,1)
0.000500000000000, -0.500000000000
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `MODE_OVERLAP`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `=PARAXIAL.MODE_OVERLAP(q1, q2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q1` | Cell range of numbers | length (one unit for all inputs) | First [re,im], common length unit; finite parts, im positive. | 2 finite numbers; im > 0 |
| `q2` | Cell range of numbers | length (one unit for all inputs) | Second [re,im], common length unit; finite parts, im positive. | 2 finite numbers; im > 0 |

**Result:** One number with no unit, from 0 to 1. It is the fraction of power that couples into the other beam. A value of 1 means a perfect fit.

**Errors:** The cell shows `#NUM!` when `q1` or `q2` is not valid, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.MODE_OVERLAP({0,1},{0,2})
0.888888888889
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### `MODE_MATCHING_DISTANCES`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `=PARAXIAL.MODE_MATCHING_DISTANCES(waist_in, waist_out, focal_length, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_in` | Number | length (one unit for all inputs) | Finite positive input waist radius, common length unit. | finite, positive |
| `waist_out` | Number | length (one unit for all inputs) | Finite positive output waist radius, common length unit. | finite, positive |
| `focal_length` | Number | length (one unit for all inputs) | Finite positive focal length, same length unit; at least pi*n*w1*w2/wavelength. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** One column of two numbers in your length unit. The first is the distance from the input waist to the lens. The second is the distance from the lens to the output waist.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0, or the focal length is too short for this pair of waists. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.MODE_MATCHING_DISTANCES(0.0005,0.001,5,0.0000006328,1)
7.17015040576; 13.6806016230
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `CARDINAL_POINTS`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `=PARAXIAL.CARDINAL_POINTS(m, index_in, index_out)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `index_in` | Number | none | Finite positive input index, dimensionless. | finite, positive |
| `index_out` | Number | none | Finite positive output index, dimensionless. | finite, positive |

**Result:** One row `[power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point]`. Power uses inverse length. All points use your length unit. Front points are measured from the input plane. Back points are measured from the output plane. Positive coordinates follow the light.

**Errors:** The cell shows `#NUM!` when an input is not valid, or the system has no power (an afocal system has no finite points). Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. Use a system with nonzero power to get finite points.

**Example:**

```text
=PARAXIAL.CARDINAL_POINTS({0.5,0.1,-5,1},1,1)
5.00000000000, -0.200000000000, 0.100000000000, 0.00000000000, -0.100000000000, 0.00000000000, -0.100000000000
```

**Method:** The points are read from the elements of the matrix and the two indices.

### `SYSTEM_IMAGE`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `=PARAXIAL.SYSTEM_IMAGE(m, object_distance)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `object_distance` | Number | length (one unit for all inputs) | Finite object distance, length; positive before the input plane. | finite, positive |

**Result:** One row `[distance, magnification]`. Distance uses your length unit and is positive after the output plane. Magnification has no unit. A negative value means an inverted image.

**Errors:** The cell shows `#NUM!` when an input is not finite, or the image is at infinity. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. Move the object away from the front focal plane to get a finite image.

**Example:**

```text
=PARAXIAL.SYSTEM_IMAGE({1,0,-5,1},0.4)
0.400000000000, -1.00000000000
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### `MATRIX_FROM_CARDINAL`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `=PARAXIAL.MATRIX_FROM_CARDINAL(power, front_principal_point, back_principal_point, index_in, index_out)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number | 1 / length | Finite nonzero power, inverse length. | finite, nonzero |
| `front_principal_point` | Number | length (one unit for all inputs) | Finite front coordinate from input plane, length along light travel. | finite |
| `back_principal_point` | Number | length (one unit for all inputs) | Finite back coordinate from output plane, same length unit. | finite |
| `index_in` | Number | none | Finite positive input index, dimensionless. | finite, positive |
| `index_out` | Number | none | Finite positive output index, dimensionless. | finite, positive |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an input is not valid, the power is 0, or a result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.MATRIX_FROM_CARDINAL(5,0.01,-0.01,1,1)
0.950000000000, 0.0195000000000, -5.00000000000, 0.950000000000
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `G_PARAMETER`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `=PARAXIAL.G_PARAMETER(length, curvature)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | Number | length (one unit for all inputs) | Finite positive mirror separation, common length unit. | finite, positive |
| `curvature` | Number | 1 / length | Finite inverse length; zero is flat. | finite; zero and negative values allowed |

**Result:** One number with no unit: the mirror g parameter. Use both mirrors to check cavity stability.

**Errors:** The cell shows `#NUM!` when `length` is not finite or not above 0, or `curvature` is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A result too large for a finite number also gives `#NUM!`; reduce the magnitude of length or curvature.

**Example:**

```text
=PARAXIAL.G_PARAMETER(0.5,1)
0.500000000000
```

**Method:** One minus the length times the curvature.

### `CAVITY_WAIST`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `=PARAXIAL.CAVITY_WAIST(length, curvature_1, curvature_2, wavelength)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | Number | length (one unit for all inputs) | Finite positive mirror separation, common length unit. | finite, positive |
| `curvature_1` | Number | 1 / length | Finite first curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `curvature_2` | Number | 1 / length | Finite second curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `wavelength` | Number | length (one unit for all inputs) | Positive wavelength in the cavity medium. Use vacuum wavelength divided by the medium index. | finite, positive |

**Result:** One row `[radius, position]` in your length unit. Position is measured from mirror 1 toward mirror 2.

**Errors:** The cell shows `#NUM!` when an input is not valid, or the cavity is not stable and has no steady beam. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. Stability requires `0 < g1*g2 < 1`, or exactly `g1 = g2 = 0`, with `g = 1 - length*curvature`. Change the separation or mirror curvatures to meet this rule. A nonfinite output also gives `#NUM!`; use less extreme inputs.

**Example:**

```text
=PARAXIAL.CAVITY_WAIST(0.5,1,1,0.0000006328)
0.000295330715056, 0.250000000000
```

**Method:** The waist comes from the g numbers of the two mirrors.

### `MIRROR_SPOT_RADII`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `=PARAXIAL.MIRROR_SPOT_RADII(length, curvature_1, curvature_2, wavelength)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | Number | length (one unit for all inputs) | Finite positive mirror separation, common length unit. | finite, positive |
| `curvature_1` | Number | 1 / length | Finite first curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `curvature_2` | Number | 1 / length | Finite second curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `wavelength` | Number | length (one unit for all inputs) | Positive wavelength in the cavity medium. Use vacuum wavelength divided by the medium index. | finite, positive |

**Result:** One column of two radii in your length unit. The first is at mirror 1. The second is at mirror 2.

**Errors:** The cell shows `#NUM!` when an input is not valid, or the cavity is not stable. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. Stability requires `0 < g1*g2 < 1`, or exactly `g1 = g2 = 0`. Change the separation or curvatures to meet this rule. A nonfinite output also gives `#NUM!`; use less extreme inputs.

**Example:**

```text
=PARAXIAL.MIRROR_SPOT_RADII(0.5,1,1,0.0000006328)
0.000341018535676; 0.000341018535676
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `GOUY_PHASE_ONE_PASS`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `=PARAXIAL.GOUY_PHASE_ONE_PASS(length, curvature_1, curvature_2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | Number | length (one unit for all inputs) | Finite positive mirror separation, common length unit. | finite, positive |
| `curvature_1` | Number | 1 / length | Finite first curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `curvature_2` | Number | 1 / length | Finite second curvature, inverse length; zero is flat. | finite; zero and negative values allowed |

**Result:** The phase, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not valid, or the cavity is not stable. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. Stability requires `0 < g1*g2 < 1`, or exactly `g1 = g2 = 0`. Change the separation or curvatures to meet this rule. A nonfinite phase also gives `#NUM!`; use less extreme inputs.

**Example:**

```text
=PARAXIAL.GOUY_PHASE_ONE_PASS(0.5,1,1)
1.04719755120
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `ROUND_TRIP_STABILITY`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `=PARAXIAL.ROUND_TRIP_STABILITY(m)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | 4 finite numbers; determinant 1; b nonzero; absolute half-trace < 1 |

**Result:** One number with no unit: half the matrix trace. The function returns it only for a stable cavity, with absolute value below 1.

**Errors:** The cell shows `#NUM!` when an element of `m` is not finite, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. A zero B element or an absolute half-trace of 1 or more gives `#NUM!`. Change the system to make a stable round trip. Supply a determinant-one matrix for a single medium.

**Example:**

```text
=PARAXIAL.ROUND_TRIP_STABILITY({0.5,1,-0.5,1})
0.750000000000
```

**Method:** Half of the sum of A and D of the round trip matrix.

### `ROUND_TRIP_Q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `=PARAXIAL.ROUND_TRIP_Q(m)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | 4 finite numbers; determinant 1; b nonzero; absolute half-trace < 1 |

**Result:** One row `[re, im]` in your length unit. These are the real and imaginary parts of the repeating beam parameter. The imaginary part is positive.

**Errors:** The cell shows `#NUM!` when an element of `m` is not finite, or the cavity is not stable. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. A zero B element, an absolute half-trace of 1 or more, or a nonfinite output gives `#NUM!`. Use a stable round-trip matrix with nonzero B and determinant one.

**Example:**

```text
=PARAXIAL.ROUND_TRIP_Q({0.5,1,-0.5,1})
0.500000000000, 1.32287565553
```

**Method:** The q law is set equal to q, and the result is solved for q.

### `ROUND_TRIP_GOUY`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `=PARAXIAL.ROUND_TRIP_GOUY(m)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length. | 4 finite numbers; determinant 1; b nonzero; absolute half-trace < 1 |

**Result:** The phase, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an element of `m` is not finite, or the cavity is not stable. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. A zero B element or an absolute half-trace of 1 or more gives `#NUM!`. Use a stable round-trip matrix with nonzero B and determinant one.

**Example:**

```text
=PARAXIAL.ROUND_TRIP_GOUY({0.5,1,-0.5,1})
0.722734247813
```

**Method:** The arc cosine of half the trace gives the phase for positive B; negative B gives two pi minus that phase.

### `RAYLEIGH_RANGE`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `=PARAXIAL.RAYLEIGH_RANGE(waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, common length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The Rayleigh range, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.RAYLEIGH_RANGE(0.001,0.0000006328,1)
4.96459016054
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `BEAM_RADIUS`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `=PARAXIAL.BEAM_RADIUS(waist_radius, rayleigh_range, z)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity waist radius, common length unit. | finite, positive |
| `rayleigh_range` | Number | length (one unit for all inputs) | Finite positive Rayleigh range, common length unit. | finite, positive |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |

**Result:** The beam radius at `z`, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.BEAM_RADIUS(0.001,4.965,2)
0.00107808336480
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `WAVEFRONT_CURVATURE`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `=PARAXIAL.WAVEFRONT_CURVATURE(rayleigh_range, z)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | Number | length (one unit for all inputs) | Finite positive Rayleigh range, common length unit. | finite, positive |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.WAVEFRONT_CURVATURE(4.965,2)
0.0698050432399
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `GOUY_PHASE`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `=PARAXIAL.GOUY_PHASE(rayleigh_range, z)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | Number | length (one unit for all inputs) | Finite positive Rayleigh range, common length unit. | finite, positive |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |

**Result:** The phase, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.GOUY_PHASE(4.965,2)
0.382934819867
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### `DIVERGENCE_HALF_ANGLE`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `=PARAXIAL.DIVERGENCE_HALF_ANGLE(waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, common length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The half angle, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite result also gives `#NUM!`; use less extreme input magnitudes.

**Example:**

```text
=PARAXIAL.DIVERGENCE_HALF_ANGLE(0.001,0.0000006328,1)
0.000201426495977
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### `WAIST_FROM_BEAM`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `=PARAXIAL.WAIST_FROM_BEAM(beam_radius, curvature, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `beam_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity radius, common length unit. | finite, positive |
| `curvature` | Number | 1 / length | Finite inverse length; zero is flat. | finite; zero and negative values allowed |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, common length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** One row `[radius, position]` in your length unit. Position is the waist coordinate minus the measurement-plane coordinate. It is negative when the waist is before the plane.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0 where it must be, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.WAIST_FROM_BEAM(0.002,0.5,0.0000006328,1)
0.000200412651758, -1.97991738451
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `RAYLEIGH_RANGE_M2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `=PARAXIAL.RAYLEIGH_RANGE_M2(waist_radius, wavelength, index, m2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, common length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `m2` | Number | none | Finite beam quality factor at least one, dimensionless. | finite; >= 1 |

**Result:** The Rayleigh range, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0, or `m2` is below 1. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite result also gives `#NUM!`; use less extreme input magnitudes.

**Example:**

```text
=PARAXIAL.RAYLEIGH_RANGE_M2(0.001,0.0000006328,1,1.5)
3.30972677369
```

**Method:** The ideal Rayleigh range divided by `m2`.

### `DIVERGENCE_HALF_ANGLE_M2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `=PARAXIAL.DIVERGENCE_HALF_ANGLE_M2(waist_radius, wavelength, index, m2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive 1/e^2 intensity waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, common length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `m2` | Number | none | Finite beam quality factor at least one, dimensionless. | finite; >= 1 |

**Result:** The half angle, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite or is not above 0, or `m2` is below 1. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite result also gives `#NUM!`; use less extreme input magnitudes.

**Example:**

```text
=PARAXIAL.DIVERGENCE_HALF_ANGLE_M2(0.001,0.0000006328,1,1.5)
0.000302139743966
```

**Method:** The ideal half angle times `m2`.

### `GOUY_PHASE_HERMITE_GAUSS`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(rayleigh_range, z, m, n)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | Number | length (one unit for all inputs) | Finite positive Rayleigh range, common length unit. | finite, positive |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `m` | Number | none | Whole mode order, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `n` | Number | none | Whole mode order, dimensionless, 0 to 4294967295. | whole number in the stated range |

**Result:** The phase, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number from 0 to 4294967295 gives `#VALUE!`. Use a whole number in that range.

**Example:**

```text
=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(4.965,2,1,2)
1.53173927947
```

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### `GOUY_PHASE_LAGUERRE_GAUSS`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `=PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS(rayleigh_range, z, p, l)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `rayleigh_range` | Number | length (one unit for all inputs) | Finite positive Rayleigh range, common length unit. | finite, positive |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `p` | Number | none | Whole radial order, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `l` | Number | none | Whole azimuthal order, dimensionless, -2147483648 to 2147483647. | whole number in the stated range |

**Result:** The phase, in radians. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. `p` must be a whole number from 0 to 4294967295. `l` must be a whole number from -2147483648 to 2147483647. Other values give `#VALUE!`; use these ranges.

**Example:**

```text
=PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS(4.965,2,1,2)
1.91467409933
```

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### `HERMITE_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

<<<<<<< HEAD
**Call:** `=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(l, m, x, y, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell or a number.
=======
**Call:** `=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(l, m, x, y, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| `l` | Number | none | Whole order along x, dimensionless, 0 to 10000. | whole number in the stated range |
| `m` | Number | none | Whole order along y, dimensionless, 0 to 10000. | whole number in the stated range |
| `x` | Number | length (one unit for all inputs) | Finite x, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite y, same length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from the waist, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The real and the imaginary part of the field, in one row of two cells, in 1 per length unit.

**Errors:** The cell shows `#NUM!` when an input is not finite, a limit in the table is broken, or the result is too large. Hover over the cell to read the reason. A mode order that is not a whole number in the stated range gives `#VALUE!`. Use a whole number in that range.
=======
| `l` | Number | none | Whole mode order in x, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `m` | Number | none | Whole mode order in y, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `x` | Number | length (one unit for all inputs) | Finite transverse x position, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite transverse y position, common length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite |
| `index` | Number | none | Finite refractive index, dimensionless. | finite |

**Result:** The real part and the imaginary part of the field, as one row of two cells.

**Errors:** The cell shows `#NUM!` when an input is not finite, a width or the wavelength is not above 0, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number in its range gives `#VALUE!`. Use a whole number in that range.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Example:**

```text
<<<<<<< HEAD
=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(1,0,0.0005,0,0,0.001,0.000001,1)
621.393120754, 0.00000000000
```

**Method:** The Hermite-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on scaled polynomials. Total power is 1; the plane wave factor is left out.
=======
=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(1,0,0.0005,0,0.1,0.001,1e-6,1)
619.958623389, 34.5617277977
```

**Method:** The field of the Hermite-Gauss mode with orders `l` and `m` at the point `x`, `y`, `z`.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

### `HERMITE_GAUSS_INTENSITY`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

<<<<<<< HEAD
**Call:** `=PARAXIAL.HERMITE_GAUSS_INTENSITY(l, m, x, y, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell or a number.
=======
**Call:** `=PARAXIAL.HERMITE_GAUSS_INTENSITY(l, m, x, y, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| `l` | Number | none | Whole order along x, dimensionless, 0 to 10000. | whole number in the stated range |
| `m` | Number | none | Whole order along y, dimensionless, 0 to 10000. | whole number in the stated range |
| `x` | Number | length (one unit for all inputs) | Finite x, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite y, same length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from the waist, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The intensity, in 1 per length unit squared. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite, a limit in the table is broken, or the result is too large. Hover over the cell to read the reason. A mode order that is not a whole number in the stated range gives `#VALUE!`. Use a whole number in that range.
=======
| `l` | Number | none | Whole mode order in x, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `m` | Number | none | Whole mode order in y, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `x` | Number | length (one unit for all inputs) | Finite transverse x position, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite transverse y position, common length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite |
| `index` | Number | none | Finite refractive index, dimensionless. | finite |

**Result:** The intensity. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite, a width or the wavelength is not above 0, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number in its range gives `#VALUE!`. Use a whole number in that range.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Example:**

```text
<<<<<<< HEAD
=PARAXIAL.HERMITE_GAUSS_INTENSITY(0,0,0,0,0,0.001,0.000001,1)
636619.772368
```

**Method:** The square of the size of `HERMITE_GAUSS_AMPLITUDE`.
=======
=PARAXIAL.HERMITE_GAUSS_INTENSITY(1,0,0.0005,0,0.1,0.001,1e-6,1)
385543.207743
```

**Method:** The squared size of the Hermite-Gauss field.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

### `LAGUERRE_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

<<<<<<< HEAD
**Call:** `=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(p, l, r, phi, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell or a number.
=======
**Call:** `=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(p, l, r, phi, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| `p` | Number | none | Whole radial order, dimensionless, 0 to 10000. | whole number in the stated range |
| `l` | Number | none | Whole azimuthal order, dimensionless, -10000 to 10000. | whole number in the stated range |
| `r` | Number | length (one unit for all inputs) | Finite radius, at least 0, common length unit. | finite, at least 0 |
| `phi` | Number | radians | Finite angle, radians. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from the waist, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The real and the imaginary part of the field, in one row of two cells, in 1 per length unit.

**Errors:** The cell shows `#NUM!` when an input is not finite, a limit in the table is broken, or the result is too large. Hover over the cell to read the reason. A mode order that is not a whole number in the stated range gives `#VALUE!`. Use a whole number in that range.
=======
| `p` | Number | none | Whole radial order, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `l` | Number | none | Whole azimuthal order, dimensionless, -2147483648 to 2147483647. | whole number in the stated range |
| `r` | Number | length (one unit for all inputs) | Finite non-negative radius, common length unit. | finite |
| `phi` | Number | radians | Finite azimuth angle, radians. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite |
| `index` | Number | none | Finite refractive index, dimensionless. | finite |

**Result:** The real part and the imaginary part of the field, as one row of two cells.

**Errors:** The cell shows `#NUM!` when an input is not finite, a width or the wavelength is not above 0, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number in its range gives `#VALUE!`. Use a whole number in that range.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Example:**

```text
<<<<<<< HEAD
=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(1,2,0.0005,0.3,0,0.001,0.000001,1)
261.716687592, -179.050019339
```

**Method:** The Laguerre-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on scaled polynomials. Total power is 1; the plane wave factor is left out.
=======
=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(1,1,0.0005,0.5,0.1,0.001,1e-6,1)
432.500977956, -173.081841013
```

**Method:** The field of the Laguerre-Gauss mode with radial order `p` and azimuthal order `l` at the point `r`, `phi`, `z`.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

### `LAGUERRE_GAUSS_INTENSITY`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

<<<<<<< HEAD
**Call:** `=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(p, l, r, phi, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell or a number.
=======
**Call:** `=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(p, l, r, phi, z, waist_radius, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| `p` | Number | none | Whole radial order, dimensionless, 0 to 10000. | whole number in the stated range |
| `l` | Number | none | Whole azimuthal order, dimensionless, -10000 to 10000. | whole number in the stated range |
| `r` | Number | length (one unit for all inputs) | Finite radius, at least 0, common length unit. | finite, at least 0 |
| `phi` | Number | radians | Finite angle, radians. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from the waist, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, common length unit. | finite, positive |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The intensity, in 1 per length unit squared. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite, a limit in the table is broken, or the result is too large. Hover over the cell to read the reason. A mode order that is not a whole number in the stated range gives `#VALUE!`. Use a whole number in that range.
=======
| `p` | Number | none | Whole radial order, dimensionless, 0 to 4294967295. | whole number in the stated range |
| `l` | Number | none | Whole azimuthal order, dimensionless, -2147483648 to 2147483647. | whole number in the stated range |
| `r` | Number | length (one unit for all inputs) | Finite non-negative radius, common length unit. | finite |
| `phi` | Number | radians | Finite azimuth angle, radians. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance from waist along propagation, same length unit. | finite |
| `waist_radius` | Number | length (one unit for all inputs) | Finite positive waist radius, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite |
| `index` | Number | none | Finite refractive index, dimensionless. | finite |

**Result:** The intensity. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite, a width or the wavelength is not above 0, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number in its range gives `#VALUE!`. Use a whole number in that range.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Example:**

```text
<<<<<<< HEAD
=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(0,0,0,0,0,0.001,0.000001,1)
636619.772368
```

**Method:** The square of the size of `LAGUERRE_GAUSS_AMPLITUDE`.
=======
=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(1,1,0.0005,0.5,0.1,0.001,1e-6,1)
217014.419622
```

**Method:** The squared size of the Laguerre-Gauss field.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

### `ELLIPTICAL_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

<<<<<<< HEAD
**Call:** `=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)`. Type it in a cell. Give each argument as a cell or a number.
=======
**Call:** `=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
<<<<<<< HEAD
| `x` | Number | length (one unit for all inputs) | Finite x, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite y, same length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite z, same length unit. | finite |
| `waist_x` | Number | length (one unit for all inputs) | Finite positive waist radius along x, same length unit. | finite, positive |
| `waist_y` | Number | length (one unit for all inputs) | Finite positive waist radius along y, same length unit. | finite, positive |
| `z0_x` | Number | length (one unit for all inputs) | Finite waist position along x, same length unit. | finite |
| `z0_y` | Number | length (one unit for all inputs) | Finite waist position along y, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite, positive |
| `index` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** The real and the imaginary part of the field, in one row of two cells, in 1 per length unit.

**Errors:** The cell shows `#NUM!` when an input is not finite, a limit in the table is broken, or the result is too large. Hover over the cell to read the reason. 
=======
| `x` | Number | length (one unit for all inputs) | Finite transverse x position, common length unit. | finite |
| `y` | Number | length (one unit for all inputs) | Finite transverse y position, common length unit. | finite |
| `z` | Number | length (one unit for all inputs) | Finite distance along propagation, same length unit. | finite |
| `waist_x` | Number | length (one unit for all inputs) | Finite positive x waist radius, same length unit. | finite |
| `waist_y` | Number | length (one unit for all inputs) | Finite positive y waist radius, same length unit. | finite |
| `z0_x` | Number | length (one unit for all inputs) | Finite x waist position, same length unit. | finite |
| `z0_y` | Number | length (one unit for all inputs) | Finite y waist position, same length unit. | finite |
| `wavelength` | Number | length (one unit for all inputs) | Finite positive vacuum wavelength, same length unit. | finite |
| `index` | Number | none | Finite refractive index, dimensionless. | finite |

**Result:** The real part and the imaginary part of the field, as one row of two cells.

**Errors:** The cell shows `#NUM!` when an input is not finite, a width or the wavelength is not above 0, or the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A mode order that is not a whole number in its range gives `#VALUE!`. Use a whole number in that range.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

**Example:**

```text
<<<<<<< HEAD
=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(0,0,0,0.001,0.002,0,0,0.000001,1)
564.189583548, 0.00000000000
```

**Method:** The product of one Gaussian beam factor per axis, each with its own waist and focus. Total power is 1.
=======
=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(0.0005,0.0003,0.1,0.001,0.002,0,0,1e-6,1)
429.579425225, 5.05216492181
```

**Method:** The field of the elliptical Gaussian beam with separate waists in x and y.
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97

### `THICK_LENS_MATRIX`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `=PARAXIAL.THICK_LENS_MATRIX(curvature_1, curvature_2, thickness, lens_index, medium_index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature_1` | Number | 1 / length | Finite first curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `curvature_2` | Number | 1 / length | Finite second curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `thickness` | Number | length (one unit for all inputs) | Finite nonnegative thickness, common length unit. | finite; >= 0 |
| `lens_index` | Number | none | Finite positive lens index, dimensionless. | finite, positive |
| `medium_index` | Number | none | Finite positive surrounding index, dimensionless. | finite, positive |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an input is not valid, or an element of the result is too large. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.THICK_LENS_MATRIX(10,-10,0.005,1.5,1)
0.983333333333, 0.00333333333333, -9.91666666667, 0.983333333333
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### `THICK_LENS_FOCAL_LENGTH`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `=PARAXIAL.THICK_LENS_FOCAL_LENGTH(curvature_1, curvature_2, thickness, lens_index, medium_index)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature_1` | Number | 1 / length | Finite first curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `curvature_2` | Number | 1 / length | Finite second curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `thickness` | Number | length (one unit for all inputs) | Finite nonnegative thickness, common length unit. | finite; >= 0 |
| `lens_index` | Number | none | Finite positive lens index, dimensionless. | finite, positive |
| `medium_index` | Number | none | Finite positive surrounding index, dimensionless. | finite, positive |

**Result:** The focal length, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite output also gives `#NUM!`. Change the lens to give nonzero power and use less extreme inputs.

**Example:**

```text
=PARAXIAL.THICK_LENS_FOCAL_LENGTH(10,-10,0.005,1.5,1)
0.100840336134
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix.

### `THIN_LENS_IMAGE`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `=PARAXIAL.THIN_LENS_IMAGE(focal_length, object_distance)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | Number | length (one unit for all inputs) | Finite nonzero focal length, common length unit. | finite, nonzero |
| `object_distance` | Number | length (one unit for all inputs) | Finite object distance, length; positive before the input plane. | finite, positive |

**Result:** One row `[distance, magnification]`. Distance uses your length unit and is positive behind the lens. Magnification has no unit. A negative value means an inverted image.

**Errors:** The cell shows `#NUM!` when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite output also gives `#NUM!`; use less extreme inputs or move the object away from the focal plane.

**Example:**

```text
=PARAXIAL.THIN_LENS_IMAGE(0.1,0.2)
0.200000000000, -1.00000000000
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `ABBE_NUMBER`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `=PARAXIAL.ABBE_NUMBER(index_d, index_f, index_c)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index_d` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_f` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_c` | Number | none | Finite positive refractive index, dimensionless. Must differ from index_f. | finite, positive; distinct as stated |

**Result:** One number with no unit: the Abbe number. A high number means little colour spread.

**Errors:** The cell shows `#NUM!` when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.ABBE_NUMBER(1.5168,1.52238,1.51432)
64.1191066998
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `PARTIAL_DISPERSION`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `=PARAXIAL.PARTIAL_DISPERSION(index_short, index_long, index_f, index_c)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `index_short` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_long` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_f` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_c` | Number | none | Finite positive refractive index, dimensionless. Must differ from index_f. | finite, positive; distinct as stated |

**Result:** The partial dispersion, a number without a unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.PARTIAL_DISPERSION(1.5224,1.5168,1.52238,1.51432)
0.694789081886
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `AXIAL_COLOUR`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `=PARAXIAL.AXIAL_COLOUR(focal_length, abbe)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | Number | length (one unit for all inputs) | Finite nonzero focal length, length. | finite, nonzero |
| `abbe` | Number | none | Finite nonzero Abbe number, dimensionless. | finite, nonzero |

**Result:** The focus shift, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not finite or is 0, or the result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.AXIAL_COLOUR(0.1,64.17)
0.00155836060464
```

**Method:** The focal length divided by the Abbe number.

### `ACHROMAT_POWERS`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:** `=PARAXIAL.ACHROMAT_POWERS(power, abbe_1, abbe_2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number | 1 / length | Finite nonzero total power, inverse length. | finite, nonzero |
| `abbe_1` | Number | none | Finite nonzero Abbe number, dimensionless. | finite, nonzero |
| `abbe_2` | Number | none | Finite nonzero Abbe number, dimensionless; differs from abbe_1. | finite, nonzero |

**Result:** One column of two powers in inverse length. The first is for lens 1. The second is for lens 2. Their sum is the requested total power.

**Errors:** The cell shows `#NUM!` when an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.ACHROMAT_POWERS(10,64.17,36.37)
23.0827338129; -13.0827338129
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

### `SECONDARY_SPECTRUM`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `=PARAXIAL.SECONDARY_SPECTRUM(focal_length, partial_1, abbe_1, partial_2, abbe_2)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | Number | length (one unit for all inputs) | Finite nonzero focal length, length. | finite, nonzero |
| `partial_1` | Number | none | Finite partial dispersion, dimensionless. | finite |
| `abbe_1` | Number | none | Finite nonzero Abbe number, dimensionless. | finite, nonzero |
| `partial_2` | Number | none | Finite partial dispersion, dimensionless. | finite |
| `abbe_2` | Number | none | Finite nonzero Abbe number, dimensionless; differs from abbe_1. | finite, nonzero |

**Result:** The focus shift that stays, in your length unit. The result is one number in one cell.

**Errors:** The cell shows `#NUM!` when an input is not valid, the two Abbe numbers are equal, or the result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.SECONDARY_SPECTRUM(0.1,0.5349,64.17,0.5927,36.37)
-0.000207913669065
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `PROPAGATION`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `=PARAXIAL.PROPAGATION(distance)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | Number | length (one unit for all inputs) | Finite signed distance, length. | finite |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when `distance` is NaN (not a number) or infinite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.PROPAGATION(0.5)
1.00000000000, 0.500000000000, 0.00000000000, 1.00000000000
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### `THIN_LENS`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `=PARAXIAL.THIN_LENS(focal_length)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `focal_length` | Number | length (one unit for all inputs) | Finite nonzero focal length, length; negative for diverging. | finite, nonzero |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when `focal_length` is 0, NaN or infinite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. An inverse focal length too large for a finite number also gives `#NUM!`; increase the magnitude of the focal length.

**Example:**

```text
=PARAXIAL.THIN_LENS(0.1)
1.00000000000, 0.00000000000, -10.0000000000, 1.00000000000
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `CURVED_MIRROR`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `=PARAXIAL.CURVED_MIRROR(curvature)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | Number | 1 / length | Finite curvature, inverse length; zero is flat. Positive for concave. | finite; zero and negative values allowed |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when `curvature` is NaN or infinite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A doubled curvature too large for a finite number also gives `#NUM!`; reduce the magnitude of curvature.

**Example:**

```text
=PARAXIAL.CURVED_MIRROR(2)
1.00000000000, 0.00000000000, -4.00000000000, 1.00000000000
```

**Method:** The slope changes by minus two times the curvature times the height.

### `CURVED_INTERFACE`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `=PARAXIAL.CURVED_INTERFACE(curvature, index_before, index_after)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | Number | 1 / length | Finite curvature, inverse length; zero is flat. Positive for centre after surface. | finite; zero and negative values allowed |
| `index_before` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_after` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when `curvature` is not finite, or an index is not finite or is not above 0. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A nonfinite matrix result also gives `#NUM!`; use less extreme curvature and indices.

**Example:**

```text
=PARAXIAL.CURVED_INTERFACE(10,1,1.5)
1.00000000000, 0.00000000000, -3.33333333333, 0.666666666667
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `COMPOSE`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `=PARAXIAL.COMPOSE(second, first)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `second` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `first` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an element is not finite, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.COMPOSE({1,0.1,0,1},{1,0,-10,1})
0.00000000000, 0.100000000000, -10.0000000000, 1.00000000000
```

**Method:** The two matrices are multiplied, with `second` on the left.

### `GRIN_MEDIUM`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `=PARAXIAL.GRIN_MEDIUM(length, gradient)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `length` | Number | length (one unit for all inputs) | Finite signed medium length, length. | finite |
| `gradient` | Number | 1 / length | Finite nonnegative gradient, inverse length. | finite; >= 0 |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an input is not finite, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A negative gradient gives `#NUM!`; use zero or a positive gradient.

**Example:**

```text
=PARAXIAL.GRIN_MEDIUM(0.1,2)
0.980066577841, 0.0993346653975, -0.397338661590, 0.980066577841
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `MATRIX_POWER`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:** `=PARAXIAL.MATRIX_POWER(m, n)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `n` | Number | none | Integer pass count in [0,4294967295], dimensionless. | whole number in the stated range |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an element of `m` is not finite, or a product is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

A pass count outside 0 to 4294967295, or a fractional count, gives `#VALUE!`. Use a whole number in that range.

**Example:**

```text
=PARAXIAL.MATRIX_POWER({1,0.1,-5,0.5},3)
-0.250000000000, 0.125000000000, -6.25000000000, -0.875000000000
```

**Method:** Binary exponentiation forms the matrix power with repeated squaring.

### `SYSTEM_MATRIX`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `=PARAXIAL.SYSTEM_MATRIX(elements)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `elements` | Cell range of numbers | mixed; see Meaning | Finite matrices [a,b,c,d] in row order; a,d dimensionless, b length, c inverse length. | 4 finite numbers per matrix |

**Result:** One row of four numbers: `[a, b, c, d]`. The matrix maps ray height and slope to their new values. `a` and `d` have no unit. `b` uses your length unit. `c` uses inverse length.

**Errors:** The cell shows `#NUM!` when an element is not finite, or a product is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.SYSTEM_MATRIX({1,0.1,0,1;1,0,-10,1})
1.00000000000, 0.100000000000, -10.0000000000, 0.00000000000
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### `TRACE_RAY`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `=PARAXIAL.TRACE_RAY(m, ray)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |
| `ray` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. | 2 finite numbers |

**Result:** One row `[height, slope]`. Height uses your length unit. Slope has no unit and is the tangent of the ray angle.

**Errors:** The cell shows `#NUM!` when the matrix or the ray is not finite, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.TRACE_RAY({1,0,-10,1},{0.001,0})
0.00100000000000, -0.0100000000000
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### `REAL_REFRACT`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `=PARAXIAL.REAL_REFRACT(curvature, index_before, index_after, ray)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | Number | 1 / length | Finite curvature, inverse length; zero is flat. Positive for centre after surface. | finite; zero and negative values allowed |
| `index_before` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_after` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `ray` | Cell range of numbers | length (one unit for all inputs) | Finite [height,slope]; height length, slope dimensionless. Slope is tan U, with absolute U < pi/2. | finite |

**Result:** One row `[height, slope]`. Height uses your length unit. Slope has no unit and is the tangent of the ray angle.

**Errors:** The cell shows `#NUM!` when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. The same error occurs when the ray misses the sphere, cannot meet its near surface going forward, leaves at 90 degrees or more, or gives a nonfinite output. Change the ray height, slope, curvature or indices to get a forward transmitted ray.

**Example:**

```text
=PARAXIAL.REAL_REFRACT(10,1,1.5,{0.001,0.01})
0.00100003334213, 0.00333240732437
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### `REAL_TRANSFER`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `=PARAXIAL.REAL_TRANSFER(distance, ray)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `distance` | Number | length (one unit for all inputs) | Finite signed axial distance, length. | finite |
| `ray` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. Slope is tan U. | 2 finite numbers |

**Result:** One row `[height, slope]`. Height uses your length unit. Slope has no unit and is the tangent of the ray angle.

**Errors:** The cell shows `#NUM!` when an input is not finite, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.REAL_TRANSFER(0.5,{0.001,0.01})
0.00600000000000, 0.0100000000000
```

**Method:** The height grows by the slope times the distance; slope is already the tangent of the ray angle.

### `DETERMINANT`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `=PARAXIAL.DETERMINANT(m)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | Cell range of numbers | mixed; see Meaning | Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length. | 4 finite numbers |

**Result:** One number with no unit: `a*d - b*c`. For a physical ray matrix, this is the input index divided by the output index.

**Errors:** The cell shows `#NUM!` when an element is not finite, or the result is too large for the number type. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.DETERMINANT({1,0.1,-5,0.5})
1.00000000000
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### `SURFACE_SEIDEL`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `=PARAXIAL.SURFACE_SEIDEL(curvature, index_before, index_after, marginal, chief)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvature` | Number | 1 / length | Finite curvature, inverse length; zero is flat. | finite; zero and negative values allowed |
| `index_before` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `index_after` | Number | none | Finite positive refractive index, dimensionless. | finite, positive |
| `marginal` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. Before refraction. | 2 finite numbers |
| `chief` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. Before refraction. | 2 finite numbers |

**Result:** One row of five numbers: `[spherical, coma, astigmatism, petzval, distortion]`. All five use your length unit. They describe blur from spherical surfaces, a comet-shaped blur, different line focuses, a curved image plane, and a change of image shape, in that order.

**Errors:** The cell shows `#NUM!` when an input is not finite, an index is not above 0, or a sum is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.SURFACE_SEIDEL(10,1,1.5,{0.01,0},{0,0.1})
0.00000222222222222, 0.00000222222222222, 0.00000222222222222, 0.00000333333333333, 0.00000555555555556
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### `SYSTEM_SEIDEL`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:** `=PARAXIAL.SYSTEM_SEIDEL(curvatures, indices, gaps, marginal, chief)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `curvatures` | Cell range of numbers | 1 / length | Finite curvatures, inverse length; s surfaces. | finite |
| `indices` | Cell range of numbers | none | Finite positive indices, dimensionless; s+1 values. | finite, positive |
| `gaps` | Cell range of numbers | length (one unit for all inputs) | Finite signed gaps, length; max(s-1,0) values. | finite |
| `marginal` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. Before surface 1. | 2 finite numbers |
| `chief` | Cell range of numbers | height: length; slope: none | Finite [height,slope]; height length, slope dimensionless. Before surface 1. | 2 finite numbers |

**Result:** One row of five numbers: `[spherical, coma, astigmatism, petzval, distortion]`. All five use your length unit. They describe blur from spherical surfaces, a comet-shaped blur, different line focuses, a curved image plane, and a change of image shape, in that order.

**Errors:** The cell shows `#NUM!` when the lists have lengths that do not fit, an input is not valid, or a sum is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table. For s surfaces, give s curvatures, s+1 indices and max(s-1,0) gaps. Correct these lengths if `#NUM!` reports a length mismatch.

**Example:**

```text
=PARAXIAL.SYSTEM_SEIDEL({10,-10},{1,1.5,1},{0.005},{0.01,0},{0,0.1})
0.0000317351455440, -0.0000119738674769, 0.00000905072106481, 0.00000666666666667, 6.67585648148e-7
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### `STOP_SHIFT_SEIDEL`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `=PARAXIAL.STOP_SHIFT_SEIDEL(sums, e)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sums` | Cell range of numbers | length (one unit for all inputs) | Finite [spherical,coma,astigmatism,petzval,distortion], all length. | 5 finite numbers |
| `e` | Number | none | Finite stop shift factor, dimensionless. | finite |

**Result:** One row of five numbers: `[spherical, coma, astigmatism, petzval, distortion]`. All five use your length unit. They describe blur from spherical surfaces, a comet-shaped blur, different line focuses, a curved image plane, and a change of image shape, in that order.

**Errors:** The cell shows `#NUM!` when an input is not finite, or a result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table. A range with the wrong number of cells can give `#VALUE!`. Use the number of cells in the input table.

**Example:**

```text
=PARAXIAL.STOP_SHIFT_SEIDEL({1,0.5,0.2,0.1,0.3},0.5)
1.00000000000, 1.00000000000, 0.950000000000, 0.100000000000, 1.15000000000
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `THIN_LENS_SEIDEL`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `=PARAXIAL.THIN_LENS_SEIDEL(power, lens_index, shape, position, height, lagrange)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `power` | Number | 1 / length | Finite nonzero power, inverse length. | finite, nonzero |
| `lens_index` | Number | none | Finite refractive index greater than one, dimensionless. | finite; > 1 |
| `shape` | Number | none | Finite (c1+c2)/(c1-c2), dimensionless. | finite |
| `position` | Number | none | Finite (u+u')/(u-u'), dimensionless. | finite |
| `height` | Number | length (one unit for all inputs) | Finite marginal height, length. | finite |
| `lagrange` | Number | length (one unit for all inputs) | Finite invariant n*(h*ubar-hbar*u), length. | finite |

**Result:** One row of five numbers: `[spherical, coma, astigmatism, petzval, distortion]`. All five use your length unit. They describe blur from spherical surfaces, a comet-shaped blur, different line focuses, a curved image plane, and a change of image shape, in that order.

**Errors:** The cell shows `#NUM!` when an input is not valid, or a sum is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.THIN_LENS_SEIDEL(10,1.5,0.5,-1,0.01,0.01)
0.0000225000000000, -0.0000500000000000, 0.00100000000000, 0.000666666666667, 0.00000000000
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `BEST_FORM_SHAPE`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `=PARAXIAL.BEST_FORM_SHAPE(lens_index, position)`. Type it in a cell. Give each argument as a cell, a number or an array constant.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `lens_index` | Number | none | Finite refractive index greater than one, dimensionless. | finite; > 1 |
| `position` | Number | none | Finite (u+u')/(u-u'), dimensionless. | finite |

**Result:** One number with no unit: the shape factor that gives the least spherical error.

**Errors:** The cell shows `#NUM!` when an input is not finite, `lens_index` is not above 1, or the result is not finite. Hover over the cell to read the reason. Change the input so that it follows the limits in the table.

**Example:**

```text
=PARAXIAL.BEST_FORM_SHAPE(1.5,0)
0.00000000000
```

**Method:** The shape that sets the spherical sum to its smallest value.

## Uncertainty

Use this section when you have a measured value and its standard deviation. The calls in the sections above stay as they are. Existing formulas do not change.

A cell holds one number, so the name `RAYLEIGH_RANGE` cannot also take a standard deviation. Each function in the table below has a twin with `_U` at the end. The arguments of the twin are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input. An empty standard deviation cell counts as 0, which means the input is exact.

The result is a row for each output: value, std_dev, note. The value is the same number as in the plain call. The note cell is empty, or it says `near_limit:` and the name of an input that is within 2 standard deviations of its limit. An output that cannot be given has `#N/A` in the first two cells and the reason in the note cell. A standard deviation that is negative, infinite or not a number gives `#NUM!`, and the text names `std_dev`.

The plain call and the call with standard deviations, side by side (waist radius 1 mm with 0.01 mm, wavelength 632.8 nm with 1 nm, index 1 exact):

```text
=PARAXIAL.RAYLEIGH_RANGE(0.001, 0.0000006328, 1)
4.96459016054

=PARAXIAL.RAYLEIGH_RANGE_U(0.001, 0.0000006328, 1, 0.00001, 0.000000001, 0)
4.96459016054, 0.0996012701110, (empty)
```

The _U functions and the plain functions that they follow:

| Name | Plain function |
| --- | --- |
| `TRANSFORM_Q_U` | `TRANSFORM_Q` |
| `WAIST_AFTER_SYSTEM_U` | `WAIST_AFTER_SYSTEM` |
| `MODE_OVERLAP_U` | `MODE_OVERLAP` |
| `MODE_MATCHING_DISTANCES_U` | `MODE_MATCHING_DISTANCES` |
| `CARDINAL_POINTS_U` | `CARDINAL_POINTS` |
| `SYSTEM_IMAGE_U` | `SYSTEM_IMAGE` |
| `MATRIX_FROM_CARDINAL_U` | `MATRIX_FROM_CARDINAL` |
| `G_PARAMETER_U` | `G_PARAMETER` |
| `CAVITY_WAIST_U` | `CAVITY_WAIST` |
| `MIRROR_SPOT_RADII_U` | `MIRROR_SPOT_RADII` |
| `GOUY_PHASE_ONE_PASS_U` | `GOUY_PHASE_ONE_PASS` |
| `ROUND_TRIP_STABILITY_U` | `ROUND_TRIP_STABILITY` |
| `ROUND_TRIP_Q_U` | `ROUND_TRIP_Q` |
| `ROUND_TRIP_GOUY_U` | `ROUND_TRIP_GOUY` |
| `RAYLEIGH_RANGE_U` | `RAYLEIGH_RANGE` |
| `BEAM_RADIUS_U` | `BEAM_RADIUS` |
| `WAVEFRONT_CURVATURE_U` | `WAVEFRONT_CURVATURE` |
| `GOUY_PHASE_U` | `GOUY_PHASE` |
| `COMPOSE_U` | `COMPOSE` |
| `MATRIX_POWER_U` | `MATRIX_POWER` |
| `TRACE_RAY_U` | `TRACE_RAY` |
| `DETERMINANT_U` | `DETERMINANT` |
| `DIVERGENCE_HALF_ANGLE_U` | `DIVERGENCE_HALF_ANGLE` |
| `WAIST_FROM_BEAM_U` | `WAIST_FROM_BEAM` |
| `RAYLEIGH_RANGE_M2_U` | `RAYLEIGH_RANGE_M2` |
| `DIVERGENCE_HALF_ANGLE_M2_U` | `DIVERGENCE_HALF_ANGLE_M2` |
| `GOUY_PHASE_HERMITE_GAUSS_U` | `GOUY_PHASE_HERMITE_GAUSS` |
| `GOUY_PHASE_LAGUERRE_GAUSS_U` | `GOUY_PHASE_LAGUERRE_GAUSS` |
| `THICK_LENS_MATRIX_U` | `THICK_LENS_MATRIX` |
| `THICK_LENS_FOCAL_LENGTH_U` | `THICK_LENS_FOCAL_LENGTH` |
| `THIN_LENS_IMAGE_U` | `THIN_LENS_IMAGE` |
| `ABBE_NUMBER_U` | `ABBE_NUMBER` |
| `PARTIAL_DISPERSION_U` | `PARTIAL_DISPERSION` |
| `AXIAL_COLOUR_U` | `AXIAL_COLOUR` |
| `ACHROMAT_POWERS_U` | `ACHROMAT_POWERS` |
| `SECONDARY_SPECTRUM_U` | `SECONDARY_SPECTRUM` |
| `PROPAGATION_U` | `PROPAGATION` |
| `THIN_LENS_U` | `THIN_LENS` |
| `CURVED_MIRROR_U` | `CURVED_MIRROR` |
| `CURVED_INTERFACE_U` | `CURVED_INTERFACE` |
| `GRIN_MEDIUM_U` | `GRIN_MEDIUM` |
| `REAL_REFRACT_U` | `REAL_REFRACT` |
| `REAL_TRANSFER_U` | `REAL_TRANSFER` |
| `SURFACE_SEIDEL_U` | `SURFACE_SEIDEL` |
| `STOP_SHIFT_SEIDEL_U` | `STOP_SHIFT_SEIDEL` |
| `THIN_LENS_SEIDEL_U` | `THIN_LENS_SEIDEL` |
| `BEST_FORM_SHAPE_U` | `BEST_FORM_SHAPE` |

The functions `SYSTEM_MATRIX` and `SYSTEM_SEIDEL` take a list of elements and have no _U twin. The functions `batch_kernel`, `divergence_half_angle_batch` and `rayleigh_range_batch` are not in Excel today, so they have no _U twin either.

## Errors

A function shows an error in the cell. The cell error depends on the cause.

| Cell | Cause | What to do |
| --- | --- | --- |
| `#NUM!` | An input value is not valid (for example NaN, infinity, zero focal length). Or the inputs are valid but no answer exists (for example an unstable cavity). | Read the hover message. It has the form `name: reason`. Change that input. |
| `#VALUE!` | The call is bad. For example, a mode order is not a whole number in range, or a range has the wrong number of cells. | Read the hover message and correct the argument. |

To handle an error in a worksheet, use `IFERROR`. A failed call gives no partial result. Excel shows `#SPILL!` when occupied cells block an array result. Clear those cells. Excel shows `#NAME?` when it cannot find the function. Check the formula name and load the add-in.

## Number types

- **Numbers:** all sums use 64-bit floating-point numbers (`f64`). No single-precision form exists in Excel.
- **Cell ranges:** a range is read in row order. Use four cells for a matrix, two for a ray or q, and five for Seidel sums. A range of the wrong size can give `#VALUE!`.
- **Light:** it travels toward increasing z. A slope is the height change per unit axial distance in the medium. It is not the index times the slope.
- **Waist position:** it is relative to the reference plane. It is negative before the plane.
- **Glass data:** the add-in has no glass catalogue. You give the indices.
- **Paraxial limit:** results of paraxial functions are good for small ray angles. The functions with `REAL_` in the name trace exact rays.

## Accuracy

The add-in does no arithmetic of its own. The Rust library gives each result. The results of the add-in have the same bits as the results of the Rust library. The library uses `libm` for sine, square root and the other functions of this kind. The reference values come from an independent high-precision calculation. The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) has the bounds.

## Release notes

Newest first. This list shows only what an Excel user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **Unreleased:** this page has a plain-language section for each function. The Office.js add-in is not in AppSource.
- **0.1.1 (2026-12-12):** the C library has a header with every function in `f64` and `f32`.
- **0.1.0 (2026-12-08):** first release of the Rust crate on crates.io. The Excel add-in was not part of this release.

## Help

To report a fault or ask a question, open an issue: [issues](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

The worksheet functions use the 64-bit Rust engine through WebAssembly.
The add-in converts cell ranges to numbers and puts the results in cells.
For details of the signs and units, see [Number types](#number-types).

### Check the same calculations with Node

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
