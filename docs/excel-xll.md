# ricemath-paraxial, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

In Excel you type the formula in a cell, for example `=PARAXIAL.THIN_LENS(0.1)`. The library adds 35 such functions. Each function name starts with `PARAXIAL.`.

## Install

There are two ways to add the functions to Excel:

- **The XLL add-in** is a native file for Excel on Windows. It needs no web server and is faster on large sheets. This page describes it.
- **The Office add-in** (Office.js) runs in Excel on the web, on Mac and on Windows. Where it exists, it uses the same names `PARAXIAL.<ID>`. It is not part of this release.

Choose the XLL add-in if you use Excel for Windows on a desktop. Load only one of the two add-ins in a workbook.

**Supported:** 64-bit Excel for Windows. A 32-bit Excel does not load the XLL. Version 0.1.1 is not in a registry and has no download: you build it from a checkout of the repository. The file is not signed (the owner decided that the XLL is never signed).

To build the file, run `tools/gate.sh` in the checkout. The build needs mingw-w64 (`x86_64-w64-mingw32-gcc`) and the Rust target `x86_64-pc-windows-gnu`. The output is `target/xll/ricemath_paraxial.xll`.

To load the file in Excel:

1. Copy `ricemath_paraxial.xll` to a trusted folder.
2. The add-in is not signed. Right-click the file, choose Properties, tick **Unblock** on the General tab and press OK. Do this before Excel loads the file.
3. In Excel choose File > Options > Add-ins. Set Manage to Excel Add-ins, press Go, press Browse, select the file and press OK.
4. Windows SmartScreen or Excel may warn that the add-in is from an unsigned publisher. Continue only for a file that you built yourself.

**Import line:** none. After the file is loaded, the functions work in every cell of every workbook.

## Quick start

Type these formulas in cells. The first three give a result. The last one shows an error: a negative waist radius is not allowed, so Excel shows `#NUM!`.

<!-- expected output of the XLL harness example -->
```text
=PARAXIAL.THIN_LENS(0.1) -> {1, 0, -10, 1}
=PARAXIAL.G_PARAMETER(0.5, 2) -> 0
=PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> 2.95262467443
=PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1) -> #NUM!
```

The first line gives four numbers (a ray matrix). Excel 365 puts them in four cells in a row. Older Excel needs an array formula: select 4 cells in a row, type the formula and press Ctrl+Shift+Enter.

## Functions

**Units:** choose one length unit for every length and wavelength (for example metres). Curvature is 1/length. Refractive indices have no unit. Angles are in radians. A ray matrix is a range of 4 cells `A, B, C, D` (a 1x4 range or a 2x2 range, read row by row). A ray is a range of 2 cells `height, slope`. A complex q is a range of 2 cells `real, imaginary`.

| Excel name | Arguments | C function |
|---|---|---|
| [`PARAXIAL.TRANSFORM_Q`](#transform_q) | m, q | `rm_paraxial_transform_q` |
| [`PARAXIAL.WAIST_AFTER_SYSTEM`](#waist_after_system) | m, waist, wavelength, index_in, index_out | `rm_paraxial_waist_after_system` |
| [`PARAXIAL.CARDINAL_POINTS`](#cardinal_points) | m, index_in, index_out | `rm_paraxial_cardinal_points` |
| [`PARAXIAL.G_PARAMETER`](#g_parameter) | length, curvature | `rm_paraxial_g_parameter` |
| [`PARAXIAL.PROPAGATION`](#propagation) | distance | `rm_paraxial_propagation` |
| [`PARAXIAL.THIN_LENS`](#thin_lens) | focal_length | `rm_paraxial_thin_lens` |
| [`PARAXIAL.CURVED_MIRROR`](#curved_mirror) | curvature | `rm_paraxial_curved_mirror` |
| [`PARAXIAL.CURVED_INTERFACE`](#curved_interface) | curvature, index_before, index_after | `rm_paraxial_curved_interface` |
| [`PARAXIAL.COMPOSE`](#compose) | second, first | `rm_paraxial_compose` |
| [`PARAXIAL.TRACE_RAY`](#trace_ray) | m, ray | `rm_paraxial_trace_ray` |
| [`PARAXIAL.DETERMINANT`](#determinant) | m | `rm_paraxial_determinant` |
| [`PARAXIAL.RAYLEIGH_RANGE`](#rayleigh_range) | waist_radius, wavelength, index | `rm_paraxial_rayleigh_range` |
| [`PARAXIAL.BEAM_RADIUS`](#beam_radius) | waist_radius, rayleigh_range, z | `rm_paraxial_beam_radius` |
| [`PARAXIAL.WAVEFRONT_CURVATURE`](#wavefront_curvature) | rayleigh_range, z | `rm_paraxial_wavefront_curvature` |
| [`PARAXIAL.GOUY_PHASE`](#gouy_phase) | rayleigh_range, z | `rm_paraxial_gouy_phase` |
| [`PARAXIAL.DIVERGENCE_HALF_ANGLE`](#divergence_half_angle) | waist_radius, wavelength, index | `rm_paraxial_divergence_half_angle` |
| [`PARAXIAL.WAIST_FROM_BEAM`](#waist_from_beam) | beam_radius, curvature, wavelength, index | `rm_paraxial_waist_from_beam` |
| [`PARAXIAL.CAVITY_WAIST`](#cavity_waist) | length, curvature_1, curvature_2, wavelength | `rm_paraxial_cavity_waist` |
| [`PARAXIAL.GOUY_PHASE_ONE_PASS`](#gouy_phase_one_pass) | length, curvature_1, curvature_2 | `rm_paraxial_gouy_phase_one_pass` |
| [`PARAXIAL.THICK_LENS_MATRIX`](#thick_lens_matrix) | curvature_1, curvature_2, thickness, lens_index, medium_index | `rm_paraxial_thick_lens_matrix` |
| [`PARAXIAL.THICK_LENS_FOCAL_LENGTH`](#thick_lens_focal_length) | curvature_1, curvature_2, thickness, lens_index, medium_index | `rm_paraxial_thick_lens_focal_length` |
| [`PARAXIAL.THIN_LENS_IMAGE`](#thin_lens_image) | focal_length, object_distance | `rm_paraxial_thin_lens_image` |
| [`PARAXIAL.SURFACE_SEIDEL`](#surface_seidel) | curvature, index_before, index_after, marginal, chief | `rm_paraxial_surface_seidel` |
| [`PARAXIAL.MIRROR_SPOT_RADII`](#mirror_spot_radii) | length, curvature_1, curvature_2, wavelength | `rm_paraxial_mirror_spot_radii` |
| [`PARAXIAL.SYSTEM_MATRIX`](#system_matrix) | elements | `rm_paraxial_system_matrix` |
| [`PARAXIAL.ABBE_NUMBER`](#abbe_number) | index_d, index_f, index_c | `rm_paraxial_abbe_number` |
| [`PARAXIAL.PARTIAL_DISPERSION`](#partial_dispersion) | index_short, index_long, index_f, index_c | `rm_paraxial_partial_dispersion` |
| [`PARAXIAL.AXIAL_COLOUR`](#axial_colour) | focal_length, abbe | `rm_paraxial_axial_colour` |
| [`PARAXIAL.SECONDARY_SPECTRUM`](#secondary_spectrum) | focal_length, partial_1, abbe_1, partial_2, abbe_2 | `rm_paraxial_secondary_spectrum` |
| [`PARAXIAL.GRIN_MEDIUM`](#grin_medium) | length, gradient | `rm_paraxial_grin_medium` |
| [`PARAXIAL.REAL_REFRACT`](#real_refract) | curvature, index_before, index_after, ray | `rm_paraxial_real_refract` |
| [`PARAXIAL.REAL_TRANSFER`](#real_transfer) | distance, ray | `rm_paraxial_real_transfer` |
| [`PARAXIAL.STOP_SHIFT_SEIDEL`](#stop_shift_seidel) | sums, e | `rm_paraxial_stop_shift_seidel` |
| [`PARAXIAL.THIN_LENS_SEIDEL`](#thin_lens_seidel) | power, lens_index, shape, position, height, lagrange | `rm_paraxial_thin_lens_seidel` |
| [`PARAXIAL.BEST_FORM_SHAPE`](#best_form_shape) | lens_index, position | `rm_paraxial_best_form_shape` |

Not in this language: mode_overlap, mode_matching_distances, system_image, matrix_from_cardinal, round_trip_stability, round_trip_q, round_trip_gouy, rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss, achromat_powers, matrix_power, system_seidel

These functions exist in the Rust crate. The XLL does not register them.

### `TRANSFORM_Q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `=PARAXIAL.TRANSFORM_Q(m, q)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range of 4 cells: A, B, C, D | see meaning | the system matrix | All elements are finite. |
  | `q` | range of 2 cells: real part, imaginary part | see meaning | the q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. |

- **Result:** range of 2 cells in one row: real part, imaginary part. The q parameter after the system.
- **Errors:**
  - `#NUM!`: the call fails when an element of `m` or a part of `q` is not finite, or the result has no finite value. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.TRANSFORM_Q({1, 2, 0, 1}, {0, 1.5}) -> {2, 1.5}
  ```
- **Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `WAIST_AFTER_SYSTEM`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `=PARAXIAL.WAIST_AFTER_SYSTEM(m, waist, wavelength, index_in, index_out)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range of 4 cells: A, B, C, D | see meaning | the system matrix | All elements are finite. |
  | `waist` | range of 2 cells: radius, position | see meaning | the waist before the system: its radius and its position | Any finite value. |
  | `wavelength` | number (one cell) | length | vacuum wavelength, in your length unit | Finite and above 0. |
  | `index_in` | number (one cell) | none | index before the system, above 0 | Any finite value. |
  | `index_out` | number (one cell) | none | index after the system, above 0 | Any finite value. |

- **Result:** range of 2 cells in one row: radius, position. The new waist: its radius and its position.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite or is not above 0 where it must be, or the result has no finite value. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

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
  | `m` | range of 4 cells: A, B, C, D | see meaning | the system matrix | All elements are finite. |
  | `index_in` | number (one cell) | none | index in front of the system | Finite and above 0. |
  | `index_out` | number (one cell) | none | index behind the system | Finite and above 0. |

- **Result:** range of 7 cells in one row: power, front focal point, back focal point, front principal point, back principal point, front nodal point, back nodal point. The power and the places of the focal, principal and nodal points.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or the system has no power (an afocal system has no finite points). Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.CARDINAL_POINTS({1, 0.05, -10, 0.5}, 1, 1) -> {10, -0.05, 0.1, 0.05, 0, 0.05, 0}
  ```
- **Method:** The points are read from the elements of the matrix and the two indices.

### `G_PARAMETER`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `=PARAXIAL.G_PARAMETER(length, curvature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | number (one cell) | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature` | number (one cell) | 1/length | mirror curvature, in 1 per your length unit | Finite. |

- **Result:** number. The g number.
- **Errors:**
  - `#NUM!`: the call fails when `length` is not finite or not above 0, or `curvature` is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.G_PARAMETER(0.5, 2) -> 0
  =PARAXIAL.G_PARAMETER(-0.5, 2) -> #NUM!
  ```
- **Method:** One minus the length times the curvature.

### `PROPAGATION`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `=PARAXIAL.PROPAGATION(distance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | number (one cell) | length | length of the gap, in your length unit | Any finite number. A negative number moves the ray backward. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when `distance` is NaN (not a number) or infinite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.PROPAGATION(0.25) -> {1, 0.25, 0, 1}
  ```
- **Method:** The height grows by the slope times the distance, and the slope stays the same.

### `THIN_LENS`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `=PARAXIAL.THIN_LENS(focal_length)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | number (one cell) | length | focal length, in your length unit | Any finite number except 0. A negative number is a diverging lens. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when `focal_length` is 0, NaN or infinite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.THIN_LENS(0.1) -> {1, 0, -10, 1}
  =PARAXIAL.THIN_LENS(0) -> #NUM!
  ```
- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `CURVED_MIRROR`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `=PARAXIAL.CURVED_MIRROR(curvature)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | number (one cell) | 1/length | one divided by the mirror radius, in 1 per your length unit | Any finite number. 0 is a flat mirror. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when `curvature` is NaN or infinite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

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
  | `curvature` | number (one cell) | 1/length | one divided by the radius, in 1 per your length unit | Any finite number. 0 is flat. |
  | `index_before` | number (one cell) | none | refractive index in front of the surface, above 0 | Any finite value. |
  | `index_after` | number (one cell) | none | refractive index behind the surface, above 0 | Any finite value. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when `curvature` is not finite, or an index is not finite or is not above 0. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.CURVED_INTERFACE(0.02, 1, 1.5) -> {1, 0, -0.00666666666667, 0.666666666667}
  ```
- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `COMPOSE`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `=PARAXIAL.COMPOSE(second, first)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `second` | range of 4 cells: A, B, C, D | see meaning | the matrix of the part that light meets second | Any finite value. |
  | `first` | range of 4 cells: A, B, C, D | see meaning | the matrix of the part that light meets first | All elements are finite. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when an element is not finite, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.COMPOSE({1, 0, -10, 1}, {1, 0.05, 0, 1}) -> {1, 0.05, -10, 0.5}
  ```
- **Method:** The two matrices are multiplied, with `second` on the left.

### `TRACE_RAY`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `=PARAXIAL.TRACE_RAY(m, ray)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range of 4 cells: A, B, C, D | see meaning | the system matrix, with finite elements | Any finite value. |
  | `ray` | range of 2 cells: height, slope | length | the start height, in your length unit, and the start slope, in radians | Both are finite. |

- **Result:** range of 2 cells in one row: height, slope. A ray with the new height and slope.
- **Errors:**
  - `#NUM!`: the call fails when the matrix or the ray is not finite, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.TRACE_RAY({1, 0.05, -10, 0.5}, {0.001, 0.002}) -> {0.0011, -0.009}
  ```
- **Method:** The matrix is multiplied by the height and slope of the ray.

### `DETERMINANT`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `=PARAXIAL.DETERMINANT(m)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | range of 4 cells: A, B, C, D | see meaning | a matrix with finite elements | Any finite value. |

- **Result:** number. One number.
- **Errors:**
  - `#NUM!`: the call fails when an element is not finite, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.DETERMINANT({1, 0.05, -10, 0.5}) -> 1
  ```
- **Method:** The product of the two diagonal elements minus the product of the other two.

### `RAYLEIGH_RANGE`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `=PARAXIAL.RAYLEIGH_RANGE(waist_radius, wavelength, index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | number (one cell) | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | number (one cell) | see meaning | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | number (one cell) | none | refractive index of the medium | Finite and above 0. |

- **Result:** number. The Rayleigh range, in your length unit.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite or is not above 0, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> 2.95262467443
  =PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1) -> #NUM!
  ```
- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `BEAM_RADIUS`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `=PARAXIAL.BEAM_RADIUS(waist_radius, rayleigh_range, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | number (one cell) | length | radius at the waist, in your length unit | Finite and above 0. |
  | `rayleigh_range` | number (one cell) | see meaning | the Rayleigh range, in the same unit | Finite and above 0. |
  | `z` | number (one cell) | see meaning | distance from the waist, in the same unit | Finite. Positive is after the waist. |

- **Result:** number. The beam radius at `z`, in your length unit.
- **Errors:**
  - `#NUM!`: the call fails when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.BEAM_RADIUS(0.001, 2.95, 1.5) -> 0.00112184954192
  ```
- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `WAVEFRONT_CURVATURE`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `=PARAXIAL.WAVEFRONT_CURVATURE(rayleigh_range, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | number (one cell) | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | number (one cell) | see meaning | distance from the waist, in the same unit | Finite. |

- **Result:** number. The curvature, in 1 per your length unit. It is 0 at the waist.
- **Errors:**
  - `#NUM!`: the call fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.WAVEFRONT_CURVATURE(2.95, 1.5) -> 0.136955033097
  ```
- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `GOUY_PHASE`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `=PARAXIAL.GOUY_PHASE(rayleigh_range, z)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | number (one cell) | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | number (one cell) | see meaning | distance from the waist, in the same unit | Finite. |

- **Result:** number. The phase, in radians.
- **Errors:**
  - `#NUM!`: the call fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.GOUY_PHASE(2.95, 1.5) -> 0.470404262937
  ```
- **Method:** The arc tangent of `z` divided by the Rayleigh range.

### `DIVERGENCE_HALF_ANGLE`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `=PARAXIAL.DIVERGENCE_HALF_ANGLE(waist_radius, wavelength, index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | number (one cell) | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | number (one cell) | see meaning | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | number (one cell) | none | refractive index | Finite and above 0. |

- **Result:** number. The half angle, in radians.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite or is not above 0. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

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
  | `beam_radius` | number (one cell) | length | radius at the measured place, in your length unit | Finite and above 0. |
  | `curvature` | number (one cell) | 1/length | wave front curvature there, in 1 per your length unit | Finite. |
  | `wavelength` | number (one cell) | see meaning | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | number (one cell) | none | refractive index | Finite and above 0. |

- **Result:** range of 2 cells in one row: radius, position. A waist: its radius and its distance from the measured place.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite or is not above 0 where it must be, or the result is too large. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.WAIST_FROM_BEAM(0.002, 1.5, 1.064e-06, 1) -> {0.000112714480374, -0.664549240986}
  ```
- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `CAVITY_WAIST`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `=PARAXIAL.CAVITY_WAIST(length, curvature_1, curvature_2, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | number (one cell) | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | number (one cell) | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | number (one cell) | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |
  | `wavelength` | number (one cell) | length | wavelength in the cavity, in the same length unit | Finite and above 0. |

- **Result:** range of 2 cells in one row: radius, position. A waist: its radius and its distance from the first mirror.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or the cavity is not stable and has no steady beam. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.CAVITY_WAIST(0.15, 5, 5, 1.064e-06) -> {0.000181087593236, 0.075}
  ```
- **Method:** The waist comes from the g numbers of the two mirrors.

### `GOUY_PHASE_ONE_PASS`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `=PARAXIAL.GOUY_PHASE_ONE_PASS(length, curvature_1, curvature_2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | number (one cell) | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | number (one cell) | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | number (one cell) | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |

- **Result:** number. The phase, in radians.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or the cavity is not stable. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.GOUY_PHASE_ONE_PASS(0.15, 5, 5) -> 1.31811607165
  ```
- **Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `THICK_LENS_MATRIX`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `=PARAXIAL.THICK_LENS_MATRIX(curvature_1, curvature_2, thickness, lens_index, medium_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | number (one cell) | 1/length | curvature of the first face, in 1 per your length unit | Finite. |
  | `curvature_2` | number (one cell) | 1/length | curvature of the second face, in 1 per your length unit | Finite. |
  | `thickness` | number (one cell) | length | thickness on the axis, in your length unit | Finite. |
  | `lens_index` | number (one cell) | none | index of the glass, above 0 | Any finite value. |
  | `medium_index` | number (one cell) | none | index around the lens, above 0 | Any finite value. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or an element of the result is too large. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.THICK_LENS_MATRIX(0.02, -0.02, 0.005, 1.5, 1) -> {0.999966666667, 0.00333333333333, -0.0199996666667, 0.999966666667}
  ```
- **Method:** The matrices of the first face, the glass and the second face are multiplied.

### `THICK_LENS_FOCAL_LENGTH`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `=PARAXIAL.THICK_LENS_FOCAL_LENGTH(curvature_1, curvature_2, thickness, lens_index, medium_index)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | number (one cell) | 1/length | curvature of the first face, in 1 per your length unit | Finite. |
  | `curvature_2` | number (one cell) | 1/length | curvature of the second face, in 1 per your length unit | Finite. |
  | `thickness` | number (one cell) | length | thickness on the axis, in your length unit | Finite. |
  | `lens_index` | number (one cell) | none | index of the glass, above 0 | Any finite value. |
  | `medium_index` | number (one cell) | none | index around the lens, above 0 | Any finite value. |

- **Result:** number. The focal length, in your length unit.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.THICK_LENS_FOCAL_LENGTH(0.02, -0.02, 0.005, 1.5, 1) -> 50.0008333472
  ```
- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `THIN_LENS_IMAGE`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `=PARAXIAL.THIN_LENS_IMAGE(focal_length, object_distance)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | number (one cell) | length | focal length, in your length unit | Finite and not 0. |
  | `object_distance` | number (one cell) | see meaning | distance from the object to the lens, in the same unit | Finite. |

- **Result:** range of 2 cells in one row: image distance, magnification. An image: its distance behind the lens and its magnification.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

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
  | `curvature` | number (one cell) | 1/length | curvature of the surface, in 1 per your length unit | Finite. |
  | `index_before` | number (one cell) | none | index before the surface, above 0 | Any finite value. |
  | `index_after` | number (one cell) | none | index after the surface, above 0 | Any finite value. |
  | `marginal` | range of 2 cells: height, slope | see meaning | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
  | `chief` | range of 2 cells: height, slope | see meaning | the chief ray (a ray through the centre of the opening), as height and slope | Finite. |

- **Result:** range of 5 cells in one row: spherical, coma, astigmatism, Petzval, distortion. The five Seidel sums for the surface.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, an index is not above 0, or a sum is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.SURFACE_SEIDEL(0.02, 1, 1.5, {0.01, 0}, {0, 0.05}) -> {1.77777777778e-14, 4.44444444444e-12, 1.11111111111e-09, 1.66666666667e-09, 6.94444444444e-07}
  ```
- **Method:** The third-order formulas of Seidel for a spherical surface.

### `MIRROR_SPOT_RADII`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `=PARAXIAL.MIRROR_SPOT_RADII(length, curvature_1, curvature_2, wavelength)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | number (one cell) | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | number (one cell) | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | number (one cell) | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |
  | `wavelength` | number (one cell) | length | wavelength in the cavity, in the same length unit | Finite and above 0. |

- **Result:** range of 2 cells in one row: radius on mirror 1, radius on mirror 2. Two radii: on the first mirror and on the second mirror.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or the cavity is not stable. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.MIRROR_SPOT_RADII(0.15, 5, 5, 1.064e-06) -> {0.00022905970025, 0.00022905970025}
  ```
- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `SYSTEM_MATRIX`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `=PARAXIAL.SYSTEM_MATRIX(elements)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elements` | range of 4 to 256 cells (1 to 64 matrices of 4 cells each) | see meaning | a list of matrices in the order that the light meets them | Each element is finite. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when an element is not finite, or a product is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.SYSTEM_MATRIX({1, 0.05, 0, 1, 1, 0, -10, 1}) -> {1, 0.05, -10, 0.5}
  ```
- **Method:** The matrices are multiplied in order, with the first part on the right.

### `ABBE_NUMBER`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `=PARAXIAL.ABBE_NUMBER(index_d, index_f, index_c)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index_d` | number (one cell) | none | index at the yellow d line | Finite and above 0. |
  | `index_f` | number (one cell) | none | index at the blue F line | Finite and above 0. |
  | `index_c` | number (one cell) | none | index at the red C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** number. The Abbe number. A high number means little colour spread.
- **Errors:**
  - `#NUM!`: the call fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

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
  | `index_short` | number (one cell) | none | index at the shorter wavelength | Finite and above 0. |
  | `index_long` | number (one cell) | none | index at the longer wavelength | Finite and above 0. |
  | `index_f` | number (one cell) | none | index at the F line | Finite and above 0. |
  | `index_c` | number (one cell) | none | index at the C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** number. The partial dispersion, a number without a unit.
- **Errors:**
  - `#NUM!`: the call fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.PARTIAL_DISPERSION(1.5224, 1.5168, 1.5224, 1.5143) -> 0.691358024691
  ```
- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `AXIAL_COLOUR`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `=PARAXIAL.AXIAL_COLOUR(focal_length, abbe)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | number (one cell) | length | focal length, in your length unit | Finite and not 0. |
  | `abbe` | number (one cell) | see meaning | Abbe number of the glass | Finite and not 0. |

- **Result:** number. The focus shift, in your length unit.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite or is 0, or the result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.AXIAL_COLOUR(0.1, 64.2) -> 0.00155763239875
  ```
- **Method:** The focal length divided by the Abbe number.

### `SECONDARY_SPECTRUM`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `=PARAXIAL.SECONDARY_SPECTRUM(focal_length, partial_1, abbe_1, partial_2, abbe_2)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | number (one cell) | length | focal length of the pair, in your length unit | Finite and not 0. |
  | `partial_1` | number (one cell) | see meaning | partial dispersion of the first glass | Finite. |
  | `abbe_1` | number (one cell) | see meaning | Abbe number of the first glass | Finite and not 0. |
  | `partial_2` | number (one cell) | see meaning | partial dispersion of the second glass | Finite. |
  | `abbe_2` | number (one cell) | see meaning | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** number. The focus shift that stays, in your length unit.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, the two Abbe numbers are equal, or the result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.SECONDARY_SPECTRUM(0.1, 0.3, 64, 0.28, 36) -> 7.14285714286e-05
  ```
- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `GRIN_MEDIUM`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `=PARAXIAL.GRIN_MEDIUM(length, gradient)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | number (one cell) | length | length of the rod, in your length unit | Finite. |
  | `gradient` | number (one cell) | 1/length | strength of the index change, in 1 per your length unit | Finite. |

- **Result:** range of 4 cells in one row: A, B, C, D. A ray matrix.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.GRIN_MEDIUM(0.01, 4) -> {0.999200106661, 0.00999733354666, -0.159957336747, 0.999200106661}
  ```
- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `REAL_REFRACT`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `=PARAXIAL.REAL_REFRACT(curvature, index_before, index_after, ray)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | number (one cell) | 1/length | one divided by the radius, in 1 per your length unit | Finite. |
  | `index_before` | number (one cell) | none | index before the surface, above 0 | Any finite value. |
  | `index_after` | number (one cell) | none | index after the surface, above 0 | Any finite value. |
  | `ray` | range of 2 cells: height, slope | see meaning | the height and the tangent of the slope angle | Both are finite. |

- **Result:** range of 2 cells in one row: height, slope. A ray after the surface.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.REAL_REFRACT(0.02, 1, 1.5, {0.005, 0.01}) -> {0.00500000084171, 0.0066331447947}
  ```
- **Method:** Snell's law is applied to the true angle of the ray with the surface.

### `REAL_TRANSFER`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `=PARAXIAL.REAL_TRANSFER(distance, ray)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | number (one cell) | length | length of the gap, in your length unit | Finite. |
  | `ray` | range of 2 cells: height, slope | see meaning | the height and the tangent of the slope angle | Both are finite. |

- **Result:** range of 2 cells in one row: height, slope. A ray at the end of the gap.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, or the result is too large for the number type. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.REAL_TRANSFER(0.05, {0.005, 0.01}) -> {0.0055, 0.01}
  ```
- **Method:** The height grows by the tangent of the slope times the distance.

### `STOP_SHIFT_SEIDEL`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `=PARAXIAL.STOP_SHIFT_SEIDEL(sums, e)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | range of 5 cells: spherical, coma, astigmatism, Petzval, distortion | see meaning | the five Seidel sums for the first stop place | Finite. |
  | `e` | number (one cell) | see meaning | the stop shift, a number without a unit | Finite. |

- **Result:** range of 5 cells in one row: spherical, coma, astigmatism, Petzval, distortion. The five Seidel sums for the new stop place.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, or a result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.STOP_SHIFT_SEIDEL({0.1, 0.02, 0.01, 0.03, 0.005}, 0.2) -> {0.1, 0.04, 0.022, 0.03, 0.0202}
  ```
- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `THIN_LENS_SEIDEL`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `=PARAXIAL.THIN_LENS_SEIDEL(power, lens_index, shape, position, height, lagrange)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | number (one cell) | 1/length | power of the lens, in 1 per your length unit | Finite and not 0. |
  | `lens_index` | number (one cell) | none | index of the glass | Finite and above 1. |
  | `shape` | number (one cell) | see meaning | the shape factor of the lens | Finite. |
  | `position` | number (one cell) | see meaning | the object position factor | Finite. |
  | `height` | number (one cell) | length | marginal ray height at the lens, in your length unit | Finite. |
  | `lagrange` | number (one cell) | see meaning | the Lagrange invariant of the system | Finite. |

- **Result:** range of 5 cells in one row: spherical, coma, astigmatism, Petzval, distortion. The five Seidel sums for the lens.
- **Errors:**
  - `#NUM!`: the call fails when an input is not valid, or a sum is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.THIN_LENS_SEIDEL(10, 1.5, 0, 0, 0.005, 0.001) -> {1.40625e-06, 0, 1e-05, 6.66666666667e-06, 0}
  ```
- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `BEST_FORM_SHAPE`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `=PARAXIAL.BEST_FORM_SHAPE(lens_index, position)`
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lens_index` | number (one cell) | none | index of the glass | Finite and above 1. |
  | `position` | number (one cell) | see meaning | the object position factor | Finite. |

- **Result:** number. The shape factor of the best lens.
- **Errors:**
  - `#NUM!`: the call fails when an input is not finite, `lens_index` is not above 1, or the result is not finite. Change the inputs so that they meet the limits above.
  - `#VALUE!`: an argument is not a number, a range has the wrong number of cells, or Excel cannot read it as a number. Correct the cell.
- **Example:**

  ```text
  =PARAXIAL.BEST_FORM_SHAPE(1.5, 0) -> 0
  ```
- **Method:** The shape that sets the spherical sum to its smallest value. ---

Single precision: Excel has no single precision. The XLL uses 64-bit numbers for every function.

## Errors

- `#NUM!`: the function reports a domain error. Examples: a negative waist radius, an index that is not above 0, a singular matrix, or a result that is not finite.
- `#VALUE!`: an argument is not a number, a range has the wrong shape, or Excel cannot read it as a number.
- Each function section lists its own causes. Change the inputs, not the formula, to remove the error.

## Number types

- Every input and result is a 64-bit float (`f64`, the normal Excel number). Excel has no `f32`.
- A ray matrix, ray, q or waist is a range of plain numbers. A function with several results gives one row of cells.
- NaN and infinity are not valid inputs. Excel cannot hold them in a cell.

## Accuracy

The XLL calls the C library, which calls the Rust core. The XLL test checks that every result has the same bits as the C library. The tests of the Rust core compare each successful result with mpmath at 60 digits. numpy float64 gives a second check for many rows. The bound is |y − o| ≤ 16 eps scale, where y is the result and o is the reference. The value of eps is 2⁻⁵² for f64. The scale includes input sensitivity. The largest reported fraction of the bound is 0.927 for f64. This is a test result. It does not guarantee a uniform relative error. See the [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only what an Excel user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **Unreleased:** this page now explains the library and each of the 35 functions, with a checked example for each.
- **0.1.1 (2026-12-12):** the XLL add-in with the functions `PARAXIAL.<ID>` for 64-bit Excel for Windows. Build it from a checkout of this repository. It is not in a package registry and it is not signed.
- **0.1.0 (2026-12-08):** the first release (the Rust crate). It had no Excel add-in.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

For maintainers.

**Build.** Run `tools/gate.sh`. The XLL steps need mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust target `x86_64-pc-windows-gnu` and, for the harness, wine. A step that finds a tool missing prints `SKIPPED`. The build has no signing step and no certificate placeholder.

**Excel types.** Value types: `xltypeNum` 1, `xltypeStr` 2, `xltypeErr` 16, `xltypeMulti` 64. Error codes: `xlerrValue` 15 and `xlerrNum` 36. The XLL registers each function with the Excel type string of its shape (`Q` for a value or range, `B` for a double, `$` for thread-safe).

**The declarations.** `excel-xll/src/xll_abi.h` holds our own text of the Excel interface declarations, written from the public reference. They carry the licence of this crate (MIT OR Apache-2.0). No Microsoft SDK file is in the tree or fetched. The size checks (`_Static_assert` on the size of `XLOPER12` and the offset of its type field) pin the layout, so a wrong declaration fails the build.

**Lint and tests.**

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror` and the conversion, shadow, cast and null checks of `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck --platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. Its prefix is `target/xll/wine`. The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`, so wine does not ask for Mono or Gecko.
- The exception syntax of the lint rule is a `NOLINT(<check>): <reason>` comment on the smallest line; each one is counted in `tools/lint/baseline.txt`.
- The harness replays every fixture row, checks bit parity with the C library, and checks this document: it names every registered Excel id and the first example block (under Quick start) equals the output of the exported UDFs, with 12 significant digits.
- `tests/excel_page_examples.rs` replays every example line of this page (`=PARAXIAL.<ID>(...) -> result`) through the Rust functions and compares the numbers (relative bound 1e-11). It also checks that every function section has an example. Run it with `PARAXIAL_PRINT=1` to print the replayed lines.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
