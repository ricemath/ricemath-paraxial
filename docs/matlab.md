# ricemath.paraxial, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.


The package has 35 optical functions and `version`.
It works with small ray angles, ideal Gaussian beams and third-order Seidel errors.
The exact ray functions `real_transfer` and `real_refract` also accept larger angles.
Use one length unit in each calculation. The examples use metres.
Cavity functions take the wavelength **in the cavity medium**.
Other beam functions take the vacuum wavelength and a refractive index.

## Install

Build from a checkout of this repository. There is no File Exchange or other registry package.
Use Rust, Python 3 and a C compiler. The Octave package requires Octave 8.0 or later.
The MATLAB build uses the R2018a MEX interface (`-R2018a`).
The Linux build commands are below. The Octave build runs in the project checks.
The MATLAB command has not been tested there. No wider MATLAB version range is verified.
The binary depends on the operating system, processor and MEX interface.
Build it again for a different host. Other platforms need the corresponding library and linker flags.

Build the C library first, from the repository root.
The commands use a local Cargo dependency cache. If it is empty, omit `--offline` on the first build:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-paraxial-capi
mkdir -p target/matlab
```

### Octave

Install `mkoctfile` with Octave. Build the MEX file (a native function that Octave can load):

```sh
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_paraxial_mex.mex
```

From Octave in the repository root, make and install a local package:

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

In later Octave sessions, use `pkg load ricemath-paraxial`.
No import statement is needed. Call functions with the `ricemath.paraxial.` prefix.

### MATLAB

Configure the C compiler with `mex -setup C`. After the C library build, run:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_paraxial_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_paraxial_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Run the `addpath` line in each new MATLAB session.
Use the same function prefix as in Octave. MATLAB does not use Octave's `pkg` command.

## Quick start

Run these programs after installation. The first is also available as
[example.m](https://github.com/ricemath/ricemath-paraxial/blob/main/matlab/examples/example.m).
It prints five optical results and an error. `fprintf` controls the printed precision.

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

Catch a failed call with `try` and `catch`. The identifier tells you the error kind.

```matlab
try
    result = ricemath.paraxial.thin_lens(0);
catch fault
    fprintf('%s\n', fault.identifier);
end
```

```text
ricemath:paraxial:invalid_input
```

## Functions

- **Paraxial:** describes light rays that stay close to the main line of the system and make only small angles with it.
- **Optical axis:** the straight line through the centre of the lenses and mirrors.
- **Ray:** one line of light. Here it has a height above the axis and a slope.
- **Slope:** the angle of a ray to the axis, in radians. For small angles it is nearly the same as the angle itself.
- **Radian:** a unit of angle. A half turn is about 3.14159 radians.
- **Ray matrix (ABCD matrix):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **Focal length:** the distance from a lens to the point where parallel light meets.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **Refractive index:** a number that tells how much a material slows light. Vacuum has index 1.
- **Wavelength:** the distance between two crests of a light wave. Beam functions use the wavelength in vacuum. Cavity functions use the wavelength in the cavity medium.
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


Light travels along increasing `z`. Ray slopes are not multiplied by the refractive index.
A mirror matrix describes reflection as continued forward travel (an unfolded mirror).
Surface curvature is positive when its centre is after the surface.
Mirror curvature is positive for a concave focusing mirror.
Waist positions are relative to the reference plane; a negative position is before it.
A cavity waist position is measured from mirror 1.
Focal and other cardinal coordinates use the input plane for front points and the output plane for back points.
A real object before a thin lens has positive object distance.
A real image behind it has positive image distance.

Each numeric input below is a full real `double` or `single` array of any size.
Scalar values are 1-by-1 arrays. Singleton dimensions expand to match other inputs.
This expansion is called broadcasting. Dimensions must agree or have size 1.
A struct input is one scalar struct whose fields are numeric arrays.
`system_matrix` instead takes equal-length field vectors, with at most 64 elements.
Every numeric result has the broadcast size, including each field of a result struct.
Any `single` input or struct field selects single precision for the whole call.
This rule applies to every function below except `version`, which returns text.

| Function | Purpose |
|---|---|
| [abbe_number](#abbe_number) | The Abbe number. A high number means little colour spread. |
| [axial_colour](#axial_colour) | The focus shift, in your length unit. |
| [beam_radius](#beam_radius) | The beam radius at `z`, in your length unit. |
| [best_form_shape](#best_form_shape) | The shape factor of the best lens. |
| [cardinal_points](#cardinal_points) | The power and the places of the focal, principal and nodal points. |
| [cavity_waist](#cavity_waist) | A waist: its radius and its distance from the first mirror. |
| [compose](#compose) | A ray matrix. |
| [curved_interface](#curved_interface) | A ray matrix. |
| [curved_mirror](#curved_mirror) | A ray matrix. |
| [determinant](#determinant) | One number. |
| [divergence_half_angle](#divergence_half_angle) | The half angle, in radians. |
| [g_parameter](#g_parameter) | The g number. |
| [gouy_phase](#gouy_phase) | The phase, in radians. |
| [gouy_phase_one_pass](#gouy_phase_one_pass) | The phase, in radians. |
| [grin_medium](#grin_medium) | A ray matrix. |
| [mirror_spot_radii](#mirror_spot_radii) | Two radii: on the first mirror and on the second mirror. |
| [partial_dispersion](#partial_dispersion) | The partial dispersion, a number without a unit. |
| [propagation](#propagation) | A ray matrix. |
| [rayleigh_range](#rayleigh_range) | The Rayleigh range, in your length unit. |
| [real_refract](#real_refract) | A ray after the surface. |
| [real_transfer](#real_transfer) | A ray at the end of the gap. |
| [secondary_spectrum](#secondary_spectrum) | The focus shift that stays, in your length unit. |
| [stop_shift_seidel](#stop_shift_seidel) | The five Seidel sums for the new stop place. |
| [surface_seidel](#surface_seidel) | The five Seidel sums for the surface. |
| [system_matrix](#system_matrix) | A ray matrix. |
| [thick_lens_focal_length](#thick_lens_focal_length) | The focal length, in your length unit. |
| [thick_lens_matrix](#thick_lens_matrix) | A ray matrix. |
| [thin_lens](#thin_lens) | A ray matrix. |
| [thin_lens_image](#thin_lens_image) | An image: its distance behind the lens and its magnification. |
| [thin_lens_seidel](#thin_lens_seidel) | The five Seidel sums for the lens. |
| [trace_ray](#trace_ray) | A ray with the new height and slope. |
| [transform_q](#transform_q) | The q parameter after the system. |
| [version](#version) | Library version |
| [waist_after_system](#waist_after_system) | The new waist: its radius and its position. |
| [waist_from_beam](#waist_from_beam) | A waist: its radius and its distance from the measured place. |
| [wavefront_curvature](#wavefront_curvature) | The curvature, in 1 per your length unit. It is 0 at the waist. |

Not in this language: `mode_overlap`, `mode_matching_distances`, `system_image`, `matrix_from_cardinal`, `round_trip_stability`, `round_trip_q`, `round_trip_gouy`, `rayleigh_range_m2`, `divergence_half_angle_m2`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `achromat_powers`, `matrix_power`, `system_seidel`

These functions have no MATLAB or Octave wrapper in this version.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `result = ricemath.paraxial.abbe_number(index_d, index_f, index_c)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | Real full double/single array | none | index at the yellow d line. | Finite and > 0 |
| `index_f` | Real full double/single array | none | index at the blue F line. | Finite and > 0 |
| `index_c` | Real full double/single array | none | index at the red C line. | Finite and > 0; different from index_f |

**Result:** A `double` or `single` array, with the broadcast size. Unit: none. The Abbe number. A high number means little colour spread.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.abbe_number(1.517, 1.522, 1.514);
fprintf('%.12g\n', result);
```

```text
64.625
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `result = ricemath.paraxial.axial_colour(focal_length, abbe)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | Real full double/single array | length | focal length, in your length unit. | Finite and not 0 |
| `abbe` | Real full double/single array | none | Abbe number of the glass. | Finite and not 0 |

**Result:** A `double` or `single` array, with the broadcast size. Unit: length. The focus shift, in your length unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.axial_colour(0.1, 60);
fprintf('%.12g\n', result);
```

```text
0.00166666666667
```

**Method:** The focal length divided by the Abbe number.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `result = ricemath.paraxial.beam_radius(waist_radius, rayleigh_range, z)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | Real full double/single array | length | radius at the waist, in your length unit. | Finite and > 0 |
| `rayleigh_range` | Real full double/single array | length | the Rayleigh range, in the same unit. | Finite and > 0 |
| `z` | Real full double/single array | length | distance from the waist, in the same unit. Positive is after the waist. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: length. The beam radius at `z`, in your length unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.beam_radius(0.001, 3.14, 1);
fprintf('%.12g\n', result);
```

```text
0.00104948749057
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `result = ricemath.paraxial.best_form_shape(lens_index, position)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | Real full double/single array | none | index of the glass. | Finite and > 1 |
| `position` | Real full double/single array | none | Position factor `(u+u_out)/(u-u_out)` from the marginal ray slopes before and after the lens. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: none. The shape factor of the best lens.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.best_form_shape(1.5, -1);
fprintf('%.12g\n', result);
```

```text
0.714285714286
```

**Method:** The shape that sets the spherical sum to its smallest value.

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `result = ricemath.paraxial.cardinal_points(m, index_in, index_out)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the system matrix. | All fields finite |
| `index_in` | Real full double/single array | none | index in front of the system. | Finite and > 0 |
| `index_out` | Real full double/single array | none | index behind the system. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `power` | 1/length | Optical power of the system |
| `front_focal_point` | length | Front focal coordinate from the input plane |
| `back_focal_point` | length | Back focal coordinate from the output plane |
| `front_principal_point` | length | Front principal coordinate from the input plane |
| `back_principal_point` | length | Back principal coordinate from the output plane |
| `front_nodal_point` | length | Front nodal coordinate from the input plane |
| `back_nodal_point` | length | Back nodal coordinate from the output plane |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The system has zero power. Use a system with nonzero power to get finite points. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.cardinal_points(ricemath.paraxial.thin_lens(0.1), 1, 1);
fprintf('%.12g %.12g %.12g %.12g %.12g %.12g %.12g\n', result.power, result.front_focal_point, result.back_focal_point, result.front_principal_point, result.back_principal_point, result.front_nodal_point, result.back_nodal_point);
```

```text
10 -0.1 0.1 -0 -0 -0 -0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `result = ricemath.paraxial.cavity_waist(length, curvature_1, curvature_2, wavelength)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | Real full double/single array | length | distance between the mirrors, in your length unit. | Finite and > 0 |
| `curvature_1` | Real full double/single array | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite |
| `curvature_2` | Real full double/single array | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite |
| `wavelength` | Real full double/single array | length | wavelength in the cavity, in the same length unit. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `radius` | length | Beam waist radius |
| `position` | length | Waist distance from mirror 1 |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The cavity has no steady beam. Use `0 < g1*g2 < 1`, or the symmetric confocal case `g1 = g2 = 0`. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.cavity_waist(1, 1, 1, 1e-6);
fprintf('%.12g %.12g\n', result.radius, result.position);
```

```text
0.000398942280401 0.5
```

**Method:** The waist comes from the g numbers of the two mirrors.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `result = ricemath.paraxial.compose(second, first)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the matrix of the part that light meets second. | All fields finite |
| `first` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the matrix of the part that light meets first. | All fields finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.compose(ricemath.paraxial.thin_lens(0.1), ...
    struct('a', 1, 'b', 0.2, 'c', 0, 'd', 1));
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0.2 -10 -1
```

**Method:** The two matrices are multiplied, with `second` on the left.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `result = ricemath.paraxial.curved_interface(curvature, index_before, index_after)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | Real full double/single array | 1/length | one divided by the radius, in 1 per your length unit. 0 is flat. | Finite |
| `index_before` | Real full double/single array | none | refractive index in front of the surface, above 0. | Finite and > 0 |
| `index_after` | Real full double/single array | none | refractive index behind the surface, above 0. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.curved_interface(10, 1, 1.5);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0 -3.33333333333 0.666666666667
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `result = ricemath.paraxial.curved_mirror(curvature)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | Real full double/single array | 1/length | one divided by the mirror radius, in 1 per your length unit. 0 is a flat mirror. | Finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.curved_mirror(1);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0 -2 1
```

**Method:** The slope changes by minus two times the curvature times the height.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `result = ricemath.paraxial.determinant(m)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | a matrix with finite elements. | All fields finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: none. One number.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.determinant(struct('a', 1, 'b', 0.2, 'c', 0, 'd', 1));
fprintf('%.12g\n', result);
```

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `result = ricemath.paraxial.divergence_half_angle(waist_radius, wavelength, index)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | Real full double/single array | length | radius of the waist, in your length unit. | Finite and > 0 |
| `wavelength` | Real full double/single array | length | vacuum wavelength, in the same unit. | Finite and > 0 |
| `index` | Real full double/single array | none | refractive index. | Finite and > 0 |

**Result:** A `double` or `single` array, with the broadcast size. Unit: radian. The half angle, in radians.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.divergence_half_angle(0.001, 1e-6, 1);
fprintf('%.12g\n', result);
```

```text
0.000318309886184
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `result = ricemath.paraxial.g_parameter(length, curvature)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | Real full double/single array | length | distance between the mirrors, in your length unit. | Finite and > 0 |
| `curvature` | Real full double/single array | 1/length | mirror curvature, in 1 per your length unit. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: none. The g number.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.g_parameter(1, 0.5);
fprintf('%.12g\n', result);
```

```text
0.5
```

**Method:** One minus the length times the curvature.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `result = ricemath.paraxial.gouy_phase(rayleigh_range, z)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | Real full double/single array | length | the Rayleigh range, in your length unit. | Finite and > 0 |
| `z` | Real full double/single array | length | distance from the waist, in the same unit. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: radian. The phase, in radians.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.gouy_phase(3.14, 1);
fprintf('%.12g\n', result);
```

```text
0.308315662195
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `result = ricemath.paraxial.gouy_phase_one_pass(length, curvature_1, curvature_2)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | Real full double/single array | length | distance between the mirrors, in your length unit. | Finite and > 0 |
| `curvature_1` | Real full double/single array | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite |
| `curvature_2` | Real full double/single array | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: radian. The phase, in radians.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The cavity has no steady beam. Use `0 < g1*g2 < 1`, or the symmetric confocal case `g1 = g2 = 0`. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.gouy_phase_one_pass(1, 0.5, 0.5);
fprintf('%.12g\n', result);
```

```text
1.0471975512
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `result = ricemath.paraxial.grin_medium(length, gradient)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | Real full double/single array | length | length of the rod, in your length unit. | Finite; negative is allowed |
| `gradient` | Real full double/single array | 1/length | Strength of the index change, in 1 per your length unit. Zero gives free propagation. | Finite and >= 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.grin_medium(0.01, 20);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
0.980066577841 0.00993346653975 -3.9733866159 0.980066577841
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `result = ricemath.paraxial.mirror_spot_radii(length, curvature_1, curvature_2, wavelength)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | Real full double/single array | length | distance between the mirrors, in your length unit. | Finite and > 0 |
| `curvature_1` | Real full double/single array | 1/length | curvature of the first mirror, in 1 per your length unit. | Finite |
| `curvature_2` | Real full double/single array | 1/length | curvature of the second mirror, in 1 per your length unit. | Finite |
| `wavelength` | Real full double/single array | length | wavelength in the cavity, in the same length unit. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `out_mirror_1` | length | Beam radius at mirror 1 |
| `out_mirror_2` | length | Beam radius at mirror 2 |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The cavity has no steady beam. Use `0 < g1*g2 < 1`, or the symmetric confocal case `g1 = g2 = 0`. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.mirror_spot_radii(1, 1, 1, 1e-6);
fprintf('%.12g %.12g\n', result.out_mirror_1, result.out_mirror_2);
```

```text
0.000564189583548 0.000564189583548
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `result = ricemath.paraxial.partial_dispersion(index_short, index_long, index_f, index_c)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | Real full double/single array | none | index at the shorter wavelength. | Finite and > 0 |
| `index_long` | Real full double/single array | none | index at the longer wavelength. | Finite and > 0 |
| `index_f` | Real full double/single array | none | index at the F line. | Finite and > 0 |
| `index_c` | Real full double/single array | none | index at the C line. | Finite and > 0; different from index_f |

**Result:** A `double` or `single` array, with the broadcast size. Unit: none. The partial dispersion, a number without a unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.partial_dispersion(1.525, 1.518, 1.522, 1.514);
fprintf('%.12g\n', result);
```

```text
0.875
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `result = ricemath.paraxial.propagation(distance)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | Real full double/single array | length | length of the gap, in your length unit. A negative number moves the ray backward. | Finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.propagation(0.2);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0.2 0 1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `result = ricemath.paraxial.rayleigh_range(waist_radius, wavelength, index)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | Real full double/single array | length | radius of the waist, in your length unit. | Finite and > 0 |
| `wavelength` | Real full double/single array | length | vacuum wavelength, in the same unit. | Finite and > 0 |
| `index` | Real full double/single array | none | refractive index of the medium. | Finite and > 0 |

**Result:** A `double` or `single` array, with the broadcast size. Unit: length. The Rayleigh range, in your length unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.rayleigh_range(0.001, 1e-6, 1);
fprintf('%.12g\n', result);
```

```text
3.14159265359
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `result = ricemath.paraxial.real_refract(curvature, index_before, index_after, ray)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | Real full double/single array | 1/length | one divided by the radius, in 1 per your length unit. | Finite |
| `index_before` | Real full double/single array | none | index before the surface, above 0. | Finite and > 0 |
| `index_after` | Real full double/single array | none | index after the surface, above 0. | Finite and > 0 |
| `ray` | Scalar struct: `height, slope`; array fields | height: length; slope: radian (exact rays: tangent, no unit) | the height and the tangent of the slope angle. | All fields finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `height` | length | Height above the optical axis |
| `slope` | none | Tangent of the ray angle |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The ray misses the sphere, meets the wrong branch, has total internal reflection, or leaves in a direction that is not forward. Change the ray, surface or indices. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.real_refract(10, 1, 1.5, struct('height', 0.002, 'slope', 0.01));
fprintf('%.12g %.12g\n', result.height, result.slope);
```

```text
0.00200020012007 -3.00112558158e-06
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `result = ricemath.paraxial.real_transfer(distance, ray)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | Real full double/single array | length | length of the gap, in your length unit. | Finite |
| `ray` | Scalar struct: `height, slope`; array fields | height: length; slope: radian (exact rays: tangent, no unit) | the height and the tangent of the slope angle. | All fields finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `height` | length | Height above the optical axis |
| `slope` | none | Tangent of the ray angle |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.real_transfer(0.2, struct('height', 0.002, 'slope', 0.01));
fprintf('%.12g %.12g\n', result.height, result.slope);
```

```text
0.004 0.01
```

**Method:** The height grows by the tangent of the slope times the distance.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `result = ricemath.paraxial.secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | Real full double/single array | length | focal length of the pair, in your length unit. | Finite and not 0 |
| `partial_1` | Real full double/single array | none | partial dispersion of the first glass. | Finite |
| `abbe_1` | Real full double/single array | none | Abbe number of the first glass. | Finite and not 0 |
| `partial_2` | Real full double/single array | none | partial dispersion of the second glass. | Finite |
| `abbe_2` | Real full double/single array | none | Abbe number of the second glass. | Finite and not 0; different from abbe_1 |

**Result:** A `double` or `single` array, with the broadcast size. Unit: length. The focus shift that stays, in your length unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.secondary_spectrum(0.1, 0.55, 60, 0.53, 30);
fprintf('%.12g\n', result);
```

```text
6.66666666667e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `result = ricemath.paraxial.stop_shift_seidel(sums, e)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | Scalar struct: `spherical, coma, astigmatism, petzval, distortion`; array fields | length | the five Seidel sums for the first stop place. | All fields finite |
| `e` | Real full double/single array | none | the stop shift, a number without a unit. | Finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `spherical` | length | Spherical aberration sum |
| `coma` | length | Coma sum |
| `astigmatism` | length | Astigmatism sum |
| `petzval` | length | Field curvature sum |
| `distortion` | length | Distortion sum |

**Errors:**

- `ricemath:paraxial:invalid_input`: `e` is not finite, an input has the wrong class, or a struct field is missing. Correct that input. Nonfinite input sums give `no_value`.
- `ricemath:paraxial:no_value`: An input sum is not finite. Replace all input sums with finite values. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.stop_shift_seidel(struct('spherical', 1e-6, 'coma', 2e-7, ...
    'astigmatism', 3e-8, 'petzval', 4e-8, 'distortion', 5e-9), 0.2);
fprintf('%.12g %.12g %.12g %.12g %.12g\n', result.spherical, result.coma, result.astigmatism, result.petzval, result.distortion);
```

```text
1e-06 4e-07 1.5e-07 4e-08 6.3e-08
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `result = ricemath.paraxial.surface_seidel(curvature, index_before, index_after, marginal, chief)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | Real full double/single array | 1/length | curvature of the surface, in 1 per your length unit. | Finite |
| `index_before` | Real full double/single array | none | index before the surface, above 0. | Finite and > 0 |
| `index_after` | Real full double/single array | none | index after the surface, above 0. | Finite and > 0 |
| `marginal` | Scalar struct: `height, slope`; array fields | height: length; slope: radian (exact rays: tangent, no unit) | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. | All fields finite |
| `chief` | Scalar struct: `height, slope`; array fields | height: length; slope: radian (exact rays: tangent, no unit) | the chief ray (a ray through the centre of the opening), as height and slope. | All fields finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `spherical` | length | Spherical aberration sum |
| `coma` | length | Coma sum |
| `astigmatism` | length | Astigmatism sum |
| `petzval` | length | Field curvature sum |
| `distortion` | length | Distortion sum |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.surface_seidel(10, 1, 1.5, ...
    struct('height', 0.002, 'slope', 0.01), ...
    struct('height', 0.001, 'slope', -0.02));
fprintf('%.12g %.12g %.12g %.12g %.12g\n', result.spherical, result.coma, result.astigmatism, result.petzval, result.distortion);
```

```text
1.8e-08 -6e-09 2e-09 8.33333333333e-09 -3.44444444444e-09
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `result = ricemath.paraxial.system_matrix(elements)`

**Inputs:** Use a scalar struct with full real `double` or `single` vectors of the same length.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | Scalar struct: `a, b, c, d`; equal-length vectors | a,d: none; b: length; c: 1/length | a list of matrices in the order that the light meets them. Each element is finite. | Finite; 0 to 64 matrices; empty gives identity |

**Result:** One scalar struct. Each field is a `double` or `single` scalar (1-by-1).

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.system_matrix(struct('a', [1, 1], 'b', [0.2, 0], 'c', [0, -10], 'd', [1, 1]));
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0.2 -10 -1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `result = ricemath.paraxial.thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | Real full double/single array | 1/length | curvature of the first face, in 1 per your length unit. | Finite |
| `curvature_2` | Real full double/single array | 1/length | curvature of the second face, in 1 per your length unit. | Finite |
| `thickness` | Real full double/single array | length | thickness on the axis, in your length unit. | Finite and >= 0 |
| `lens_index` | Real full double/single array | none | index of the glass, above 0. | Finite and > 0 |
| `medium_index` | Real full double/single array | none | index around the lens, above 0. | Finite and > 0 |

**Result:** A `double` or `single` array, with the broadcast size. Unit: length. The focal length, in your length unit.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The lens has zero power. Change the lens to get a finite focal length. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.thick_lens_focal_length(10, -10, 0.005, 1.5, 1);
fprintf('%.12g\n', result);
```

```text
0.100840336134
```

**Method:** The lensmaker formula gives the effective focal length as minus one divided by matrix element C.

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `result = ricemath.paraxial.thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | Real full double/single array | 1/length | curvature of the first face, in 1 per your length unit. | Finite |
| `curvature_2` | Real full double/single array | 1/length | curvature of the second face, in 1 per your length unit. | Finite |
| `thickness` | Real full double/single array | length | thickness on the axis, in your length unit. | Finite and >= 0 |
| `lens_index` | Real full double/single array | none | index of the glass, above 0. | Finite and > 0 |
| `medium_index` | Real full double/single array | none | index around the lens, above 0. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.thick_lens_matrix(10, -10, 0.005, 1.5, 1);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
0.983333333333 0.00333333333333 -9.91666666667 0.983333333333
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `result = ricemath.paraxial.thin_lens(focal_length)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | Real full double/single array | length | focal length, in your length unit. A negative number is a diverging lens. | Finite and not 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height from input height |
| `b` | length | Height from input slope |
| `c` | 1/length | Slope from input height |
| `d` | none | Slope from input slope |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.thin_lens(0.1);
fprintf('%.12g %.12g %.12g %.12g\n', result.a, result.b, result.c, result.d);
```

```text
1 0 -10 1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `result = ricemath.paraxial.thin_lens_image(focal_length, object_distance)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | Real full double/single array | length | focal length, in your length unit. | Finite and not 0 |
| `object_distance` | Real full double/single array | length | distance from the object to the lens, in the same unit. | Finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `distance` | length | Image distance behind the lens |
| `magnification` | none | Image size divided by object size; negative means inverted |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The object is in the focal plane. Move the object away from `object_distance = focal_length`. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.thin_lens_image(0.1, 0.3);
fprintf('%.12g %.12g\n', result.distance, result.magnification);
```

```text
0.15 -0.5
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `result = ricemath.paraxial.thin_lens_seidel(power, lens_index, shape, position, height, lagrange)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | Real full double/single array | 1/length | power of the lens, in 1 per your length unit. | Finite and not 0 |
| `lens_index` | Real full double/single array | none | index of the glass. | Finite and > 1 |
| `shape` | Real full double/single array | none | Shape factor `(c1+c2)/(c1-c2)` for the two lens curvatures. | Finite |
| `position` | Real full double/single array | none | Position factor `(u+u_out)/(u-u_out)` from the marginal ray slopes before and after the lens. | Finite |
| `height` | Real full double/single array | length | marginal ray height at the lens, in your length unit. | Finite |
| `lagrange` | Real full double/single array | length | Ray invariant `n*(h*u_chief - h_chief*u)`, from marginal and chief ray heights and slopes. | Finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `spherical` | length | Spherical aberration sum |
| `coma` | length | Coma sum |
| `astigmatism` | length | Astigmatism sum |
| `petzval` | length | Field curvature sum |
| `distortion` | length | Distortion sum |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.thin_lens_seidel(10, 1.5, 0, -1, 0.002, 1e-5);
fprintf('%.12g %.12g %.12g %.12g %.12g\n', result.spherical, result.coma, result.astigmatism, result.petzval, result.distortion);
```

```text
5.33333333333e-08 -5.33333333333e-09 1e-09 6.66666666667e-10 0
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `result = ricemath.paraxial.trace_ray(m, ray)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the system matrix, with finite elements. | All fields finite |
| `ray` | Scalar struct: `height, slope`; array fields | height: length; slope: radian (exact rays: tangent, no unit) | the start height, in your length unit, and the start slope, in radians. | All fields finite |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `height` | length | Height above the optical axis |
| `slope` | radian | Ray angle for small-angle rays; tangent of the angle for exact rays |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.trace_ray(struct('a', 1, 'b', 0.2, 'c', 0, 'd', 1), struct('height', 0.002, 'slope', 0.01));
fprintf('%.12g %.12g\n', result.height, result.slope);
```

```text
0.004 0.01
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `result = ricemath.paraxial.transform_q(m, q)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the system matrix. | All fields finite |
| `q` | Scalar struct: `re, im`; array fields | length | Beam before the system; q = z + i*zR. | All fields finite; im > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `re` | length | Real part of q; plane position relative to the waist |
| `im` | length | Imaginary part of q; Rayleigh range |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The q-law denominator `C*q + D` is zero. Use a matrix and beam with a finite transform. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.transform_q(struct('a', 1, 'b', 0.2, 'c', 0, 'd', 1), struct('re', 0, 'im', 3.14));
fprintf('%.12g %.12g\n', result.re, result.im);
```

```text
0.2 3.14
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### version

**In plain words:** Gives the version of the linked library. Use it to check which library you loaded.

**Call:** `text = ricemath.paraxial.version()`

**Inputs:** None.

**Result:** A character row vector with the linked library version; no unit.

**Errors:** No optical input errors. A missing MEX file gives a host load error; build it and add its directory to the path.

**Example:**

```matlab
fprintf('%s\n', ricemath.paraxial.version());
```

```text
0.1.1
```

**Method:** Reads the version string from the linked C library.

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `result = ricemath.paraxial.waist_after_system(m, waist, wavelength, index_in, index_out)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Scalar struct: `a, b, c, d`; array fields | a,d: none; b: length; c: 1/length | the system matrix. | All fields finite |
| `waist` | Scalar struct: `radius, position`; array fields | length | the waist before the system: its radius and its position. | All fields finite; radius > 0 |
| `wavelength` | Real full double/single array | length | vacuum wavelength, in your length unit. | Finite and > 0 |
| `index_in` | Real full double/single array | none | index before the system, above 0. | Finite and > 0 |
| `index_out` | Real full double/single array | none | index after the system, above 0. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `radius` | length | Beam waist radius |
| `position` | length | Waist coordinate relative to the reference plane |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: The q-law denominator is zero or its output imaginary part is not positive. Correct the system matrix and beam. A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.waist_after_system(struct('a', 1, 'b', 0.2, 'c', 0, 'd', 1), struct('radius', 0.001, 'position', 0), 1e-6, 1, 1);
fprintf('%.12g %.12g\n', result.radius, result.position);
```

```text
0.001 -0.2
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `result = ricemath.paraxial.waist_from_beam(beam_radius, curvature, wavelength, index)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | Real full double/single array | length | radius at the measured place, in your length unit. | Finite and > 0 |
| `curvature` | Real full double/single array | 1/length | wave front curvature there, in 1 per your length unit. | Finite |
| `wavelength` | Real full double/single array | length | vacuum wavelength, in the same unit. | Finite and > 0 |
| `index` | Real full double/single array | none | refractive index. | Finite and > 0 |

**Result:** One scalar struct. Each field is a `double` or `single` array with the broadcast size.

| Field | Unit | Meaning |
|---|---|---|
| `radius` | length | Beam waist radius |
| `position` | length | Waist coordinate relative to the reference plane |

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:** Fields print in the result table order. Lengths are in metres.

```matlab
result = ricemath.paraxial.waist_from_beam(0.001, 0.1, 1e-6, 1);
fprintf('%.12g %.12g\n', result.radius, result.position);
```

```text
0.000954028216378 -0.898301623537
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `result = ricemath.paraxial.wavefront_curvature(rayleigh_range, z)`

**Inputs:** Use full real `double` or `single` arrays with compatible broadcast sizes.
Any argument or field of class `single` selects single precision for the whole call.

| Name | Type and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | Real full double/single array | length | the Rayleigh range, in your length unit. | Finite and > 0 |
| `z` | Real full double/single array | length | distance from the waist, in the same unit. | Finite |

**Result:** A `double` or `single` array, with the broadcast size. Unit: 1/length. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:**

- `ricemath:paraxial:invalid_input`: an input breaks a limit in the table, has the wrong class, or has missing struct fields. Correct that input.
- `ricemath:paraxial:no_value`: A calculated value can also be outside the finite range of the selected class. Use double precision or change the physical inputs.
- Incompatible array sizes give a MATLAB or Octave dimension error. Make each dimension agree or have size 1.
- Gateway failures use `ricemath:paraxial:null_pointer`, `ricemath:paraxial:panic` or `ricemath:paraxial:unknown_error`. Rebuild matching binding and library versions; report a repeated failure.

Use two outputs, `[result, err]`, to inspect a C error without an exception. Wrapper checks still throw.

**Example:**

```matlab
result = ricemath.paraxial.wavefront_curvature(3.14, 1);
fprintf('%.12g\n', result);
```

```text
0.092084422999
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

## Errors

One output throws an exception on a C failure. Catch it with `try` and `catch`, as in Quick start.
Two outputs return `result = []` and an error struct on a C failure.
On success, the second output is `[]`.
A failed array element rejects the whole call. You get no partial array result.
Wrapper checks for argument count, class, shape and struct fields still throw with two outputs.
Dimension errors come from the host, so their identifiers differ between MATLAB and Octave.
The optical error identifiers are the same in both hosts.

| Identifier | Meaning and action |
|---|---|
| `ricemath:paraxial:invalid_input` | An input is outside its limits. Correct the named field or the wrapper argument. |
| `ricemath:paraxial:no_value` | No finite result exists for this input and class. Check the system or use double precision. |
| `ricemath:paraxial:null_pointer` | A native pointer is missing. Rebuild matching components and report the failure. |
| `ricemath:paraxial:panic` | The native library could not complete the call. Report the input and version. |
| `ricemath:paraxial:unknown_error` | The native status is unknown. Rebuild matching versions and report the failure. |

The two-output error struct contains these fields:

| Field | Type | Meaning |
|---|---|---|
| `status`, `code` | double scalar | Encoded C status; both hold the same value. |
| `kind_name`, `message` | character vector | Error kind and explanation. |
| `set` | double scalar | Bits that mark the optional details present. |
| `position` | double scalar or empty | Zero-based C argument position, when present. |
| `field`, `reason` | character vector | Core input name and cause. |
| `expected`, `found`, `index` | uint64 scalar, optional | Detail counts or index; present only when marked in `set`. |
| `expected_value`, `found_value` | double scalar, optional | Numeric detail; present only when marked in `set`. |

`system_matrix` reports `expected = 64` and the actual `found` length when its list is too long.
Error details belong to each call. There is no shared last-error state.

## Number types

`double` uses 64 bits; `single` uses 32 bits and has less precision and range.
Any single input or struct field selects single precision for the entire call.
All numeric result fields have that class. Otherwise they are double.
Integer arrays, sparse arrays and MATLAB complex arrays are not accepted.
Pass a q parameter as `struct('re', ..., 'im', ...)` with `im > 0`.
An empty broadcast input gives an empty result of the same broadcast size.
The `system_matrix` result has scalar fields. Empty field vectors give the identity matrix.
`version` returns a character row vector and takes only one output.

The same call can process many input values, or use single precision:

```matlab
result = ricemath.paraxial.g_parameter(single([1; 2]), [0, 0.25, 0.5]);
fprintf('%s %d-by-%d\n', class(result), size(result, 1), size(result, 2));
fprintf('%.12g %.12g %.12g\n', result.');
```

```text
single 2-by-3
1 0.75 0.5
1 0.5 0
```

## Accuracy

Results preserve the Rust core's double and single bits through the C gateway, including signed zero.
The comparison uses reference calculations with mpmath at 60 decimal digits.
Separate calculations and a NumPy double calculation give further checks.
The MATLAB and Octave replay compares reference bounds and native Rust bits in both precisions.
The largest error in the core validation report is 0.927 of its allowed bound for double precision
(`thin_lens_image`), and 0.770 for single precision (`waist_after_system`).
A value of 1 would reach the bound. These are scaled error ratios, not percentages of the result.
The bound includes the sensitivity of the result to its inputs.
They do not promise a fixed relative error for every input or for all 35 optical functions.
See the [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json).
Use double precision near a singular case, such as an object close to the focal plane.
Small-angle optics can still have a physical error when ray angles are large.

## Release notes

### Unreleased

- Plain-language descriptions and checked examples for each MATLAB and Octave function.

### 0.1.1 (2026-12-12)

- MATLAB and Octave bindings build from this checkout. They are not in a package registry.

Read the [full changelog](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Report a problem on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).
Include the function, input values, host version and `ricemath.paraxial.version()` result.

## Technical notes

Run `tools/gate.sh` from the repository root. Its final line must be `GATE GREEN`. The MATLAB steps check the generated
files with `python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT (`mh_style`, `mh_lint`, `mh_metric --ci`, or
`--brief` where required), lint the C gateway with the available GCC, clang-tidy and cppcheck, build the MEX, and replay
generated fixtures against native Rust results in both precisions. No fixture is edited.

MATLAB lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>` on the smallest item. The example and package builder need none.

`run_tests()` runs every `matlab/tests/test_*.m`. `test_docs.m` checks example code, output (reporting differing lines),
and exported names. `test_pkg.m` builds, installs and loads with temporary prefixes and lists in an isolated process,
checks installed paths and double/single calls, then unloads, uninstalls and removes temporary files with `onCleanup`.


The namespace calls one statically linked C MEX gateway.
Only C functions in the generator's `--list` have wrappers.
C exports use `rm_paraxial_<name>` for double and add `_f32` for single.
`rm_paraxial_version` has no precision suffix.
Core transcendental operations use `libm`.
See the [C API](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md)
and [specifications](https://github.com/ricemath/ricemath-paraxial/blob/main/spec).

`build_pkg(out_dir, mex_file)` returns an absolute tarball path.
Choose an output directory outside the checkout.
It stages support files, the generated namespace, MEX binary, DESCRIPTION, INDEX from `--list`,
and both licences. It removes staging on return and writes nothing into the tree.
The package tests use temporary prefixes and lists.
MATLAB and its licence are unavailable to the gate; `checkcode` is an owner step (D54).
The MATLAB installation commands need a check on the target MATLAB host.
The Octave tests run all runnable documentation blocks after installation.
The installation blocks need the build and host setup described above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
