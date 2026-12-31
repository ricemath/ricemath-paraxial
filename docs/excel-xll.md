# ricemath-paraxial, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

## About

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This page covers Excel. It lists every function that you can call from a cell. Each function is a formula such as `=PARAXIAL.THIN_LENS(0.1)`. The functions are in an Excel add-in file (an XLL) for Windows desktop Excel.

## Install

The add-in is not in a package registry. It is not on Microsoft AppSource. You build it from a checkout of this repository: `https://github.com/ricemath/ricemath-paraxial`.

- **Supported:** 64-bit Excel for Windows only. A 32-bit Excel does not load the add-in. Excel on the web and on Mac does not load an XLL.
- **You need:** Rust with the target `x86_64-pc-windows-gnu`, and the MinGW-w64 compiler `x86_64-w64-mingw32-gcc`.
- **Which add-in to choose:** the XLL (this page) runs in Windows desktop Excel. It needs no web server. An Office add-in (Office.js) would run in Excel on the web, on Mac and on Windows, but this repository does not have one yet. Both would use the same names `PARAXIAL.<ID>`. Load only one of them in a workbook.

Build the XLL from the root of the checkout. The XLL is `target/xll/ricemath_paraxial.xll`.

Load the add-in with these steps. The build produces an unsigned add-in.

1. Copy `ricemath_paraxial.xll` to a trusted folder.
2. Right-click the file, choose Properties, tick **Unblock** on the General tab and press OK. Do this before Excel loads the file.
3. In Excel choose File > Options > Add-ins. Set Manage to Excel Add-ins, press Go, press Browse, select the file and press OK.
4. Windows SmartScreen or Excel may warn that the add-in is from an unsigned publisher. The warning is expected. Continue only for a file that you built yourself.

There is no import line. After the load, type `=PARAXIAL.` in a cell and Excel lists the functions.

## Quick start

Units: choose one length unit for every length and wavelength. Curvature is 1/length. Refractive indices have no unit. Angles are in radians.

**A result.** Type this formula in a cell. It gives the ray matrix of a thin lens with a focal length of 0.1:

```text
=PARAXIAL.THIN_LENS(0.1)
```

The function gives four numbers. Excel 365 spills them over four cells: 1, 0, -10 and 1. In an older Excel, select 4 cells in a row, type the formula and press Ctrl+Shift+Enter.

**An error.** A waist radius below 0 is not valid:

```text
=PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1)
```

The cell shows `#NUM!`. Type a waist radius above 0 to correct it. For the radius 0.001 the cell shows 2.95262467443.

The block below holds real results. A test runs each call in the add-in code and compares the result with the block.

<!-- expected output of the XLL harness example -->
```text
=PARAXIAL.THIN_LENS(0.1) -> {1, 0, -10, 1}
=PARAXIAL.G_PARAMETER(0.5, 2) -> 0
=PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> 2.95262467443
=PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1) -> #NUM!
```

A call can also end with the status NULL_POINTER, PANIC or UNKNOWN_ERROR. These are faults of the add-in, not of your input. Each of the three shows `#VALUE!` in the cell, as `capi/tests/xll_status.c` checks.

## Functions

### Words to know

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

A range argument is a cell range, for example `A1:D1`. In the examples it is an array constant such as `{1, 0, -10, 1}`. An array constant is a list that you type in the formula: a comma starts a new column and a semicolon starts a new row (US settings). An ABCD matrix is a row of four numbers `{A, B, C, D}` (a 1x4 range) or a 2x2 range. A ray is `{height, slope}`. A complex q is `{re, im}`.

| Excel name | What it does |
|---|---|
| [`PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE`](#elliptical_gauss_amplitude) | Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis. |
| [`PARAXIAL.HERMITE_GAUSS_AMPLITUDE`](#hermite_gauss_amplitude) | Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles. |
| [`PARAXIAL.HERMITE_GAUSS_INTENSITY`](#hermite_gauss_intensity) | Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile. |
| [`PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE`](#laguerre_gauss_amplitude) | Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point. |
| [`PARAXIAL.LAGUERRE_GAUSS_INTENSITY`](#laguerre_gauss_intensity) | Tells you how bright a Laguerre-Gauss laser mode is at one point. |
| [`PARAXIAL.TRANSFORM_Q`](#transform_q) | Tells you how a lens system changes a laser beam. |
| [`PARAXIAL.WAIST_AFTER_SYSTEM`](#waist_after_system) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`PARAXIAL.CARDINAL_POINTS`](#cardinal_points) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`PARAXIAL.G_PARAMETER`](#g_parameter) | Gives the g number of one mirror of a cavity. |
| [`PARAXIAL.PROPAGATION`](#propagation) | Gives the matrix for light that travels through free space. |
| [`PARAXIAL.THIN_LENS`](#thin_lens) | Gives the matrix for a thin lens. |
| [`PARAXIAL.CURVED_MIRROR`](#curved_mirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`PARAXIAL.CURVED_INTERFACE`](#curved_interface) | Gives the matrix for one curved surface between two materials. |
| [`PARAXIAL.COMPOSE`](#compose) | Joins two matrices into one. |
| [`PARAXIAL.TRACE_RAY`](#trace_ray) | Follows one ray through a system. |
| [`PARAXIAL.DETERMINANT`](#determinant) | Gives a check number for a matrix. |
| [`PARAXIAL.RAYLEIGH_RANGE`](#rayleigh_range) | Tells you how far a laser beam stays narrow after its waist. |
| [`PARAXIAL.BEAM_RADIUS`](#beam_radius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`PARAXIAL.WAVEFRONT_CURVATURE`](#wavefront_curvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`PARAXIAL.GOUY_PHASE`](#gouy_phase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`PARAXIAL.DIVERGENCE_HALF_ANGLE`](#divergence_half_angle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`PARAXIAL.WAIST_FROM_BEAM`](#waist_from_beam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`PARAXIAL.CAVITY_WAIST`](#cavity_waist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`PARAXIAL.GOUY_PHASE_ONE_PASS`](#gouy_phase_one_pass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`PARAXIAL.THICK_LENS_MATRIX`](#thick_lens_matrix) | Gives the matrix for a lens that has a real thickness. |
| [`PARAXIAL.THICK_LENS_FOCAL_LENGTH`](#thick_lens_focal_length) | Tells you the focal length of a lens that has a real thickness. |
| [`PARAXIAL.THIN_LENS_IMAGE`](#thin_lens_image) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`PARAXIAL.SURFACE_SEIDEL`](#surface_seidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`PARAXIAL.MIRROR_SPOT_RADII`](#mirror_spot_radii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`PARAXIAL.SYSTEM_MATRIX`](#system_matrix) | Joins a list of parts into one matrix. |
| [`PARAXIAL.ABBE_NUMBER`](#abbe_number) | Tells you how much the colour of the light changes the index of a glass. |
| [`PARAXIAL.PARTIAL_DISPERSION`](#partial_dispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`PARAXIAL.AXIAL_COLOUR`](#axial_colour) | Tells you how far the focus of a single lens moves between colours. |
| [`PARAXIAL.SECONDARY_SPECTRUM`](#secondary_spectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`PARAXIAL.GRIN_MEDIUM`](#grin_medium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`PARAXIAL.REAL_REFRACT`](#real_refract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`PARAXIAL.REAL_TRANSFER`](#real_transfer) | Moves one ray straight through free space with no small-angle rule. |
| [`PARAXIAL.STOP_SHIFT_SEIDEL`](#stop_shift_seidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`PARAXIAL.THIN_LENS_SEIDEL`](#thin_lens_seidel) | Tells you the five main image errors of one thin lens. |
| [`PARAXIAL.BEST_FORM_SHAPE`](#best_form_shape) | Tells you the lens shape that gives the least spherical error. |
| [`PARAXIAL.ACHROMAT_POWERS`](#achromat_powers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [`PARAXIAL.DIVERGENCE_HALF_ANGLE_M2`](#divergence_half_angle_m2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`PARAXIAL.GOUY_PHASE_HERMITE_GAUSS`](#gouy_phase_hermite_gauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS`](#gouy_phase_laguerre_gauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`PARAXIAL.MATRIX_FROM_CARDINAL`](#matrix_from_cardinal) | Builds the matrix of a system from its power and principal points. |
| [`PARAXIAL.MATRIX_POWER`](#matrix_power) | Repeats the same system many times. |
| [`PARAXIAL.MODE_MATCHING_DISTANCES`](#mode_matching_distances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [`PARAXIAL.MODE_OVERLAP`](#mode_overlap) | Tells you how well two beams fit each other. |
| [`PARAXIAL.RAYLEIGH_RANGE_M2`](#rayleigh_range_m2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`PARAXIAL.ROUND_TRIP_GOUY`](#round_trip_gouy) | Tells you the Gouy phase of one full round trip. |
| [`PARAXIAL.ROUND_TRIP_Q`](#round_trip_q) | Finds the beam that repeats itself after one round trip. |
| [`PARAXIAL.ROUND_TRIP_STABILITY`](#round_trip_stability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`PARAXIAL.SYSTEM_IMAGE`](#system_image) | Tells you where a whole system makes the image of an object. |
| [`PARAXIAL.SYSTEM_SEIDEL`](#system_seidel) | Tells you the five main image errors of a whole system of surfaces. |

Not in this language: `rayleigh_range_u`, `rayleigh_range_propagate`, `beam_radius_u`, `beam_radius_propagate`, `wavefront_curvature_u`, `wavefront_curvature_propagate`, `gouy_phase_u`, `gouy_phase_propagate`, `divergence_half_angle_u`, `divergence_half_angle_propagate`, `waist_from_beam_u`, `waist_from_beam_propagate`, `rayleigh_range_m2_u`, `rayleigh_range_m2_propagate`, `divergence_half_angle_m2_u`, `divergence_half_angle_m2_propagate`, `gouy_phase_hermite_gauss_u`, `gouy_phase_hermite_gauss_propagate`, `gouy_phase_laguerre_gauss_u`, `gouy_phase_laguerre_gauss_propagate`, `thick_lens_matrix_u`, `thick_lens_matrix_propagate`, `thick_lens_focal_length_u`, `thick_lens_focal_length_propagate`, `thin_lens_image_u`, `thin_lens_image_propagate`, `abbe_number_u`, `abbe_number_propagate`, `partial_dispersion_u`, `partial_dispersion_propagate`, `axial_colour_u`, `axial_colour_propagate`, `achromat_powers_u`, `achromat_powers_propagate`, `waist_after_system_u`, `waist_after_system_propagate`, `mode_matching_distances_u`, `mode_matching_distances_propagate`, `system_image_u`, `system_image_propagate`, `cardinal_points_u`, `cardinal_points_propagate`, `matrix_from_cardinal_u`, `matrix_from_cardinal_propagate`, `g_parameter_u`, `g_parameter_propagate`, `gouy_phase_one_pass_u`, `gouy_phase_one_pass_propagate`, `cavity_waist_u`, `cavity_waist_propagate`, `mirror_spot_radii_u`, `mirror_spot_radii_propagate`, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

### `ELLIPTICAL_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

- **Call:** `=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | length | horizontal distance from the axis. | Finite. |
| `y` | number | length | vertical distance from the axis. | Finite. |
| `z` | number | length | distance along the beam. | Finite. |
| `waist_x` | number | length | waist radius in x. | Finite and above 0. |
| `waist_y` | number | length | waist radius in y. | Finite and above 0. |
| `z0_x` | number | length | place of the waist in x. | Finite. |
| `z0_y` | number | length | place of the waist in y. | Finite. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | length | refractive index of the medium. | Finite and above 0. |

- **Result:** two numbers in one row, the real and the imaginary part of the amplitude, unit 1 per length.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ELLIPTICAL_GAUSS_AMPLITUDE(0, 0, 0, 0.001, 0.001, 0, 0, 1e-6, 1) -> {797.884560803, 0}
```

- **Method:** The product of one Gaussian factor in x and one in y, each with its own waist and waist place, normalised to total power 1. The field has the unit 1 per length.

### `HERMITE_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

- **Call:** `=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(l, m, x, y, z, waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | number | none | mode order in x. | Whole number, 0 or more. |
| `m` | number | none | mode order in y. | Whole number, 0 or more. |
| `x` | number | length | horizontal distance from the axis. | Finite. |
| `y` | number | length | vertical distance from the axis. | Finite. |
| `z` | number | length | distance from the waist. | Finite. |
| `waist_radius` | number | length | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | length | refractive index of the medium. | Finite and above 0. |

- **Result:** two numbers in one row, the real and the imaginary part of the amplitude, unit 1 per length.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.HERMITE_GAUSS_AMPLITUDE(0, 0, 0, 0, 0, 0.001, 1e-6, 1) -> {797.884560803, 0}
```

- **Method:** The Hermite-Gauss mode with total power 1: the time factor is exp(-i k z), the Gouy phase is exp(+i (l+m+1) atan(z/zR)), and 1/R = z/(z^2 + zR^2). The field has the unit 1 per length.

### `HERMITE_GAUSS_INTENSITY`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

- **Call:** `=PARAXIAL.HERMITE_GAUSS_INTENSITY(l, m, x, y, z, waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | number | none | mode order in x. | Whole number, 0 or more. |
| `m` | number | none | mode order in y. | Whole number, 0 or more. |
| `x` | number | length | horizontal distance from the axis. | Finite. |
| `y` | number | length | vertical distance from the axis. | Finite. |
| `z` | number | length | distance from the waist. | Finite. |
| `waist_radius` | number | length | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | length | refractive index of the medium. | Finite and above 0. |

- **Result:** one number, unit 1 per length squared. The intensity.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.HERMITE_GAUSS_INTENSITY(0, 0, 0, 0, 0, 0.001, 1e-6, 1) -> 636619.772368
```

- **Method:** The squared size of the amplitude. The total power is 1, so the unit is 1 per length squared.

### `LAGUERRE_GAUSS_AMPLITUDE`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

- **Call:** `=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(p, l, r, phi, z, waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | number of rings. | Whole number, 0 or more. |
| `l` | number | none | azimuthal order. | Whole number. |
| `r` | number | length | distance from the axis. | 0 or more. |
| `phi` | number | length | angle around the axis, in radians. | Finite. |
| `z` | number | length | distance from the waist. | Finite. |
| `waist_radius` | number | length | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | length | refractive index of the medium. | Finite and above 0. |

- **Result:** two numbers in one row, the real and the imaginary part of the amplitude, unit 1 per length.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.LAGUERRE_GAUSS_AMPLITUDE(0, 0, 0, 0, 0, 0.001, 1e-6, 1) -> {797.884560803, 0}
```

- **Method:** The Laguerre-Gauss mode with total power 1: the time factor is exp(-i k z), the Gouy phase is exp(+i (2p+|l|+1) atan(z/zR)), and 1/R = z/(z^2 + zR^2). The field has the unit 1 per length.

### `LAGUERRE_GAUSS_INTENSITY`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

- **Call:** `=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(p, l, r, phi, z, waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | number of rings. | Whole number, 0 or more. |
| `l` | number | none | azimuthal order. | Whole number. |
| `r` | number | length | distance from the axis. | 0 or more. |
| `phi` | number | length | angle around the axis, in radians. | Finite. |
| `z` | number | length | distance from the waist. | Finite. |
| `waist_radius` | number | length | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | length | refractive index of the medium. | Finite and above 0. |

- **Result:** one number, unit 1 per length squared. The intensity.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.LAGUERRE_GAUSS_INTENSITY(0, 0, 0, 0, 0, 0.001, 1e-6, 1) -> 636619.772368
```

- **Method:** The squared size of the amplitude. The total power is 1, so the unit is 1 per length squared.

### `TRANSFORM_Q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `=PARAXIAL.TRANSFORM_Q(m, q)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | A and D: none; B: length; C: 1/length | the system matrix. All elements are finite. | 1x4 {A, B, C, D}, or 2x2 [A, B; C, D] |
| `q` | range of numbers | length: {re, im} | the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must be above 0. | 2 cells {re, im} |

- **Result:** a row of two numbers {re, im}: the new q, in length. The q parameter after the system.
- **Errors:** `#NUM!` when an element of `m` or a part of `q` is not finite, or the result has no finite value: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.TRANSFORM_Q({1, 0.5, 0, 1}, {0, 1}) -> {0.5, 1}
```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `WAIST_AFTER_SYSTEM`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `=PARAXIAL.WAIST_AFTER_SYSTEM(m, waist, wavelength, index_in, index_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | A and D: none; B: length; C: 1/length | the system matrix. All elements are finite. | 1x4 {A, B, C, D}, or 2x2 [A, B; C, D] |
| `waist` | range of numbers | length: {radius, position} | the waist before the system: its radius and its position. Both are finite. The radius is above 0. | 2 cells {radius, position} |
| `wavelength` | number | length | vacuum wavelength, in your length unit. | Finite and above 0. |
| `index_in` | number | none | index before the system. | Finite and above 0. |
| `index_out` | number | none | index after the system. | Finite and above 0. |

- **Result:** a row of two numbers {radius, position}, both in length. The new waist: its radius and its position.
- **Errors:** `#NUM!` when an input is not finite or is not above 0 where it must be, or the result has no finite value: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.WAIST_AFTER_SYSTEM({1, 0, -10, 1}, {0.001, 0}, 1.064e-06, 1, 1) -> {3.38487642893e-05, 0.0998854261156}
```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `CARDINAL_POINTS`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** `=PARAXIAL.CARDINAL_POINTS(m, index_in, index_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | A and D: none; B: length; C: 1/length | the system matrix. All elements are finite. | 1x4 {A, B, C, D}, or 2x2 [A, B; C, D] |
| `index_in` | number | none | index in front of the system. | Finite and above 0. |
| `index_out` | number | none | index behind the system. | Finite and above 0. |

- **Result:** a row of seven numbers {power, front focal point, back focal point, front principal point, back principal point, front nodal point, back nodal point}. Power is in 1/length. The other six are in length. The power and the places of the focal, principal and nodal points.
- **Errors:** `#NUM!` when an input is not valid, or the system has no power (an afocal system has no finite points): correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.CARDINAL_POINTS({1, 0, -10, 1}, 1, 1) -> {10, -0.1, 0.1, -0, -0, -0, -0}
```

- **Method:** The points are read from the elements of the matrix and the two indices.

### `G_PARAMETER`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `=PARAXIAL.G_PARAMETER(length, curvature)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature` | number | 1/length | mirror curvature, in 1 per your length unit. | Finite. |

- **Result:** one number, unit none. The g number.
- **Errors:** `#NUM!` when `length` is not finite or not above 0, or `curvature` is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.G_PARAMETER(0.5, 2) -> 0
```

- **Method:** One minus the length times the curvature.

### `PROPAGATION`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `=PARAXIAL.PROPAGATION(distance)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap, in your length unit. Any finite number. A negative number moves the ray backward. | Finite. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when `distance` is NaN (not a number) or infinite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.PROPAGATION(0.2) -> {1, 0.2, 0, 1}
```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.

### `THIN_LENS`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `=PARAXIAL.THIN_LENS(focal_length)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens. | Finite. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when `focal_length` is 0, NaN or infinite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.THIN_LENS(0.1) -> {1, 0, -10, 1}
```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `CURVED_MIRROR`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `=PARAXIAL.CURVED_MIRROR(curvature)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1/length | one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror. | Finite. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when `curvature` is NaN or infinite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.CURVED_MIRROR(2) -> {1, 0, -4, 1}
```

- **Method:** The slope changes by minus two times the curvature times the height.

### `CURVED_INTERFACE`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** `=PARAXIAL.CURVED_INTERFACE(curvature, index_before, index_after)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1/length | one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. | Finite. |
| `index_before` | number | none | refractive index in front of the surface. | Finite and above 0. |
| `index_after` | number | none | refractive index behind the surface. | Finite and above 0. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when `curvature` is not finite, or an index is not finite or is not above 0: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.CURVED_INTERFACE(10, 1, 1.5) -> {1, 0, -3.33333333333, 0.666666666667}
```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `COMPOSE`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `=PARAXIAL.COMPOSE(second, first)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | range of numbers | as m | the matrix of the part that light meets second. | 4 cells, as m |
| `first` | range of numbers | as m | the matrix of the part that light meets first. All elements are finite. | 4 cells, as m |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when an element is not finite, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.COMPOSE({1, 0, -10, 1}, {1, 0.2, 0, 1}) -> {1, 0.2, -10, -1}
```

- **Method:** The two matrices are multiplied, with `second` on the left.

### `TRACE_RAY`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `=PARAXIAL.TRACE_RAY(m, ray)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | A and D: none; B: length; C: 1/length | the system matrix, with finite elements. | 1x4 {A, B, C, D}, or 2x2 [A, B; C, D] |
| `ray` | range of numbers | {height (length), slope (radian)} | the start height, in your length unit, and the start slope, in radians. Both are finite. | 2 cells {height, slope} |

- **Result:** a row of two numbers {height, slope}. A ray with the new height and slope.
- **Errors:** `#NUM!` when the matrix or the ray is not finite, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.TRACE_RAY({1, 0, -10, 1}, {0.001, 0}) -> {0.001, -0.01}
```

- **Method:** The matrix is multiplied by the height and slope of the ray.

### `DETERMINANT`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `=PARAXIAL.DETERMINANT(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | A and D: none; B: length; C: 1/length | a matrix with finite elements. | 1x4 {A, B, C, D}, or 2x2 [A, B; C, D] |

- **Result:** one number, unit none. One number.
- **Errors:** `#NUM!` when an element is not finite, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.DETERMINANT({1, 0, -10, 1}) -> 1
```

- **Method:** The product of the two diagonal elements minus the product of the other two.

### `RAYLEIGH_RANGE`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `=PARAXIAL.RAYLEIGH_RANGE(waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index of the medium. | Finite and above 0. |

- **Result:** one number, unit length. The Rayleigh range, in your length unit.
- **Errors:** `#NUM!` when an input is not finite or is not above 0, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> 2.95262467443
```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `BEAM_RADIUS`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `=PARAXIAL.BEAM_RADIUS(waist_radius, rayleigh_range, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius at the waist, in your length unit. | Finite and above 0. |
| `rayleigh_range` | number | length | the Rayleigh range, in the same unit. | Finite and above 0. |
| `z` | number | length | distance from the waist, in the same unit. | Finite. Positive is after the waist. |

- **Result:** one number, unit length. The beam radius at `z`, in your length unit.
- **Errors:** `#NUM!` when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.BEAM_RADIUS(0.001, 2.95, 1) -> 0.00105589275438
```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `WAVEFRONT_CURVATURE`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `=PARAXIAL.WAVEFRONT_CURVATURE(rayleigh_range, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | length | distance from the waist, in the same unit. | Finite. |

- **Result:** one number, unit 1/length. The curvature, in 1 per your length unit. It is 0 at the waist.
- **Errors:** `#NUM!` when `rayleigh_range` is not finite or not above 0, or `z` is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.WAVEFRONT_CURVATURE(2.95, 1) -> 0.103066220046
```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `GOUY_PHASE`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `=PARAXIAL.GOUY_PHASE(rayleigh_range, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | length | distance from the waist, in the same unit. | Finite. |

- **Result:** one number, unit radian. The phase, in radians.
- **Errors:** `#NUM!` when `rayleigh_range` is not finite or not above 0, or `z` is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.GOUY_PHASE(2.95, 1) -> 0.32682665293
```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.

### `DIVERGENCE_HALF_ANGLE`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `=PARAXIAL.DIVERGENCE_HALF_ANGLE(waist_radius, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |

- **Result:** one number, unit radian. The half angle, in radians.
- **Errors:** `#NUM!` when an input is not finite or is not above 0: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.DIVERGENCE_HALF_ANGLE(0.001, 1.064e-06, 1) -> 0.0003386817189
```

- **Method:** The wavelength divided by pi, the index and the waist radius.

### `WAIST_FROM_BEAM`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** `=PARAXIAL.WAIST_FROM_BEAM(beam_radius, curvature, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | number | length | radius at the measured place, in your length unit. | Finite and above 0. |
| `curvature` | number | 1/length | wave front curvature there, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |

- **Result:** a row of two numbers {radius, position}, both in length. A waist: its radius and its distance from the measured place.
- **Errors:** `#NUM!` when an input is not finite or is not above 0 where it must be, or the result is too large: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.WAIST_FROM_BEAM(0.002, 5, 1.064e-06, 1) -> {3.38633168603e-05, -0.199942663789}
```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `CAVITY_WAIST`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `=PARAXIAL.CAVITY_WAIST(length, curvature_1, curvature_2, wavelength)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | wavelength in the cavity, in the same length unit. | Finite and above 0. |

- **Result:** a row of two numbers {radius, position}, both in length. A waist: its radius and its distance from the first mirror.
- **Errors:** `#NUM!` when an input is not valid, or the cavity is not stable and has no steady beam: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.CAVITY_WAIST(0.5, 1, 1, 1.064e-06) -> {0.000382953634507, 0.25}
```

- **Method:** The waist comes from the g numbers of the two mirrors.

### `GOUY_PHASE_ONE_PASS`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `=PARAXIAL.GOUY_PHASE_ONE_PASS(length, curvature_1, curvature_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite. |

- **Result:** one number, unit radian. The phase, in radians.
- **Errors:** `#NUM!` when an input is not valid, or the cavity is not stable: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.GOUY_PHASE_ONE_PASS(0.5, 1, 1) -> 1.0471975512
```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `THICK_LENS_MATRIX`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `=PARAXIAL.THICK_LENS_MATRIX(curvature_1, curvature_2, thickness, lens_index, medium_index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1/length | curvature of the first face, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1/length | curvature of the second face, in 1 per your length unit. | Finite. |
| `thickness` | number | length | thickness on the axis, in your length unit. | Finite. |
| `lens_index` | number | none | index of the glass. | Finite and above 0. |
| `medium_index` | number | none | index around the lens. | Finite and above 0. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when an input is not valid, or an element of the result is too large: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.THICK_LENS_MATRIX(10, -10, 0.005, 1.5, 1) -> {0.983333333333, 0.00333333333333, -9.91666666667, 0.983333333333}
```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.

### `THICK_LENS_FOCAL_LENGTH`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `=PARAXIAL.THICK_LENS_FOCAL_LENGTH(curvature_1, curvature_2, thickness, lens_index, medium_index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1/length | curvature of the first face, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1/length | curvature of the second face, in 1 per your length unit. | Finite. |
| `thickness` | number | length | thickness on the axis, in your length unit. | Finite. |
| `lens_index` | number | none | index of the glass. | Finite and above 0. |
| `medium_index` | number | none | index around the lens. | Finite and above 0. |

- **Result:** one number, unit length. The focal length, in your length unit.
- **Errors:** `#NUM!` when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.THICK_LENS_FOCAL_LENGTH(10, -10, 0.005, 1.5, 1) -> 0.100840336134
```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `THIN_LENS_IMAGE`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `=PARAXIAL.THIN_LENS_IMAGE(focal_length, object_distance)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. | Finite and not 0. |
| `object_distance` | number | length | distance from the object to the lens, in the same unit. | Finite. |

- **Result:** a row of two numbers {distance, magnification}. An image: its distance behind the lens and its magnification.
- **Errors:** `#NUM!` when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.THIN_LENS_IMAGE(0.1, 0.2) -> {0.2, -1}
```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `SURFACE_SEIDEL`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** `=PARAXIAL.SURFACE_SEIDEL(curvature, index_before, index_after, marginal, chief)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1/length | curvature of the surface, in 1 per your length unit. | Finite. |
| `index_before` | number | none | index before the surface. | Finite and above 0. |
| `index_after` | number | none | index after the surface. | Finite and above 0. |
| `marginal` | range of numbers | {height (length), slope (radian)} | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. | 2 cells {height, slope} |
| `chief` | range of numbers | {height (length), slope (radian)} | the chief ray (a ray through the centre of the opening), as height and slope. Finite. | 2 cells {height, slope} |

- **Result:** a row of five numbers {spherical, coma, astigmatism, petzval, distortion}, each in length. The five Seidel sums for the surface.
- **Errors:** `#NUM!` when an input is not finite, an index is not above 0, or a sum is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.SURFACE_SEIDEL(10, 1, 1.5, {0.01, 0}, {0.005, 0.01}) -> {2.22222222222e-06, 1.33333333333e-06, 8e-07, 3.33333333333e-08, 5e-07}
```

- **Method:** The third-order formulas of Seidel for a spherical surface.

### `MIRROR_SPOT_RADII`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `=PARAXIAL.MIRROR_SPOT_RADII(length, curvature_1, curvature_2, wavelength)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | wavelength in the cavity, in the same length unit. | Finite and above 0. |

- **Result:** a row of two numbers {radius at mirror 1, radius at mirror 2}, in length. Two radii: on the first mirror and on the second mirror.
- **Errors:** `#NUM!` when an input is not valid, or the cavity is not stable: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.MIRROR_SPOT_RADII(0.5, 1, 1, 1.064e-06) -> {0.00044219676794, 0.00044219676794}
```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `SYSTEM_MATRIX`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `=PARAXIAL.SYSTEM_MATRIX(elements)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | range of numbers | as m, one matrix on each row | a list of matrices in the order that the light meets them. Each element is finite. | N rows of 4 cells, N from 1 to 64 |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix of the whole system. A ray matrix.
- **Errors:** `#NUM!` when an element is not finite, or a product is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.SYSTEM_MATRIX({1, 0.2, 0, 1; 1, 0, -10, 1}) -> {1, 0.2, -10, -1}
```

- **Method:** The matrices are multiplied in order, with the first part on the right.

### `ABBE_NUMBER`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `=PARAXIAL.ABBE_NUMBER(index_d, index_f, index_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | number | none | index at the yellow d line. | Finite and above 0. |
| `index_f` | number | none | index at the blue F line. | Finite and above 0. |
| `index_c` | number | none | index at the red C line. | Finite and above 0, and not equal to `index_f`. |

- **Result:** one number, unit none. The Abbe number. A high number means little colour spread.
- **Errors:** `#NUM!` when an index is not valid, `index_f` equals `index_c`, or the result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ABBE_NUMBER(1.5168, 1.5224, 1.5143) -> 63.8024691358
```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `PARTIAL_DISPERSION`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** `=PARAXIAL.PARTIAL_DISPERSION(index_short, index_long, index_f, index_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | number | none | index at the shorter wavelength. | Finite and above 0. |
| `index_long` | number | none | index at the longer wavelength. | Finite and above 0. |
| `index_f` | number | none | index at the F line. | Finite and above 0. |
| `index_c` | number | none | index at the C line. | Finite and above 0, and not equal to `index_f`. |

- **Result:** one number, unit none. The partial dispersion, a number without a unit.
- **Errors:** `#NUM!` when an index is not valid, `index_f` equals `index_c`, or the result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.PARTIAL_DISPERSION(1.5293, 1.5224, 1.5224, 1.5143) -> 0.851851851852
```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `AXIAL_COLOUR`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `=PARAXIAL.AXIAL_COLOUR(focal_length, abbe)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. | Finite and not 0. |
| `abbe` | number | none | Abbe number of the glass. | Finite and not 0. |

- **Result:** one number, unit length. The focus shift, in your length unit.
- **Errors:** `#NUM!` when an input is not finite or is 0, or the result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.AXIAL_COLOUR(0.1, 64.17) -> 0.00155836060464
```

- **Method:** The focal length divided by the Abbe number.

### `SECONDARY_SPECTRUM`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `=PARAXIAL.SECONDARY_SPECTRUM(focal_length, partial_1, abbe_1, partial_2, abbe_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length of the pair, in your length unit. | Finite and not 0. |
| `partial_1` | number | none | partial dispersion of the first glass. | Finite. |
| `abbe_1` | number | none | Abbe number of the first glass. | Finite and not 0. |
| `partial_2` | number | none | partial dispersion of the second glass. | Finite. |
| `abbe_2` | number | none | Abbe number of the second glass. | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** one number, unit length. The focus shift that stays, in your length unit.
- **Errors:** `#NUM!` when an input is not valid, the two Abbe numbers are equal, or the result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.SECONDARY_SPECTRUM(0.1, 0.5349, 64.17, 0.5987, 36.37) -> -0.000229496402878
```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `GRIN_MEDIUM`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `=PARAXIAL.GRIN_MEDIUM(length, gradient)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | length of the rod, in your length unit. | Finite. |
| `gradient` | number | 1/length | strength of the index change, in 1 per your length unit. | Finite. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix. A ray matrix.
- **Errors:** `#NUM!` when an input is not finite, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.GRIN_MEDIUM(0.01, 100) -> {0.540302305868, 0.00841470984808, -84.1470984808, 0.540302305868}
```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `REAL_REFRACT`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `=PARAXIAL.REAL_REFRACT(curvature, index_before, index_after, ray)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1/length | one divided by the radius, in 1 per your length unit. | Finite. |
| `index_before` | number | none | index before the surface. | Finite and above 0. |
| `index_after` | number | none | index after the surface. | Finite and above 0. |
| `ray` | range of numbers | {height (length), slope (radian)} | the height and the tangent of the slope angle. Both are finite. | 2 cells {height, slope} |

- **Result:** a row of two numbers {height, slope}. A ray after the surface.
- **Errors:** `#NUM!` when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection): correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.REAL_REFRACT(10, 1, 1.5, {0.01, 0.02}) -> {0.0100201919102, -0.0202015950548}
```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.

### `REAL_TRANSFER`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `=PARAXIAL.REAL_TRANSFER(distance, ray)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap, in your length unit. | Finite. |
| `ray` | range of numbers | {height (length), slope (radian)} | the height and the tangent of the slope angle. Both are finite. | 2 cells {height, slope} |

- **Result:** a row of two numbers {height, slope}. A ray at the end of the gap.
- **Errors:** `#NUM!` when an input is not finite, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.REAL_TRANSFER(0.1, {0.01, 0.02}) -> {0.012, 0.02}
```

- **Method:** The height grows by the tangent of the slope times the distance.

### `STOP_SHIFT_SEIDEL`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `=PARAXIAL.STOP_SHIFT_SEIDEL(sums, e)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | range of numbers | length: five Seidel sums | the five Seidel sums for the first stop place. Finite. | 5 cells |
| `e` | number | none | the stop shift, a number without a unit. | Finite. |

- **Result:** a row of five numbers {spherical, coma, astigmatism, petzval, distortion}, each in length. The five Seidel sums for the new stop place.
- **Errors:** `#NUM!` when an input is not finite, or a result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.STOP_SHIFT_SEIDEL({0.1, 0.2, 0.3, 0.4, 0.5}, 0.5) -> {0.1, 0.25, 0.525, 0.4, 1.3125}
```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `THIN_LENS_SEIDEL`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `=PARAXIAL.THIN_LENS_SEIDEL(power, lens_index, shape, position, height, lagrange)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1/length | power of the lens, in 1 per your length unit. | Finite and not 0. |
| `lens_index` | number | none | index of the glass. | Finite and above 1. |
| `shape` | number | none | the shape factor of the lens. | Finite. |
| `position` | number | none | the object position factor. | Finite. |
| `height` | number | length | marginal ray height at the lens, in your length unit. | Finite. |
| `lagrange` | number | length | the Lagrange invariant of the system. | Finite. |

- **Result:** a row of five numbers {spherical, coma, astigmatism, petzval, distortion}, each in length. The five Seidel sums for the lens.
- **Errors:** `#NUM!` when an input is not valid, or a sum is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.THIN_LENS_SEIDEL(10, 1.5, 0.5, 0, 0.01, 0.001) -> {2.83333333333e-05, 8.33333333333e-06, 1e-05, 6.66666666667e-06, 0}
```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `BEST_FORM_SHAPE`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `=PARAXIAL.BEST_FORM_SHAPE(lens_index, position)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | number | none | index of the glass. | Finite and above 1. |
| `position` | number | none | the object position factor. | Finite. |

- **Result:** one number, unit none. The shape factor of the best lens.
- **Errors:** `#NUM!` when an input is not finite, `lens_index` is not above 1, or the result is not finite: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.BEST_FORM_SHAPE(1.5, 0) -> -0
```

- **Method:** The shape that sets the spherical sum to its smallest value.

### `ACHROMAT_POWERS`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:** `=PARAXIAL.ACHROMAT_POWERS(power, abbe_1, abbe_2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1/length | total power of the doublet. | Finite. |
| `abbe_1` | number | none | Abbe number of the first glass. | Finite and not equal to `abbe_2`. |
| `abbe_2` | number | none | Abbe number of the second glass. | Finite. |

- **Result:** a row of two numbers {power_1, power_2}, unit 1/length. The element powers.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ACHROMAT_POWERS(10, 60, 30) -> {20, -10}
```

- **Method:** The two powers split the total power so that the power of each lens divided by its Abbe number adds up to 0.

### `DIVERGENCE_HALF_ANGLE_M2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `=PARAXIAL.DIVERGENCE_HALF_ANGLE_M2(waist_radius, wavelength, index, m2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | waist radius. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum, same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |
| `m2` | number | none | beam quality factor M squared. | Finite and at least 1. |

- **Result:** one number, unit radian. The half angle of the beam.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.DIVERGENCE_HALF_ANGLE_M2(0.001, 0.0000006328, 1, 2) -> 0.000402852991954
```

- **Method:** The small angle form: M squared times wavelength divided by pi times index times waist radius.

### `GOUY_PHASE_HERMITE_GAUSS`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:** `=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(rayleigh_range, z, m, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | Rayleigh range. | Finite and above 0. |
| `z` | number | length | distance from the waist. | Finite. |
| `m` | number | none | mode order in x. | Whole number, 0 or more. |
| `n` | number | none | mode order in y. | Whole number, 0 or more. |

- **Result:** one number, unit radian. The Gouy phase.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(1, 1, 1, 2) -> 3.14159265359
```

- **Method:** The fundamental Gouy phase, the arc tangent of z over the Rayleigh range, times m plus n plus 1.

### `GOUY_PHASE_LAGUERRE_GAUSS`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:** `=PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS(rayleigh_range, z, p, l)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | Rayleigh range. | Finite and above 0. |
| `z` | number | length | distance from the waist. | Finite. |
| `p` | number | none | radial order. | Whole number, 0 or more. |
| `l` | number | none | azimuthal order. | Whole number; its sign does not matter. |

- **Result:** one number, unit radian. The Gouy phase.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.GOUY_PHASE_LAGUERRE_GAUSS(1, 1, 1, -2) -> 3.92699081699
```

- **Method:** The fundamental Gouy phase times two p plus the absolute value of l plus 1.

### `MATRIX_FROM_CARDINAL`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** `=PARAXIAL.MATRIX_FROM_CARDINAL(power, front_principal_point, back_principal_point, index_in, index_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1/length | power of the system. | Finite. |
| `front_principal_point` | number | length | position of the front principal point. | Finite. |
| `back_principal_point` | number | length | position of the back principal point. | Finite. |
| `index_in` | number | none | index before the system. | Finite and above 0. |
| `index_out` | number | none | index after the system. | Finite and above 0. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.MATRIX_FROM_CARDINAL(10, 0.01, -0.01, 1, 1) -> {0.9, 0.019, -10, 0.9}
```

- **Method:** The matrix of two shifts around a thin element of the given power.

### `MATRIX_POWER`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:** `=PARAXIAL.MATRIX_POWER(m, n)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | as m | the ray matrix, 4 cells. | All elements are finite. |
| `n` | number | none | the number of times. | Whole number, 0 or more. |

- **Result:** a row of four numbers {A, B, C, D}: the ray matrix.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.MATRIX_POWER({1, 0.1, -2, 0.8}, 3) -> {0.44, 0.224, -4.48, -0.008}
```

- **Method:** Repeated squaring of the matrix.

### `MODE_MATCHING_DISTANCES`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** `=PARAXIAL.MODE_MATCHING_DISTANCES(waist_in, waist_out, focal_length, wavelength, index)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | number | length | waist radius of the input beam. | Finite and above 0. |
| `waist_out` | number | length | waist radius wanted. | Finite and above 0. |
| `focal_length` | number | length | focal length of the lens. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |

- **Result:** a row of two numbers {distance_in, distance_out}, unit length. The distances from the waists to the lens.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.MODE_MATCHING_DISTANCES(0.001, 0.0001, 0.6283185307179587, 0.000001, 1) -> {6.06971662342, 0.682732511645}
```

- **Method:** The two Gaussian beams are matched at the lens by the condition of the beam parameter.

### `MODE_OVERLAP`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** `=PARAXIAL.MODE_OVERLAP(q1, q2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | range of numbers | length | beam parameter of the first beam, 2 cells {re, im}. | The imaginary part is above 0. |
| `q2` | range of numbers | length | beam parameter of the second beam, 2 cells {re, im}. | The imaginary part is above 0. |

- **Result:** one number, unit none. The power overlap.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.MODE_OVERLAP({0, 1}, {0.5, 2}) -> 0.864864864865
```

- **Method:** The overlap integral of the two Gaussian modes, written with the two q values.

### `RAYLEIGH_RANGE_M2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `=PARAXIAL.RAYLEIGH_RANGE_M2(waist_radius, wavelength, index, m2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | waist radius. | Finite and above 0. |
| `wavelength` | number | length | wavelength in vacuum, same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |
| `m2` | number | none | beam quality factor M squared. | Finite and at least 1. |

- **Result:** one number, unit length. The Rayleigh range.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.RAYLEIGH_RANGE_M2(0.001, 0.0000006328, 1, 2) -> 2.48229508027
```

- **Method:** Pi times index times waist radius squared, divided by M squared times wavelength.

### `ROUND_TRIP_GOUY`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** `=PARAXIAL.ROUND_TRIP_GOUY(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | as m | round trip matrix, 4 cells. | Stable cavity: the matrix has determinant 1 and absolute half trace below 1. |

- **Result:** one number, unit radian. The Gouy phase of the round trip.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ROUND_TRIP_GOUY({0.5, 1, 0.75, 0.5}) -> 1.0471975512
```

- **Method:** The arc cosine of half the trace, with the sign of B.

### `ROUND_TRIP_Q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** `=PARAXIAL.ROUND_TRIP_Q(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | as m | round trip matrix, 4 cells. | Stable cavity: the matrix has determinant 1 and absolute half trace below 1. |

- **Result:** a row of two numbers {re, im}, unit length. The beam parameter q.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ROUND_TRIP_Q({0.5, 1, 0.75, 0.5}) -> {0, 1.15470053838}
```

- **Method:** The fixed point of the q transform of the matrix.

### `ROUND_TRIP_STABILITY`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** `=PARAXIAL.ROUND_TRIP_STABILITY(m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | as m | round trip matrix, 4 cells. | All elements are finite. |

- **Result:** one number, unit none. Half of the trace of the matrix.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.ROUND_TRIP_STABILITY({0.5, 1, 0.75, 0.5}) -> 0.5
```

- **Method:** Half of A plus D.

### `SYSTEM_IMAGE`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** `=PARAXIAL.SYSTEM_IMAGE(m, object_distance)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | range of numbers | as m | system matrix, 4 cells. | All elements are finite. |
| `object_distance` | number | length | distance from the object to the first plane. | Finite. |

- **Result:** a row of two numbers {distance, magnification}. The image distance and the magnification.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.SYSTEM_IMAGE({1, 0.1, -10, 0}, 0.2) -> {0.15, -0.5}
```

- **Method:** The ray from the object plane is traced to the plane where the height does not depend on the slope.

### `SYSTEM_SEIDEL`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:** `=PARAXIAL.SYSTEM_SEIDEL(curvatures, indices, gaps, marginal, chief)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | range of numbers | 1/length | curvature of each surface. | Finite; at least 1 surface. |
| `indices` | range of numbers | none | index of each space, one more than surfaces. | Finite and above 0. |
| `gaps` | range of numbers | length | distance between surfaces, one fewer than surfaces. | Finite. |
| `marginal` | range of numbers | as ray | marginal ray {height, slope}, 2 cells. | Finite. |
| `chief` | range of numbers | as ray | chief ray {height, slope}, 2 cells. | Finite. |

- **Result:** a row of five numbers {spherical, coma, astigmatism, field curvature, distortion}.
- **Errors:** `#NUM!` when an input is not finite or outside its limit, or the result is too large for the number type: correct that input. `#VALUE!` when an argument is not a number or a range has the wrong shape: give numbers in the shape of the table.
- **Example:**

<!-- xll-example -->
```text
=PARAXIAL.SYSTEM_SEIDEL({10, -10}, {1, 1.5, 1}, {0.005}, {1, 0}, {0, -0.1}) -> {3173.5145544, 11.9738674769, 0.0905072106481, 0.0666666666667, -6.67585648148e-05}
```

- **Method:** The sums of the surface contributions of all surfaces, with the rays traced through the system.

## Uncertainty

Use this section when you have a measured value and its standard deviation. The calls in the sections above stay as they are. Existing formulas do not change.

A cell holds one number, so the name `RAYLEIGH_RANGE` cannot also take a standard deviation. Each function that the add-in has, and that the scope list marks, has a twin with `_U` at the end. The arguments of the twin are the inputs in the same order as the plain function, then one standard deviation for each input in the same order. A standard deviation has the unit of its input. An empty standard deviation cell counts as 0.

The result is a row for each output: value, std_dev, note. The value is the same number as in the plain call. The note cell is empty, or it says `near_limit:` and the name of an input that is within 2 standard deviations of its limit. An output that cannot be given has `#N/A` in the first two cells and the reason in the note cell. A standard deviation that is negative, infinite or not a number gives the error for bad input, and the text names std_dev.

The plain call and the call with standard deviations, side by side (waist radius 1 mm with 0.01 mm, wavelength 632.8 nm with 1 nm, index 1 exact):

```text
=PARAXIAL.RAYLEIGH_RANGE(0.001, 0.0000006328, 1)
4.96459016054

=PARAXIAL.RAYLEIGH_RANGE_U(0.001, 0.0000006328, 1, 0.00001, 0.000000001, 0)
4.96459016054, 0.0996012701110, (empty)
```

The list of the `_U` functions is in [the add-in page](excel.md#uncertainty). The functions `SYSTEM_MATRIX` and `SYSTEM_SEIDEL` take a list of elements and have no `_U` twin. A function that Excel does not have today is not in scope.

## Errors

Excel shows an error value in the cell. The add-in gives two of them.

- `#NUM!`: the library reports a value that is not valid or has no result. Examples: a negative waist radius, a singular matrix, or a number that is not finite. The **Errors** line of each function names the cause. Correct the number. `SYSTEM_MATRIX` with more than 64 rows also gives `#NUM!`.
- `#VALUE!`: an argument is not a number, a range has the wrong shape (for example 3 cells for a ray), a range has text or an empty cell, or Excel cannot convert the argument. Correct the range.

## Number types

- **Inputs:** numbers as the Excel `double` (64 bit). A range holds numbers only.
- **Single precision:** the add-in has no single precision. Every result is a `double`.
- **Results with many numbers:** the result is a row. The row of a ray matrix is `{A, B, C, D}`.
- **Light:** it travels along increasing z. Ray slopes are not reduced. Mirrors are unfolded.
- **Waist position:** it is relative to the reference plane, and negative before the plane. For `CAVITY_WAIST`, it is the distance from mirror 1.
- **`CARDINAL_POINTS`:** the front and back coordinates are relative to the input and output planes.
- **`MIRROR_SPOT_RADII`:** it gives the radius at mirror 1, then at mirror 2.

## Accuracy

The add-in gives the same bits as the C library of this repository, for each function. The add-in does no arithmetic of its own. The test of the add-in checks this for every row of the reference data: the largest difference is 0 bits. The tests of the Rust library compare it with reference values from an independent high-precision calculation. Each function has its own bound. The bounds and the largest errors are in the [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json).

## Release notes

Newest first. This list shows only what an Excel user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** this page has a plain-language section for each function, with a checked example.
- **0.1.1 (2026-12-12):** the Excel add-in (XLL) has the 35 functions `PARAXIAL.<ID>`. You build it from a checkout of this repository. It is not in a package registry and it is not signed.
- **0.1.0 (2026-12-08):** first release of the Rust crate on crates.io, with 25 functions. The Excel add-in was not part of this release.

## Help

To report a fault or ask a question, open an issue: [issues](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

The XLL is a native add-in that calls the C library of `capi/` (see [c-api.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md)). The C function of each Excel name is `rm_paraxial_<lower case name>`, for example `rm_paraxial_thin_lens` for `PARAXIAL.THIN_LENS`.

Enum numbers used by the add-in: value types `xltypeNum` 1, `xltypeStr` 2, `xltypeErr` 16, `xltypeMulti` 64; error codes `xlerrValue` 15 and `xlerrNum` 36. The XLL registers each function with the Excel type string of its shape (`Q` for a value or range, `B` for a double, `$` for thread-safe).

### Build checks

The gate also uses wine to run the tests. The command `tools/gate.sh` runs the whole build and every test. The command stops if a required build or test tool is missing.

Run `tools/gate.sh`. The XLL steps need mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust target `x86_64-pc-windows-gnu` and, for the harness, wine. A missing required tool stops the gate. The build has no signing step and no certificate placeholder.

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror` and the conversion, shadow, cast and null checks of `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck --platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. Its prefix is `target/xll/wine`.
- The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`, so wine does not ask for Mono or Gecko.
- The exception syntax of the lint rule is a `NOLINT(<check>): <reason>` comment on the smallest line; each one is counted in `tools/lint/baseline.txt`.
- The harness replays every fixture row, checks bit parity with the C library, and checks this document: it names every registered Excel id, its first example block equals the output of the exported UDFs, and each function has an `xll-example` block that it runs and compares.

### The declarations

`excel-xll/src/xll_abi.h` holds our own text of the Excel interface declarations, written from the public reference. They carry the licence of this crate (MIT OR Apache-2.0). No Microsoft SDK file is in the tree or fetched. The size checks (`_Static_assert` on the size of `XLOPER12` and the offset of its type field) pin the layout, so a wrong declaration fails the build.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
