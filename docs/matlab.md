# ricemath-paraxial, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## About

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This page covers MATLAB and Octave. It lists every function that you can call from these two languages.

## Install

The library is not in a package registry. It is not on MATLAB File Exchange. You build it from a checkout of this repository: `https://github.com/ricemath/ricemath-paraxial`.

- **Supported:** Octave 8 or newer, and MATLAB (the build uses the `-R2018a` MEX interface). The gate builds and tests the Octave version on Linux. The MATLAB commands below are not tested here, because the gate has no MATLAB licence.
- **You need:** Rust, a C compiler, and either Octave with `mkoctfile` or MATLAB with a C compiler set up by `mex -setup C`.
- **Other systems:** the MEX file is a host binary. Build it again for each operating system, processor type and MEX version.

Build the C static library first. Run this from the root of the checkout:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-paraxial-capi
mkdir -p target/matlab
```

### Octave

Build the MEX file, then build and install an Octave package:

```sh
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_paraxial_mex.mex
```

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', ...
                                       'ricemath_paraxial_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-paraxial');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of a package file. Choose an output directory outside the checkout. The function writes nothing into the checkout.

In each later session, the import line is `pkg load ricemath-paraxial`.

### MATLAB

Run `mex -setup C` once. Then run this from the root of the checkout (Linux):

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_paraxial_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_paraxial_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

On other systems, change the libraries and linker flags. In MATLAB, the import line is the `addpath` call above, in each session. MATLAB has no `pkg` command.

### What is different in MATLAB and Octave

- Install: Octave uses `pkg load ricemath-paraxial`. MATLAB uses `addpath`.
- Build: Octave uses `mkoctfile --mex`. MATLAB uses `mex`.
- Tests: the gate runs the tests in Octave only.
- Function calls, struct fields, error identifiers and printed results are the same in both.

## Quick start

The first program gets results. It also shows an error that it reads from the second output. It is the file `matlab/examples/example.m`.

```matlab
% Example Use metres for lengths and radians for angles.
% Copyright (c) 2026 Kevin J. Rice

matrix = ricemath.paraxial.thin_lens(0.1);
fprintf('Lens C: %.12g 1/m\n', matrix.c);
zr = ricemath.paraxial.rayleigh_range(0.001, 1e-6, 1);
fprintf('Rayleigh range: %.12g m\n', zr);
q = ricemath.paraxial.transform_q(matrix, struct('re', 0, 'im', zr));
fprintf('Output q: %.12g + %.12g i m\n', q.re, q.im);
waist = ricemath.paraxial.cavity_waist(1, 1, 1, 1e-6);
fprintf('Cavity waist: %.12g m at %.12g m\n', waist.radius, waist.position);
image = ricemath.paraxial.thin_lens_image(0.1, 0.3);
fprintf('Image: %.12g m; magnification %.12g\n', image.distance, image.magnification);
[result, err] = ricemath.paraxial.thin_lens(0);
fprintf('Error: %s; field %s; status %.12g\n', err.kind_name, err.field, err.status);
```

<!-- expected output of matlab/examples/example.m -->
```text
Lens C: -10 1/m
Rayleigh range: 3.14159265359 m
Output q: -0.0998987813723 + 0.00317987697285 i m
Cavity waist: 0.000398942280401 m at 0.5 m
Image: 0.15 m; magnification -0.5
Error: invalid_input; field focal_length; status 257
```

The second program shows an error. With one output, a bad input throws an error. The program catches the error and prints its identifier.

<!-- example -->
```matlab
try
    ricemath.paraxial.thin_lens(0);
catch err
    fprintf('%s\n', err.identifier);
end
```
```text
ricemath:paraxial:invalid_input
```

## Functions

Use metres for lengths and radians for angles. You can use another length unit if you use it for every length. Curvatures are 1 per length unit. Indices have no unit. Light travels along increasing z.

| Function | What it does |
|---|---|
| [`ricemath.paraxial.abbe_number()`](#abbe_number) | Tells you how much the colour of the light changes the index of a glass. |
| [`ricemath.paraxial.axial_colour()`](#axial_colour) | Tells you how far the focus of a single lens moves between colours. |
| [`ricemath.paraxial.beam_radius()`](#beam_radius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`ricemath.paraxial.best_form_shape()`](#best_form_shape) | Tells you the lens shape that gives the least spherical error. |
| [`ricemath.paraxial.cardinal_points()`](#cardinal_points) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`ricemath.paraxial.cavity_waist()`](#cavity_waist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`ricemath.paraxial.compose()`](#compose) | Joins two matrices into one. |
| [`ricemath.paraxial.curved_interface()`](#curved_interface) | Gives the matrix for one curved surface between two materials. |
| [`ricemath.paraxial.curved_mirror()`](#curved_mirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`ricemath.paraxial.determinant()`](#determinant) | Gives a check number for a matrix. |
| [`ricemath.paraxial.divergence_half_angle()`](#divergence_half_angle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`ricemath.paraxial.elliptical_gauss_amplitude()`](#elliptical_gauss_amplitude) | Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis. |
| [`ricemath.paraxial.g_parameter()`](#g_parameter) | Gives the g number of one mirror of a cavity. |
| [`ricemath.paraxial.gouy_phase()`](#gouy_phase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`ricemath.paraxial.gouy_phase_one_pass()`](#gouy_phase_one_pass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`ricemath.paraxial.grin_medium()`](#grin_medium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`ricemath.paraxial.rayleigh_range_m2()`](#rayleigh_range_m2) | Gives the Rayleigh range of a real laser beam that is not perfect. |
| [`ricemath.paraxial.divergence_half_angle_m2()`](#divergence_half_angle_m2) | Tells you how fast a real laser beam that is not perfect spreads out far from its waist. |
| [`ricemath.paraxial.gouy_phase_hermite_gauss()`](#gouy_phase_hermite_gauss) | Gives the Gouy phase of a Hermite-Gauss mode at a distance z from the waist. |
| [`ricemath.paraxial.gouy_phase_laguerre_gauss()`](#gouy_phase_laguerre_gauss) | Gives the Gouy phase of a Laguerre-Gauss mode at a distance z from the waist. |
| [`ricemath.paraxial.mode_overlap()`](#mode_overlap) | Tells you how much power of one beam couples into another beam. |
| [`ricemath.paraxial.system_image()`](#system_image) | Finds where an optical system makes an image of an object. |
| [`ricemath.paraxial.matrix_from_cardinal()`](#matrix_from_cardinal) | Builds the ray matrix of a system from its power and its principal points. |
| [`ricemath.paraxial.matrix_power()`](#matrix_power) | Gives the ray matrix of n equal systems in a row. |
| [`ricemath.paraxial.round_trip_stability()`](#round_trip_stability) | Tells you if a cavity is stable from the matrix of one round trip. |
| [`ricemath.paraxial.round_trip_q()`](#round_trip_q) | Gives the beam parameter that repeats after one round trip. |
| [`ricemath.paraxial.round_trip_gouy()`](#round_trip_gouy) | Gives the Gouy phase of one round trip in a cavity. |
| [`ricemath.paraxial.mode_matching_distances()`](#mode_matching_distances) | Gives the two distances of a lens that match one beam waist to another. |
| [`ricemath.paraxial.achromat_powers()`](#achromat_powers) | Gives the two powers of a thin lens pair that has no colour error. |
| [`ricemath.paraxial.system_seidel()`](#system_seidel) | Adds the five Seidel sums of all surfaces of an optical system. |
| [`ricemath.paraxial.hermite_gauss_amplitude()`](#hermite_gauss_amplitude) | Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles. |
| [`ricemath.paraxial.hermite_gauss_intensity()`](#hermite_gauss_intensity) | Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile. |
| [`ricemath.paraxial.laguerre_gauss_amplitude()`](#laguerre_gauss_amplitude) | Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point. |
| [`ricemath.paraxial.laguerre_gauss_intensity()`](#laguerre_gauss_intensity) | Tells you how bright a Laguerre-Gauss laser mode is at one point. |
| [`ricemath.paraxial.mirror_spot_radii()`](#mirror_spot_radii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`ricemath.paraxial.partial_dispersion()`](#partial_dispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`ricemath.paraxial.propagation()`](#propagation) | Gives the matrix for light that travels through free space. |
| [`ricemath.paraxial.rayleigh_range()`](#rayleigh_range) | Tells you how far a laser beam stays narrow after its waist. |
| [`ricemath.paraxial.real_refract()`](#real_refract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`ricemath.paraxial.real_transfer()`](#real_transfer) | Moves one ray straight through free space with no small-angle rule. |
| [`ricemath.paraxial.secondary_spectrum()`](#secondary_spectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`ricemath.paraxial.stop_shift_seidel()`](#stop_shift_seidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`ricemath.paraxial.surface_seidel()`](#surface_seidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`ricemath.paraxial.system_matrix()`](#system_matrix) | Joins a list of parts into one matrix. |
| [`ricemath.paraxial.thick_lens_focal_length()`](#thick_lens_focal_length) | Tells you the focal length of a lens that has a real thickness. |
| [`ricemath.paraxial.thick_lens_matrix()`](#thick_lens_matrix) | Gives the matrix for a lens that has a real thickness. |
| [`ricemath.paraxial.thin_lens()`](#thin_lens) | Gives the matrix for a thin lens. |
| [`ricemath.paraxial.thin_lens_image()`](#thin_lens_image) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`ricemath.paraxial.thin_lens_seidel()`](#thin_lens_seidel) | Tells you the five main image errors of one thin lens. |
| [`ricemath.paraxial.trace_ray()`](#trace_ray) | Follows one ray through a system. |
| [`ricemath.paraxial.transform_q()`](#transform_q) | Tells you how a lens system changes a laser beam. |
| [`ricemath.paraxial.version()`](#version) | Gives the library version as text. |
| [`ricemath.paraxial.waist_after_system()`](#waist_after_system) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`ricemath.paraxial.waist_from_beam()`](#waist_from_beam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`ricemath.paraxial.wavefront_curvature()`](#wavefront_curvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |

Not in this language: the batch functions and the `_u` and `_propagate` forms of the C library. A measured input is a struct with `value` and `std_dev`; it works for all functions with a form that takes only real inputs. The functions `matrix_power`, `gouy_phase_hermite_gauss` and `gouy_phase_laguerre_gauss` take a whole number that a measured struct cannot hold, so they take no measured input.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `ricemath.paraxial.abbe_number(index_d, index_f, index_c)`. With two outputs, `[result, err] = ricemath.paraxial.abbe_number(index_d, index_f, index_c)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | `double` or `single` array | none | index at the yellow d line. | Finite and above 0. |
| `index_f` | `double` or `single` array | none | index at the blue F line. | Finite and above 0. |
| `index_c` | `double` or `single` array | none | index at the red C line. | Finite and above 0, and not equal to `index_f`. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The Abbe number. A high number means little colour spread.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An index is not valid, `index_f` equals `index_c`, or the result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.abbe_number(1.5168, 1.52238, 1.51432);
fprintf('abbe_number: %.12g\n', r);
```
```text
abbe_number: 64.1191066998
```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `ricemath.paraxial.axial_colour(focal_length, abbe)`. With two outputs, `[result, err] = ricemath.paraxial.axial_colour(focal_length, abbe)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` or `single` array | your length unit | focal length. | Finite and not 0. |
| `abbe` | `double` or `single` array | none | Abbe number of the glass. | Finite and not 0. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The focus shift, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite or is 0, or the result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.axial_colour(0.1, 64.17);
fprintf('axial_colour: %.12g\n', r);
```
```text
axial_colour: 0.00155836060464
```

- **Method:** The focal length divided by the Abbe number.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `ricemath.paraxial.beam_radius(waist_radius, rayleigh_range, z)`. With two outputs, `[result, err] = ricemath.paraxial.beam_radius(waist_radius, rayleigh_range, z)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` or `single` array | your length unit | radius at the waist. | Finite and above 0. |
| `rayleigh_range` | `double` or `single` array | the same unit | the Rayleigh range. | Finite and above 0. |
| `z` | `double` or `single` array | the same unit | distance from the waist. | Finite. Positive is after the waist. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The beam radius at `z`, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.beam_radius(0.001, 3, 2);
fprintf('beam_radius: %.12g\n', r);
```
```text
beam_radius: 0.00120185042515
```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `ricemath.paraxial.best_form_shape(lens_index, position)`. With two outputs, `[result, err] = ricemath.paraxial.best_form_shape(lens_index, position)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | `double` or `single` array | none | index of the glass. | Finite and above 1. |
| `position` | `double` or `single` array | none | the object position factor. | Finite. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The shape factor of the best lens.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, `lens_index` is not above 1, or the result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.best_form_shape(1.5, 0);
fprintf('best_form_shape: %.12g\n', r);
```
```text
best_form_shape: -0
```

- **Method:** The shape that sets the spherical sum to its smallest value.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** `ricemath.paraxial.cardinal_points(m, index_in, index_out)`. With two outputs, `[result, err] = ricemath.paraxial.cardinal_points(m, index_in, index_out)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | struct `a, b, c, d` | see the fields | the system matrix. | All elements are finite. |
| `index_in` | `double` or `single` array | none | index in front of the system. | Finite and above 0. |
| `index_out` | `double` or `single` array | none | index behind the system. | Finite and above 0. |

- **Result:** a scalar struct. The power and the places of the focal, principal and nodal points. Each field is a `double` or `single` array with the broadcast shape. Fields: `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, or the system has no power (an afocal system has no finite points). Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.cardinal_points(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), 1, 1);
fprintf('power: %.12g\n', r.power);
fprintf('front_focal_point: %.12g\n', r.front_focal_point);
fprintf('back_focal_point: %.12g\n', r.back_focal_point);
fprintf('front_principal_point: %.12g\n', r.front_principal_point);
fprintf('back_principal_point: %.12g\n', r.back_principal_point);
fprintf('front_nodal_point: %.12g\n', r.front_nodal_point);
fprintf('back_nodal_point: %.12g\n', r.back_nodal_point);
```
```text
power: 10
front_focal_point: -0.1
back_focal_point: 0.1
front_principal_point: -0
back_principal_point: -0
front_nodal_point: -0
back_nodal_point: -0
```

- **Method:** The points are read from the elements of the matrix and the two indices.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `ricemath.paraxial.cavity_waist(length, curvature_1, curvature_2, wavelength)`. With two outputs, `[result, err] = ricemath.paraxial.cavity_waist(length, curvature_1, curvature_2, wavelength)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` or `single` array | your length unit | distance between the mirrors. | Finite and above 0. |
| `curvature_1` | `double` or `single` array | 1 per your length unit | curvature of the first mirror. | Finite. |
| `curvature_2` | `double` or `single` array | 1 per your length unit | curvature of the second mirror. | Finite. |
| `wavelength` | `double` or `single` array | the same length unit | wavelength in the cavity. | Finite and above 0. |

- **Result:** a scalar struct. A waist: its radius and its distance from the first mirror. Each field is a `double` or `single` array with the broadcast shape. Fields: `radius`, `position`.
- **Errors:** `ricemath:paraxial:invalid_input` or `ricemath:paraxial:no_value`. Cause: An input is not valid, or the cavity is not stable and has no steady beam. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.cavity_waist(1, 1, 1, 1e-06);
fprintf('radius: %.12g\n', r.radius);
fprintf('position: %.12g\n', r.position);
```
```text
radius: 0.000398942280401
position: 0.5
```

- **Method:** The waist comes from the g numbers of the two mirrors.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `ricemath.paraxial.compose(second, first)`. With two outputs, `[result, err] = ricemath.paraxial.compose(second, first)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | struct `a, b, c, d` | see the fields | the matrix of the part that light meets second. | none |
| `first` | struct `a, b, c, d` | see the fields | the matrix of the part that light meets first. | All elements are finite. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An element is not finite, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.compose(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), struct('a', 1, 'b', 0.05, 'c', 0, 'd', 1));
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 1
b: 0.05
c: -10
d: 0.5
```

- **Method:** The two matrices are multiplied, with `second` on the left.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** `ricemath.paraxial.curved_interface(curvature, index_before, index_after)`. With two outputs, `[result, err] = ricemath.paraxial.curved_interface(curvature, index_before, index_after)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` or `single` array | 1 per your length unit | one divided by the radius. | Any finite number. 0 is flat. |
| `index_before` | `double` or `single` array | none | refractive index in front of the surface, above 0. | none |
| `index_after` | `double` or `single` array | none | refractive index behind the surface, above 0. | none |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `curvature` is not finite, or an index is not finite or is not above 0. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.curved_interface(2, 1, 1.5);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 1
b: 0
c: -0.666666666667
d: 0.666666666667
```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `ricemath.paraxial.curved_mirror(curvature)`. With two outputs, `[result, err] = ricemath.paraxial.curved_mirror(curvature)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` or `single` array | 1 per your length unit | one divided by the mirror radius. | Any finite number. 0 is a flat mirror. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `curvature` is NaN or infinite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.curved_mirror(2);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 1
b: 0
c: -4
d: 1
```

- **Method:** The slope changes by minus two times the curvature times the height.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `ricemath.paraxial.determinant(m)`. With two outputs, `[result, err] = ricemath.paraxial.determinant(m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | struct `a, b, c, d` | see the fields | a matrix with finite elements. | none |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. One number.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An element is not finite, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.determinant(struct('a', 1, 'b', 0, 'c', -10, 'd', 1));
fprintf('determinant: %.12g\n', r);
```
```text
determinant: 1
```

- **Method:** The product of the two diagonal elements minus the product of the other two.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `ricemath.paraxial.divergence_half_angle(waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.divergence_half_angle(waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` or `single` array | your length unit | radius of the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | the same unit | vacuum wavelength. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index. | Finite and above 0. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The half angle, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite or is not above 0. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.divergence_half_angle(0.001, 1e-06, 1);
fprintf('divergence_half_angle: %.12g\n', r);
```
```text
divergence_half_angle: 0.000318309886184
```

- **Method:** The wavelength divided by pi, the index and the waist radius.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

- **Call:** `ricemath.paraxial.elliptical_gauss_amplitude(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.elliptical_gauss_amplitude(x, y, z, waist_x, waist_y, z0_x, z0_y, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `double` or `single` array | your length unit | horizontal distance from the axis. | Finite. |
| `y` | `double` or `single` array | your length unit | vertical distance from the axis. | Finite. |
| `z` | `double` or `single` array | your length unit | distance along the beam. | Finite. |
| `waist_x` | `double` or `single` array | your length unit | waist radius in x. | Finite and above 0. |
| `waist_y` | `double` or `single` array | your length unit | waist radius in y. | Finite and above 0. |
| `z0_x` | `double` or `single` array | your length unit | place of the waist in x. | Finite. |
| `z0_y` | `double` or `single` array | your length unit | place of the waist in y. | Finite. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | your length unit | refractive index of the medium. | Finite and above 0. |

- **Result:** a struct with the fields `re` and `im`, each a `double` or `single` array with the broadcast shape of the inputs. The real and the imaginary part of the amplitude, in 1 per your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, for example a waist, a wavelength or an index that is not above 0, or an order above 10000. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
a = ricemath.paraxial.elliptical_gauss_amplitude(0, 0, 0, 0.001, 0.001, 0, 0, 1e-6, 1);
fprintf('elliptical_gauss_amplitude: %.12g %.12g\n', a.re, a.im);
```
```text
elliptical_gauss_amplitude: 797.884560803 0
```

- **Method:** The product of one Gaussian factor in x and one in y, each with its own waist and waist place, normalised to total power 1. The field has the unit 1 per length.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `ricemath.paraxial.g_parameter(length, curvature)`. With two outputs, `[result, err] = ricemath.paraxial.g_parameter(length, curvature)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` or `single` array | your length unit | distance between the mirrors. | Finite and above 0. |
| `curvature` | `double` or `single` array | 1 per your length unit | mirror curvature. | Finite. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The g number.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `length` is not finite or not above 0, or `curvature` is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.g_parameter(1, 2);
fprintf('g_parameter: %.12g\n', r);
```
```text
g_parameter: -1
```

- **Method:** One minus the length times the curvature.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `ricemath.paraxial.gouy_phase(rayleigh_range, z)`. With two outputs, `[result, err] = ricemath.paraxial.gouy_phase(rayleigh_range, z)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` or `single` array | your length unit | the Rayleigh range. | Finite and above 0. |
| `z` | `double` or `single` array | the same unit | distance from the waist. | Finite. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The phase, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.gouy_phase(3, 2);
fprintf('gouy_phase: %.12g\n', r);
```
```text
gouy_phase: 0.588002603548
```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `ricemath.paraxial.gouy_phase_one_pass(length, curvature_1, curvature_2)`. With two outputs, `[result, err] = ricemath.paraxial.gouy_phase_one_pass(length, curvature_1, curvature_2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` or `single` array | your length unit | distance between the mirrors. | Finite and above 0. |
| `curvature_1` | `double` or `single` array | 1 per your length unit | curvature of the first mirror. | Finite. |
| `curvature_2` | `double` or `single` array | 1 per your length unit | curvature of the second mirror. | Finite. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The phase, in radians.
- **Errors:** `ricemath:paraxial:invalid_input` or `ricemath:paraxial:no_value`. Cause: An input is not valid, or the cavity is not stable. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.gouy_phase_one_pass(0.5, 1, 1);
fprintf('gouy_phase_one_pass: %.12g\n', r);
```
```text
gouy_phase_one_pass: 1.0471975512
```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `ricemath.paraxial.grin_medium(length, gradient)`. With two outputs, `[result, err] = ricemath.paraxial.grin_medium(length, gradient)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` or `single` array | your length unit | length of the rod. | Finite. |
| `gradient` | `double` or `single` array | 1 per your length unit | strength of the index change. | Finite. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.grin_medium(0.1, 4);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 0.921060994003
b: 0.0973545855772
c: -1.55767336923
d: 0.921060994003
```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `ricemath.paraxial.rayleigh_range_m2(waist_radius, wavelength, index, m2)`. With two outputs, `[result, err] = ricemath.paraxial.rayleigh_range_m2(waist_radius, wavelength, index, m2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index of the medium. | Finite and above 0. |
| `m2` | `double` or `single` array | none | the M squared value of the beam. | Finite and at least 1. |

- **Result:** a `double` or `single` array. The Rayleigh range, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.rayleigh_range_m2(0.001, 1e-6, 1, 2);
fprintf('rayleigh_range_m2: %.12g\n', r);
```
```text
rayleigh_range_m2: 1.57079632679
```

- **Method:** The ideal Rayleigh range divided by `m2`.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `ricemath.paraxial.divergence_half_angle_m2(waist_radius, wavelength, index, m2)`. With two outputs, `[result, err] = ricemath.paraxial.divergence_half_angle_m2(waist_radius, wavelength, index, m2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index of the medium. | Finite and above 0. |
| `m2` | `double` or `single` array | none | the M squared value of the beam. | Finite and at least 1. |

- **Result:** a `double` or `single` array. The half angle, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.divergence_half_angle_m2(0.0005, 1e-6, 1, 2);
fprintf('divergence_half_angle_m2: %.12g\n', r);
```
```text
divergence_half_angle_m2: 0.00127323954474
```

- **Method:** The ideal half angle multiplied by `m2`.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:** `ricemath.paraxial.gouy_phase_hermite_gauss(rayleigh_range, z, m, n)`. With two outputs, `[result, err] = ricemath.paraxial.gouy_phase_hermite_gauss(rayleigh_range, z, m, n)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` or `single` array | your length unit | the Rayleigh range. | Finite and above 0. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |
| `n` | `double` or `single` array | none | number of systems in a row. | Whole number, 0 or more. |

- **Result:** a `double` or `single` array. The Gouy phase, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.gouy_phase_hermite_gauss(0.5, 1.0, 2, 1);
fprintf('gouy_phase_hermite_gauss: %.12g\n', r);
```
```text
gouy_phase_hermite_gauss: 4.42859487118
```

- **Method:** The sum of the two orders plus 1, multiplied by the arc tangent of z divided by the Rayleigh range.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:** `ricemath.paraxial.gouy_phase_laguerre_gauss(rayleigh_range, z, p, l)`. With two outputs, `[result, err] = ricemath.paraxial.gouy_phase_laguerre_gauss(rayleigh_range, z, p, l)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` or `single` array | your length unit | the Rayleigh range. | Finite and above 0. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `p` | `double` or `single` array | none | radial order of the mode. | Whole number, 0 or more. |
| `l` | `double` or `single` array | none | azimuthal order of the mode. | Whole number; it can be negative. |

- **Result:** a `double` or `single` array. The Gouy phase, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.gouy_phase_laguerre_gauss(0.5, 1.0, 1, 2);
fprintf('gouy_phase_laguerre_gauss: %.12g\n', r);
```
```text
gouy_phase_laguerre_gauss: 5.53574358897
```

- **Method:** Twice `p` plus the absolute value of `l` plus 1, multiplied by the arc tangent of z divided by the Rayleigh range.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** `ricemath.paraxial.mode_overlap(q1, q2)`. With two outputs, `[result, err] = ricemath.paraxial.mode_overlap(q1, q2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `q2` | `double` or `single` array | see the C header | input of the function. | Finite. |

- **Result:** a `double` or `single` array. The power coupling, from 0 to 1.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.mode_overlap(struct('re', 0, 'im', 0.5), struct('re', 0, 'im', 0.6));
fprintf('mode_overlap: %.12g\n', r);
```
```text
mode_overlap: 0.99173553719
```

- **Method:** The overlap integral of two Gaussian modes from their complex beam parameters.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** `ricemath.paraxial.system_image(m, object_distance)`. With two outputs, `[result, err] = ricemath.paraxial.system_image(m, object_distance)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |
| `object_distance` | `double` or `single` array | see the C header | input of the function. | Finite. |

- **Result:** a struct with the fields `distance` and `magnification`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.system_image(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), 0.5);
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('system_image %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
system_image distance: 0.125
system_image magnification: -0.25
```

- **Method:** The image distance and the magnification follow from the matrix elements and the object distance.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** `ricemath.paraxial.matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out)`. With two outputs, `[result, err] = ricemath.paraxial.matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `front_principal_point` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `back_principal_point` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `index_in` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `index_out` | `double` or `single` array | see the C header | input of the function. | Finite. |

- **Result:** a struct with the fields `a`, `b`, `c` and `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.matrix_from_cardinal(10, 0.01, -0.01, 1, 1);
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('matrix_from_cardinal %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
matrix_from_cardinal a: 0.9
matrix_from_cardinal b: 0.019
matrix_from_cardinal c: -10
matrix_from_cardinal d: 0.9
```

- **Method:** The matrix that has the given power and principal points.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `matrix_power`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:** `ricemath.paraxial.matrix_power(m, n)`. With two outputs, `[result, err] = ricemath.paraxial.matrix_power(m, n)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |
| `n` | `double` or `single` array | none | number of systems in a row. | Whole number, 0 or more. |

- **Result:** a struct with the fields `a`, `b`, `c` and `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.matrix_power(struct('a', 1, 'b', 0.1, 'c', -1, 'd', 0.9), 3);
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('matrix_power %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
matrix_power a: 0.71
matrix_power b: 0.261
matrix_power c: -2.61
matrix_power d: 0.449
```

- **Method:** The matrix multiplied by itself n times.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** `ricemath.paraxial.round_trip_stability(m)`. With two outputs, `[result, err] = ricemath.paraxial.round_trip_stability(m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |

- **Result:** a `double` or `single` array. The half trace of the matrix; the cavity is stable when its absolute value is below 1.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.round_trip_stability(struct('a', 0.5, 'b', 1, 'c', -0.25, 'd', 0.5));
fprintf('round_trip_stability: %.12g\n', r);
```
```text
round_trip_stability: 0.5
```

- **Method:** Half of the sum of a and d.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** `ricemath.paraxial.round_trip_q(m)`. With two outputs, `[result, err] = ricemath.paraxial.round_trip_q(m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |

- **Result:** a struct with the fields `re` and `im`, the complex beam parameter.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.round_trip_q(struct('a', 0.5, 'b', 1, 'c', -0.25, 'd', 0.5));
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('round_trip_q %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
round_trip_q re: 0
round_trip_q im: 1.15470053838
```

- **Method:** The fixed point of the round trip matrix.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** `ricemath.paraxial.round_trip_gouy(m)`. With two outputs, `[result, err] = ricemath.paraxial.round_trip_gouy(m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |

- **Result:** a `double` or `single` array. The phase, in radians.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.round_trip_gouy(struct('a', 0.5, 'b', 1, 'c', -0.25, 'd', 0.5));
fprintf('round_trip_gouy: %.12g\n', r);
```
```text
round_trip_gouy: 1.0471975512
```

- **Method:** The arc cosine of the half trace, with the sign of b.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** `ricemath.paraxial.mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `waist_out` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `focal_length` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index of the medium. | Finite and above 0. |

- **Result:** a struct with the fields `distance_in` and `distance_out`: the distance from the first waist to the lens and from the lens to the second waist, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.mode_matching_distances(0.0005, 0.001, 5, 1e-6, 1);
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('mode_matching_distances %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
mode_matching_distances out_distance_in: 7.37342573613
mode_matching_distances out_distance_out: 14.4937029445
```

- **Method:** The lens equation with the Gaussian beam rule.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `achromat_powers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:** `ricemath.paraxial.achromat_powers(power, abbe_1, abbe_2)`. With two outputs, `[result, err] = ricemath.paraxial.achromat_powers(power, abbe_1, abbe_2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `abbe_1` | `double` or `single` array | see the C header | input of the function. | Finite. |
| `abbe_2` | `double` or `single` array | see the C header | input of the function. | Finite. |

- **Result:** a struct with the fields `power_1` and `power_2`, the powers of the two lenses, in 1 per your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.achromat_powers(10, 60, 30);
fn = fieldnames(r);
for k = 1:numel(fn)
    fprintf('achromat_powers %s: %.12g\n', fn{k}, r.(fn{k}));
end
```
```text
achromat_powers out_power_1: 20
achromat_powers out_power_2: -10
```

- **Method:** The powers share the total power in the ratio of the two Abbe numbers.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `system_seidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:** `ricemath.paraxial.system_seidel(curvatures, indices, gaps, marginal, chief)`. With two outputs, `[result, err] = ricemath.paraxial.system_seidel(curvatures, indices, gaps, marginal, chief)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | `double` or `single` vector | 1 per your length unit | curvature of each surface. | Finite. |
| `indices` | `double` or `single` vector | none | refractive index of each space, one more than the surfaces. | Finite and above 0. |
| `gaps` | `double` or `single` vector | your length unit | distance between two surfaces, one less than the surfaces. | Finite. |
| `marginal` | struct | none | struct with `height` and `slope` of the marginal ray. | Finite. |
| `chief` | struct | none | struct with `height` and `slope` of the chief ray. | Finite. |

- **Result:** a struct with the scalar fields `spherical`, `coma`, `astigmatism`, `petzval` and `distortion`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: A list has the wrong length or an input is not valid; the message names the field. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.system_seidel([0.1, -0.1], [1, 1.5, 1], [0.01], struct('height', 1, 'slope', 0), struct('height', 0, 'slope', 0.1));
fprintf('system_seidel spherical: %.12g\n', r.spherical);
fprintf('system_seidel petzval: %.12g\n', r.petzval);
```
```text
system_seidel spherical: 0.00333007534238
system_seidel petzval: 0.000666666666667
```

- **Method:** The sum of the Seidel terms of each surface for the two rays.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

- **Call:** `ricemath.paraxial.hermite_gauss_amplitude(l, m, x, y, z, waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.hermite_gauss_amplitude(l, m, x, y, z, waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |
| `m` | `double` or `single` array | none | mode order in y. | Whole number, 0 or more. |
| `x` | `double` or `single` array | your length unit | horizontal distance from the axis. | Finite. |
| `y` | `double` or `single` array | your length unit | vertical distance from the axis. | Finite. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | your length unit | refractive index of the medium. | Finite and above 0. |

- **Result:** a struct with the fields `re` and `im`, each a `double` or `single` array with the broadcast shape of the inputs. The real and the imaginary part of the amplitude, in 1 per your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, for example a waist, a wavelength or an index that is not above 0, or an order above 10000. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
a = ricemath.paraxial.hermite_gauss_amplitude(0, 0, 0, 0, 0, 0.001, 1e-6, 1);
fprintf('hermite_gauss_amplitude: %.12g %.12g\n', a.re, a.im);
```
```text
hermite_gauss_amplitude: 797.884560803 0
```

- **Method:** The Hermite-Gauss mode with total power 1: the time factor is exp(-i k z), the Gouy phase is exp(+i (l+m+1) atan(z/zR)), and 1/R = z/(z^2 + zR^2). The field has the unit 1 per length.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

- **Call:** `ricemath.paraxial.hermite_gauss_intensity(l, m, x, y, z, waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.hermite_gauss_intensity(l, m, x, y, z, waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | `double` or `single` array | none | mode order in x. | Whole number, 0 or more. |
| `m` | `double` or `single` array | none | mode order in y. | Whole number, 0 or more. |
| `x` | `double` or `single` array | your length unit | horizontal distance from the axis. | Finite. |
| `y` | `double` or `single` array | your length unit | vertical distance from the axis. | Finite. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | your length unit | refractive index of the medium. | Finite and above 0. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The intensity, in 1 per your length unit squared.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, for example a waist, a wavelength or an index that is not above 0, or an order above 10000. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.hermite_gauss_intensity(0, 0, 0, 0, 0, 0.001, 1e-6, 1);
fprintf('hermite_gauss_intensity: %.12g\n', r);
```
```text
hermite_gauss_intensity: 636619.772368
```

- **Method:** The squared size of the amplitude. The total power is 1, so the unit is 1 per length squared.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

- **Call:** `ricemath.paraxial.laguerre_gauss_amplitude(p, l, r, phi, z, waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.laguerre_gauss_amplitude(p, l, r, phi, z, waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none | number of rings. | Whole number, 0 or more. |
| `l` | `double` or `single` array | none | azimuthal order. | Whole number. |
| `r` | `double` or `single` array | your length unit | distance from the axis. | 0 or more. |
| `phi` | `double` or `single` array | your length unit | angle around the axis, in radians. | Finite. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | your length unit | refractive index of the medium. | Finite and above 0. |

- **Result:** a struct with the fields `re` and `im`, each a `double` or `single` array with the broadcast shape of the inputs. The real and the imaginary part of the amplitude, in 1 per your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, for example a waist, a wavelength or an index that is not above 0, or an order above 10000. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
a = ricemath.paraxial.laguerre_gauss_amplitude(0, 0, 0, 0, 0, 0.001, 1e-6, 1);
fprintf('laguerre_gauss_amplitude: %.12g %.12g\n', a.re, a.im);
```
```text
laguerre_gauss_amplitude: 797.884560803 0
```

- **Method:** The Laguerre-Gauss mode with total power 1: the time factor is exp(-i k z), the Gouy phase is exp(+i (2p+|l|+1) atan(z/zR)), and 1/R = z/(z^2 + zR^2). The field has the unit 1 per length.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

- **Call:** `ricemath.paraxial.laguerre_gauss_intensity(p, l, r, phi, z, waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.laguerre_gauss_intensity(p, l, r, phi, z, waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `double` or `single` array | none | number of rings. | Whole number, 0 or more. |
| `l` | `double` or `single` array | none | azimuthal order. | Whole number. |
| `r` | `double` or `single` array | your length unit | distance from the axis. | 0 or more. |
| `phi` | `double` or `single` array | your length unit | angle around the axis, in radians. | Finite. |
| `z` | `double` or `single` array | your length unit | distance from the waist. | Finite. |
| `waist_radius` | `double` or `single` array | your length unit | radius of the beam at the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | your length unit | wavelength in vacuum. | Finite and above 0. |
| `index` | `double` or `single` array | your length unit | refractive index of the medium. | Finite and above 0. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The intensity, in 1 per your length unit squared.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, for example a waist, a wavelength or an index that is not above 0, or an order above 10000. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.laguerre_gauss_intensity(0, 0, 0, 0, 0, 0.001, 1e-6, 1);
fprintf('laguerre_gauss_intensity: %.12g\n', r);
```
```text
laguerre_gauss_intensity: 636619.772368
```

- **Method:** The squared size of the amplitude. The total power is 1, so the unit is 1 per length squared.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `ricemath.paraxial.mirror_spot_radii(length, curvature_1, curvature_2, wavelength)`. With two outputs, `[result, err] = ricemath.paraxial.mirror_spot_radii(length, curvature_1, curvature_2, wavelength)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` or `single` array | your length unit | distance between the mirrors. | Finite and above 0. |
| `curvature_1` | `double` or `single` array | 1 per your length unit | curvature of the first mirror. | Finite. |
| `curvature_2` | `double` or `single` array | 1 per your length unit | curvature of the second mirror. | Finite. |
| `wavelength` | `double` or `single` array | the same length unit | wavelength in the cavity. | Finite and above 0. |

- **Result:** a scalar struct. Two radii: on the first mirror and on the second mirror. Each field is a `double` or `single` array with the broadcast shape. Fields: `out_mirror_1`, `out_mirror_2`.
- **Errors:** `ricemath:paraxial:invalid_input` or `ricemath:paraxial:no_value`. Cause: An input is not valid, or the cavity is not stable. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.mirror_spot_radii(0.5, 1, 1, 1e-06);
fprintf('out_mirror_1: %.12g\n', r.out_mirror_1);
fprintf('out_mirror_2: %.12g\n', r.out_mirror_2);
```
```text
out_mirror_1: 0.000428691379052
out_mirror_2: 0.000428691379052
```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** `ricemath.paraxial.partial_dispersion(index_short, index_long, index_f, index_c)`. With two outputs, `[result, err] = ricemath.paraxial.partial_dispersion(index_short, index_long, index_f, index_c)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | `double` or `single` array | none | index at the shorter wavelength. | Finite and above 0. |
| `index_long` | `double` or `single` array | none | index at the longer wavelength. | Finite and above 0. |
| `index_f` | `double` or `single` array | none | index at the F line. | Finite and above 0. |
| `index_c` | `double` or `single` array | none | index at the C line. | Finite and above 0, and not equal to `index_f`. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The partial dispersion, a number without a unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An index is not valid, `index_f` equals `index_c`, or the result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.partial_dispersion(1.52, 1.51, 1.5224, 1.5143);
fprintf('partial_dispersion: %.12g\n', r);
```
```text
partial_dispersion: 1.23456790123
```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `ricemath.paraxial.propagation(distance)`. With two outputs, `[result, err] = ricemath.paraxial.propagation(distance)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `double` or `single` array | your length unit | length of the gap. | Any finite number. A negative number moves the ray backward. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `distance` is NaN (not a number) or infinite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.propagation(0.25);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 1
b: 0.25
c: 0
d: 1
```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `ricemath.paraxial.rayleigh_range(waist_radius, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.rayleigh_range(waist_radius, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` or `single` array | your length unit | radius of the waist. | Finite and above 0. |
| `wavelength` | `double` or `single` array | the same unit | vacuum wavelength. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index of the medium. | Finite and above 0. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The Rayleigh range, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite or is not above 0, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.rayleigh_range(0.001, 1e-06, 1);
fprintf('rayleigh_range: %.12g\n', r);
```
```text
rayleigh_range: 3.14159265359
```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `ricemath.paraxial.real_refract(curvature, index_before, index_after, ray)`. With two outputs, `[result, err] = ricemath.paraxial.real_refract(curvature, index_before, index_after, ray)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` or `single` array | 1 per your length unit | one divided by the radius. | Finite. |
| `index_before` | `double` or `single` array | none | index before the surface, above 0. | none |
| `index_after` | `double` or `single` array | none | index after the surface, above 0. | none |
| `ray` | struct `height, slope` | see the fields | the height and the tangent of the slope angle. | Both are finite. |

- **Result:** a scalar struct. A ray after the surface. Each field is a `double` or `single` array with the broadcast shape. Fields: `height`, `slope`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.real_refract(2, 1, 1.5, struct('height', 0.01, 'slope', 0.02));
fprintf('height: %.12g\n', r.height);
fprintf('slope: %.12g\n', r.slope);
```
```text
height: 0.0100013347418
slope: 0.00665925660034
```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `ricemath.paraxial.real_transfer(distance, ray)`. With two outputs, `[result, err] = ricemath.paraxial.real_transfer(distance, ray)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `double` or `single` array | your length unit | length of the gap. | Finite. |
| `ray` | struct `height, slope` | see the fields | the height and the tangent of the slope angle. | Both are finite. |

- **Result:** a scalar struct. A ray at the end of the gap. Each field is a `double` or `single` array with the broadcast shape. Fields: `height`, `slope`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.real_transfer(0.5, struct('height', 0.01, 'slope', 0.02));
fprintf('height: %.12g\n', r.height);
fprintf('slope: %.12g\n', r.slope);
```
```text
height: 0.02
slope: 0.02
```

- **Method:** The height grows by the tangent of the slope times the distance.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `ricemath.paraxial.secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)`. With two outputs, `[result, err] = ricemath.paraxial.secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` or `single` array | your length unit | focal length of the pair. | Finite and not 0. |
| `partial_1` | `double` or `single` array | none | partial dispersion of the first glass. | Finite. |
| `abbe_1` | `double` or `single` array | none | Abbe number of the first glass. | Finite and not 0. |
| `partial_2` | `double` or `single` array | none | partial dispersion of the second glass. | Finite. |
| `abbe_2` | `double` or `single` array | none | Abbe number of the second glass. | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The focus shift that stays, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, the two Abbe numbers are equal, or the result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.secondary_spectrum(0.1, 0.3, 64, 0.28, 36);
fprintf('secondary_spectrum: %.12g\n', r);
```
```text
secondary_spectrum: 7.14285714286e-05
```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `ricemath.paraxial.stop_shift_seidel(sums, e)`. With two outputs, `[result, err] = ricemath.paraxial.stop_shift_seidel(sums, e)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | struct `spherical, coma, astigmatism, petzval, distortion` | see the fields | the five Seidel sums for the first stop place. | Finite. |
| `e` | `double` or `single` array | none | the stop shift, a number without a unit. | Finite. |

- **Result:** a scalar struct. The five Seidel sums for the new stop place. Each field is a `double` or `single` array with the broadcast shape. Fields: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, or a result is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.stop_shift_seidel(struct('spherical', 0.1, 'coma', 0.2, 'astigmatism', 0.3, 'petzval', 0.4, 'distortion', 0.5), 0.5);
fprintf('spherical: %.12g\n', r.spherical);
fprintf('coma: %.12g\n', r.coma);
fprintf('astigmatism: %.12g\n', r.astigmatism);
fprintf('petzval: %.12g\n', r.petzval);
fprintf('distortion: %.12g\n', r.distortion);
```
```text
spherical: 0.1
coma: 0.25
astigmatism: 0.525
petzval: 0.4
distortion: 1.3125
```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** `ricemath.paraxial.surface_seidel(curvature, index_before, index_after, marginal, chief)`. With two outputs, `[result, err] = ricemath.paraxial.surface_seidel(curvature, index_before, index_after, marginal, chief)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` or `single` array | 1 per your length unit | curvature of the surface. | Finite. |
| `index_before` | `double` or `single` array | none | index before the surface, above 0. | none |
| `index_after` | `double` or `single` array | none | index after the surface, above 0. | none |
| `marginal` | struct `height, slope` | see the fields | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. | Finite. |
| `chief` | struct `height, slope` | see the fields | the chief ray (a ray through the centre of the opening), as height and slope. | Finite. |

- **Result:** a scalar struct. The five Seidel sums for the surface. Each field is a `double` or `single` array with the broadcast shape. Fields: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, an index is not above 0, or a sum is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.surface_seidel(2, 1, 1.5, struct('height', 0.01, 'slope', 0.02), struct('height', -0.005, 'slope', 0.03));
fprintf('spherical: %.12g\n', r.spherical);
fprintf('coma: %.12g\n', r.coma);
fprintf('astigmatism: %.12g\n', r.astigmatism);
fprintf('petzval: %.12g\n', r.petzval);
fprintf('distortion: %.12g\n', r.distortion);
```
```text
spherical: 2.48888888889e-07
coma: 1.24444444444e-07
astigmatism: 6.22222222222e-08
petzval: 1.06666666667e-07
distortion: 8.44444444444e-08
```

- **Method:** The third-order formulas of Seidel for a spherical surface.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `ricemath.paraxial.system_matrix(elements)`. With two outputs, `[result, err] = ricemath.paraxial.system_matrix(elements)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | struct `a, b, c, d` of vectors, at most 64 long | see the fields | a list of matrices in the order that the light meets them. | Each element is finite. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An element is not finite, or a product is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.system_matrix(struct('a', [1 1], 'b', [0 0.1], 'c', [-10 0], 'd', [1 1]));
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 0
b: 0.1
c: -10
d: 1
```

- **Method:** The matrices are multiplied in order, with the first part on the right.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `ricemath.paraxial.thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index)`. With two outputs, `[result, err] = ricemath.paraxial.thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `double` or `single` array | 1 per your length unit | curvature of the first face. | Finite. |
| `curvature_2` | `double` or `single` array | 1 per your length unit | curvature of the second face. | Finite. |
| `thickness` | `double` or `single` array | your length unit | thickness on the axis. | Finite. |
| `lens_index` | `double` or `single` array | none | index of the glass, above 0. | none |
| `medium_index` | `double` or `single` array | none | index around the lens, above 0. | none |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The focal length, in your length unit.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.thick_lens_focal_length(0.05, -0.05, 0.01, 1.5, 1);
fprintf('thick_lens_focal_length: %.12g\n', r);
```
```text
thick_lens_focal_length: 20.0016668056
```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `ricemath.paraxial.thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index)`. With two outputs, `[result, err] = ricemath.paraxial.thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `double` or `single` array | 1 per your length unit | curvature of the first face. | Finite. |
| `curvature_2` | `double` or `single` array | 1 per your length unit | curvature of the second face. | Finite. |
| `thickness` | `double` or `single` array | your length unit | thickness on the axis. | Finite. |
| `lens_index` | `double` or `single` array | none | index of the glass, above 0. | none |
| `medium_index` | `double` or `single` array | none | index around the lens, above 0. | none |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, or an element of the result is too large. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.thick_lens_matrix(0.05, -0.05, 0.01, 1.5, 1);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 0.999833333333
b: 0.00666666666667
c: -0.0499958333333
d: 0.999833333333
```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `ricemath.paraxial.thin_lens(focal_length)`. With two outputs, `[result, err] = ricemath.paraxial.thin_lens(focal_length)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` or `single` array | your length unit | focal length. | Any finite number except 0. A negative number is a diverging lens. |

- **Result:** a scalar struct. A ray matrix. Each field is a `double` or `single` array with the broadcast shape. Fields: `a`, `b`, `c`, `d`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `focal_length` is 0, NaN or infinite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.thin_lens(0.1);
fprintf('a: %.12g\n', r.a);
fprintf('b: %.12g\n', r.b);
fprintf('c: %.12g\n', r.c);
fprintf('d: %.12g\n', r.d);
```
```text
a: 1
b: 0
c: -10
d: 1
```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `ricemath.paraxial.thin_lens_image(focal_length, object_distance)`. With two outputs, `[result, err] = ricemath.paraxial.thin_lens_image(focal_length, object_distance)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` or `single` array | your length unit | focal length. | Finite and not 0. |
| `object_distance` | `double` or `single` array | the same unit | distance from the object to the lens. | Finite. |

- **Result:** a scalar struct. An image: its distance behind the lens and its magnification. Each field is a `double` or `single` array with the broadcast shape. Fields: `distance`, `magnification`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.thin_lens_image(0.1, 0.3);
fprintf('distance: %.12g\n', r.distance);
fprintf('magnification: %.12g\n', r.magnification);
```
```text
distance: 0.15
magnification: -0.5
```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `ricemath.paraxial.thin_lens_seidel(power, lens_index, shape, position, height, lagrange)`. With two outputs, `[result, err] = ricemath.paraxial.thin_lens_seidel(power, lens_index, shape, position, height, lagrange)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` or `single` array | 1 per your length unit | power of the lens. | Finite and not 0. |
| `lens_index` | `double` or `single` array | none | index of the glass. | Finite and above 1. |
| `shape` | `double` or `single` array | none | the shape factor of the lens. | Finite. |
| `position` | `double` or `single` array | none | the object position factor. | Finite. |
| `height` | `double` or `single` array | your length unit | marginal ray height at the lens. | Finite. |
| `lagrange` | `double` or `single` array | none | the Lagrange invariant of the system. | Finite. |

- **Result:** a scalar struct. The five Seidel sums for the lens. Each field is a `double` or `single` array with the broadcast shape. Fields: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not valid, or a sum is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.thin_lens_seidel(10, 1.5, 0, 0, 0.01, 0.001);
fprintf('spherical: %.12g\n', r.spherical);
fprintf('coma: %.12g\n', r.coma);
fprintf('astigmatism: %.12g\n', r.astigmatism);
fprintf('petzval: %.12g\n', r.petzval);
fprintf('distortion: %.12g\n', r.distortion);
```
```text
spherical: 2.25e-05
coma: 0
astigmatism: 1e-05
petzval: 6.66666666667e-06
distortion: 0
```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `ricemath.paraxial.trace_ray(m, ray)`. With two outputs, `[result, err] = ricemath.paraxial.trace_ray(m, ray)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | struct `a, b, c, d` | see the fields | the system matrix, with finite elements. | none |
| `ray` | struct `height, slope` | see the fields | the start height. | Both are finite. |

- **Result:** a scalar struct. A ray with the new height and slope. Each field is a `double` or `single` array with the broadcast shape. Fields: `height`, `slope`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: The matrix or the ray is not finite, or the result is too large for the number type. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.trace_ray(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), struct('height', 0.01, 'slope', 0.02));
fprintf('height: %.12g\n', r.height);
fprintf('slope: %.12g\n', r.slope);
```
```text
height: 0.01
slope: -0.08
```

- **Method:** The matrix is multiplied by the height and slope of the ray.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `ricemath.paraxial.transform_q(m, q)`. With two outputs, `[result, err] = ricemath.paraxial.transform_q(m, q)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | struct `a, b, c, d` | see the fields | the system matrix. | All elements are finite. |
| `q` | struct `re, im` | see the fields | the q parameter of the beam before the system, a complex number with finite parts. | The imaginary part must describe a real beam. |

- **Result:** a scalar struct. The q parameter after the system. Each field is a `double` or `single` array with the broadcast shape. Fields: `re`, `im`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An element of `m` or a part of `q` is not finite, or the result has no finite value. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.transform_q(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), struct('re', 0, 'im', 3));
fprintf('re: %.12g\n', r.re);
fprintf('im: %.12g\n', r.im);
```
```text
re: -0.0998890122087
im: 0.00332963374029
```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `version`

**In plain words:** Gives the version of the library as text.

- **Call:** `ricemath.paraxial.version()`. This function has one output only.
- **Inputs:** none.
- **Result:** a `char` row vector. It holds the version of the library.
- **Errors:** none.
- **Example:**

<!-- example -->
```matlab
fprintf('%s\n', class(ricemath.paraxial.version()));
```
```text
char
```

- **Method:** The function returns the version text of the C library.

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `ricemath.paraxial.waist_after_system(m, waist, wavelength, index_in, index_out)`. With two outputs, `[result, err] = ricemath.paraxial.waist_after_system(m, waist, wavelength, index_in, index_out)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | struct `a, b, c, d` | see the fields | the system matrix. | All elements are finite. |
| `waist` | struct `radius, position` | see the fields | the waist before the system: its radius and its position. | none |
| `wavelength` | `double` or `single` array | your length unit | vacuum wavelength. | Finite and above 0. |
| `index_in` | `double` or `single` array | none | index before the system, above 0. | none |
| `index_out` | `double` or `single` array | none | index after the system, above 0. | none |

- **Result:** a scalar struct. The new waist: its radius and its position. Each field is a `double` or `single` array with the broadcast shape. Fields: `radius`, `position`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite or is not above 0 where it must be, or the result has no finite value. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.waist_after_system(struct('a', 1, 'b', 0, 'c', -10, 'd', 1), struct('radius', 0.001, 'position', 0), 1e-06, 1, 1);
fprintf('radius: %.12g\n', r.radius);
fprintf('position: %.12g\n', r.position);
```
```text
radius: 3.18148750949e-05
position: 0.0998987813723
```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** `ricemath.paraxial.waist_from_beam(beam_radius, curvature, wavelength, index)`. With two outputs, `[result, err] = ricemath.paraxial.waist_from_beam(beam_radius, curvature, wavelength, index)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | `double` or `single` array | your length unit | radius at the measured place. | Finite and above 0. |
| `curvature` | `double` or `single` array | 1 per your length unit | wave front curvature there. | Finite. |
| `wavelength` | `double` or `single` array | the same unit | vacuum wavelength. | Finite and above 0. |
| `index` | `double` or `single` array | none | refractive index. | Finite and above 0. |

- **Result:** a scalar struct. A waist: its radius and its distance from the measured place. Each field is a `double` or `single` array with the broadcast shape. Fields: `radius`, `position`.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: An input is not finite or is not above 0 where it must be, or the result is too large. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.waist_from_beam(0.001, 2, 1e-06, 1);
fprintf('radius: %.12g\n', r.radius);
fprintf('position: %.12g\n', r.position);
```
```text
radius: 0.000157176725478
position: -0.487647738484
```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `ricemath.paraxial.wavefront_curvature(rayleigh_range, z)`. With two outputs, `[result, err] = ricemath.paraxial.wavefront_curvature(rayleigh_range, z)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` or `single` array | your length unit | the Rayleigh range. | Finite and above 0. |
| `z` | `double` or `single` array | the same unit | distance from the waist. | Finite. |

- **Result:** a `double` or `single` array with the broadcast shape of the inputs. The curvature, in 1 per your length unit. It is 0 at the waist.
- **Errors:** `ricemath:paraxial:invalid_input`. Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. Correct the input and call again. With two outputs, the call gives the error in `err` and does not throw.
- **Example:**

<!-- example -->
```matlab
r = ricemath.paraxial.wavefront_curvature(3, 2);
fprintf('wavefront_curvature: %.12g\n', r);
```
```text
wavefront_curvature: 0.153846153846
```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.
- **Single precision:** if one input is `single`, the call uses the `f32` function and the result is `single`.

## Measured inputs

You can give a number that you know only to a limit, such as a focal length of 0.100 metres with a limit of 0.001 metres.
Give it as a scalar struct with the fields `value` and `std_dev` (the standard deviation, a measure of the spread). Mix these structs with plain numbers, in the same argument order as before.
A plain number counts as exact.
Plain calls do not change: a call with only plain numbers gives the same result as it did before.

Plain call and measured call, side by side:

```matlab
plain = ricemath.paraxial.thin_lens(0.1);
measured = ricemath.paraxial.thin_lens(struct('value', 0.1, 'std_dev', 0.001));
disp(plain.c)           % -10
disp(measured.c.value)  % -10
disp(measured.c.std_dev)    % 0.1
disp(measured.c.gradient)   % 100
```

- **Result:** each output holds `value`, `std_dev` and `gradient`. A function with one output gives these fields directly. A function with many outputs gives one such struct for each output name.
- **Gradient:** a row vector. It holds the change of the output for each input, in argument order. A record input (a struct of fields) gives one entry for each field, in the field order.
- **Independent inputs:** the library treats all inputs as independent. Use this when your measurements do not share a source.
- **Rejected inputs:** a struct array gives an error that asks for a scalar struct. A negative, infinite or NaN `std_dev` gives an error that names `std_dev`. An invalid `value` gives the same error as the plain call.
- **Near a limit:** if two times `std_dev` reaches the edge of the valid range, you get the full result and a warning with the identifier `ricemath:paraxial:near_limit` that names the input.
- **Lost outputs:** if a nearby jump makes an output unavailable, its `value`, `std_dev` and `gradient` are `NaN`, and its `unavailable` field holds the reason. The other outputs are normal. If no output is left, the call throws a `no_value` error.

Correlated inputs: when two inputs share a source, use the gradient to find the combined spread.
For two inputs with the same error of 0.001, a fully correlated error is the sum of the gradient terms:

```matlab
r = ricemath.paraxial.thin_lens_image(struct('value', 0.1, 'std_dev', 0.001), ...
                                      struct('value', 0.2, 'std_dev', 0.001));
g = r.distance.gradient;
correlated = abs(g(1) * 0.001 + g(2) * 0.001);
independent = r.distance.std_dev;
```

MATLAB cannot tell a RiceMath `Uncertain` handle that is stored in a `double` from an ordinary `double`. The library does not try. Pass measured values only as scalar structs.

## Errors

Every function except `version` can give an error in one of two ways.

- **One output:** a failure throws an error. Its identifier is `ricemath:paraxial:<kind>`. Catch it with `try ... catch err` and read `err.identifier`.
- **Two outputs:** `[result, err] = ...`. On success, `err` is `[]`. On failure, `result` is `[]` and `err` is a scalar struct. There is no partial result.

The kinds are:

- `invalid_input`: an input value is not valid. For example, a focal length of 0.
- `no_value`: the inputs are valid, but the answer does not exist.
- `null_pointer`: an internal pointer was null. A user does not normally see this.
- `panic`: the library stopped on an internal fault.
- `unknown_error`: the library gave a code that this binding does not know.

The error struct has these fields:

- `status`, `code`: the number of the error in the C library.
- `kind_name`: the kind, as text.
- `message`: a sentence about the error.
- `set`, `field`, `reason`: the name of the input set, the name of the input field and the cause.
- `position`: the zero-based number of the argument, or `[]` if there is none.
- `expected`, `found`, `index` (`uint64`) and `expected_value`, `found_value` (`double`): they exist only when the error has these details. For example, `system_matrix` with more than 64 elements gives `expected = 64` and the real length in `found`.

Errors belong to each call. No shared "last error" exists.

A wrong input type or shape (for example a text where a number is needed) throws an error in both forms. It is not a library error.

## Number types

- **Inputs:** full real `double` or `single` arrays. Complex and sparse arrays are not valid. Integer arrays are not valid.
- **Shapes:** inputs broadcast over singleton dimensions. The result has the broadcast shape.
- **Structs:** a struct input has numeric arrays as fields. The q parameter uses the fields `re` and `im`, not a MATLAB complex number.
- **Precision:** if any input, or any field of a struct input, is `single`, the call uses single precision and the result is `single`. Otherwise the result is `double`.
- **`system_matrix`:** the input is one scalar struct with the vectors `a`, `b`, `c`, `d` of equal length, in the order that the light travels. The longest length is 64. Empty vectors give the identity matrix.
- **Light:** it travels along increasing z. Ray slopes are not reduced. Mirrors are unfolded. Wavelengths in a cavity are in the cavity medium.
- **Waist position:** it is relative to the reference plane, and negative before the plane. For `cavity_waist`, it is the distance from mirror 1.
- **`cardinal_points`:** the front and back coordinates are relative to the input and output planes.
- **`mirror_spot_radii`:** it returns one struct, in the order of the mirror numbers.

## Accuracy

The results of the MATLAB functions have the same bits as the results of the Rust library. This holds in double and in single precision, and it includes the sign of zero. The gateway does no arithmetic of its own. The library uses `libm` for sine, square root and the other functions of this kind.

The gate compares each MATLAB function with the Rust result. The largest difference is 0 bits. The gate also compares the Rust results with reference values from an independent high-precision calculation. Each function has its own bound. The bounds and the largest errors are in the [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json).

## Release notes

Newest first. This list shows only what a MATLAB or Octave user can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** this page has a plain-language section for each function.
- **0.1.1 (2026-12-12):** the C library has a header with every function in `f64` and `f32`. The MATLAB and Octave binding builds from a checkout of this repository. It is not in a package registry.
- **0.1.0 (2026-12-08):** first release of the Rust crate on crates.io, with 25 functions. The MATLAB and Octave binding was not part of this release.

## Help

To report a fault or ask a question, open an issue: [issues](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

This section is for maintainers.

- The binding is one C MEX gateway (`matlab/src/mex_core.c`), linked statically with the C library. The files in `matlab/generated/` come from the C header. Run `python3 -I tools/matlab/gen_mex.py --check` to see if they are current. The command with `--list` gives the names of the exported functions.
- The MEX file is a host binary. Build it again for another operating system, processor or MEX version.
- Only C functions in the list of the generator have a wrapper. The C names are `rm_paraxial_<name>`, and `<name>_f32` is the single-precision name.
- The gate runs `tools/gate.sh`. Its last line must be `GATE GREEN`. Its MATLAB steps check the generated files, run MISS_HIT (`mh_style`, `mh_lint`, `mh_metric --ci`), lint the C gateway (GCC, clang-tidy, cppcheck), build the MEX file, and replay the generated fixtures against the native Rust results in both precisions. `checkcode` is an owner step (D54).
- MATLAB lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>` on the smallest item.
- `run_tests()` runs each `matlab/tests/test_*.m`. `test_docs.m` checks the example of `matlab/examples/example.m`, its output and the exported names. `test_page_examples.m` runs each example of this page that follows a line `<!-- example -->`, and compares its printed output with the block after it. `test_pkg.m` builds, installs and loads the package with temporary prefixes, checks double and single calls, then removes everything.
- The page examples were made by running the same calls through the Python binding on the same C library. The gate does not run Python for them. It runs them in Octave.
- The `plain words` of each function are copied from `docs/pages/functions.md`. `tools/check_pages.py` checks them.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
