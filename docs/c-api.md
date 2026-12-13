# ricemath-paraxial, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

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

- **Optical power:** a measure of focusing strength, in inverse length.
- **Afocal:** describes a system with zero optical power.
- **Mode:** a beam pattern that a cavity can support.
- **Half trace:** half the sum of the diagonal matrix fields `a` and `d`.
- **Aperture stop:** the opening that limits the bundle of rays.
- **Confocal cavity:** two mirrors whose focal points meet at the same place.
- **Shape factor:** `(curvature_1 + curvature_2) / (curvature_1 - curvature_2)` for a thin lens.
- **Position factor:** `(u + u') / (u - u')`, where `u` and `u'` are the marginal ray slopes before and after a thin lens.
- **Lagrange invariant:** `n*(h*ubar - hbar*u)`. Here `h, u` describe the marginal ray and `hbar, ubar` describe the chief ray.

## Install

The C library is supplied in this repository. It has no package registry release.
Build from a checkout with Rust 1.85 or later and a C99 compiler.
The header also works in C++ (C++11 or later).
The host commands below use Linux.
The library also builds for Windows and macOS with their native link settings.
The repository checks Linux, Windows through Wine, and the ARM target below.

From the repository root, build the static and shared host libraries:

```sh
cargo build --release -p ricemath-paraxial-capi
```

A build without `std` does not need the Rust standard library.
For that static library, first install the Rust target:

```sh
rustup target add thumbv7em-none-eabihf
cargo rustc --release -p ricemath-paraxial-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The archive is `target/thumbv7em-none-eabihf/release/libricemath_paraxial_capi.a`;
link it using the microcontroller application's linker configuration.

On Linux, include `ricemath_paraxial.h` in `prog.c` and link the host static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_paraxial_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

Include the header in each C file that calls the library:

```c
#include "ricemath_paraxial.h"
```

## Quick start

Save either program as `prog.c`.
Use the static or shared link command in [Install](#install).
This program finds the image of an object 0.2 metres before a 0.1 metre lens.

```c program
#include <stdio.h>
#include "ricemath_paraxial.h"

int main(void) {
    rm_paraxial_image image;
    int32_t code = rm_paraxial_thin_lens_image(0.1, 0.2, &image, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("distance: %.6f m; magnification: %.6f\n",
           image.distance, image.magnification);
    return 0;
}
```

```text
distance: 0.200000 m; magnification: -1.000000
```

This program gives a lens a zero focal length.
It reads the status and the caller-owned error detail.

```c program
#include <stdio.h>
#include <inttypes.h>
#include "ricemath_paraxial.h"

int main(void) {
    rm_paraxial_ray_matrix matrix;
    rm_paraxial_error_detail detail;
    int32_t code = rm_paraxial_thin_lens(0.0, &matrix, &detail);
    if (code == RM_PARAXIAL_OK) return 1;
    printf("kind: %s; argument: %" PRId32 "; field: %s; reason: %s\n",
           rm_paraxial_error_kind_name(code), (code >> 8) - 1,
           detail.field, detail.reason);
    return 0;
}
```

```text
kind: invalid_input; argument: 0; field: focal_length; reason: must not be 0
```

## Functions

A name below links to its call, inputs, result and examples.
The C prefix is `rm_paraxial_`. Each calculation also has an `_f32` version.
The three helpers are [`error_kind`](#error_kind), [`error_kind_name`](#error_kind_name), and [`version`](#version).

| Module | Function | Inputs in order | Result |
|---|---|---|---|
| gaussian | [`rayleigh_range_m2`](#rayleigh_range_m2) | `waist_radius`, `wavelength`, `index`, `m2` | scalar |
| gaussian | [`divergence_half_angle_m2`](#divergence_half_angle_m2) | `waist_radius`, `wavelength`, `index`, `m2` | scalar (radians) |
| gaussian | [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) | `rayleigh_range`, `z`, `m`: uint32_t, `n`: uint32_t | scalar (radians) |
| gaussian | [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) | `rayleigh_range`, `z`, `p`: uint32_t, `l`: int32_t | scalar (radians) |
| lens | [`achromat_powers`](#achromat_powers) | `power`, `abbe_1`, `abbe_2` | scalars `out_power_1`, `out_power_2` (inverse length) |
| matrix | [`matrix_power`](#matrix_power) | `m`: ray_matrix, `n`: uint32_t | `ray_matrix` |
| seidel | [`system_seidel`](#system_seidel) | `curvatures`, `curvatures_len`, `indices`, `indices_len`, `gaps`, `gaps_len`, `marginal`: ray, `chief`: ray | `seidel_sums` |
| beam | [`mode_overlap`](#mode_overlap) | `q1`: complex, `q2`: complex | scalar (power coupling) |
| beam | [`mode_matching_distances`](#mode_matching_distances) | `waist_in`, `waist_out`, `focal_length`, `wavelength`, `index` | scalars `out_distance_in` (waist to lens), `out_distance_out` (lens to waist) |
| cardinal | [`system_image`](#system_image) | `m`: ray_matrix, `object_distance` | `image` |
| cardinal | [`matrix_from_cardinal`](#matrix_from_cardinal) | `power`, `front_principal_point`, `back_principal_point`, `index_in`, `index_out` | `ray_matrix` |
| cavity | [`round_trip_stability`](#round_trip_stability) | `m`: ray_matrix | scalar (stable half trace; determinant one required) |
| cavity | [`round_trip_q`](#round_trip_q) | `m`: ray_matrix | `complex` (determinant one required) |
| cavity | [`round_trip_gouy`](#round_trip_gouy) | `m`: ray_matrix | scalar (radians; determinant one required) |
| matrix | [`propagation`](#propagation) | `distance` | `ray_matrix` |
| matrix | [`thin_lens`](#thin_lens) | `focal_length` | `ray_matrix` |
| matrix | [`curved_mirror`](#curved_mirror) | `curvature` | `ray_matrix` |
| matrix | [`curved_interface`](#curved_interface) | `curvature`, `index_before`, `index_after` | `ray_matrix` |
| matrix | [`compose`](#compose) | `second`: ray_matrix, `first`: ray_matrix | `ray_matrix` (second times first) |
| matrix | [`system_matrix`](#system_matrix) | `elements`: const ray_matrix pointer, `elements_len`: size_t | `ray_matrix` |
| matrix | [`trace_ray`](#trace_ray) | `m`: ray_matrix, `ray`: ray | `ray` |
| matrix | [`determinant`](#determinant) | `m`: ray_matrix | scalar |
| gaussian | [`rayleigh_range`](#rayleigh_range) | `waist_radius`, `wavelength`, `index` | scalar |
| gaussian | [`beam_radius`](#beam_radius) | `waist_radius`, `rayleigh_range`, `z` | scalar |
| gaussian | [`wavefront_curvature`](#wavefront_curvature) | `rayleigh_range`, `z` | scalar (inverse length) |
| gaussian | [`gouy_phase`](#gouy_phase) | `rayleigh_range`, `z` | scalar (radians) |
| gaussian | [`divergence_half_angle`](#divergence_half_angle) | `waist_radius`, `wavelength`, `index` | scalar (radians) |
| gaussian | [`waist_from_beam`](#waist_from_beam) | `beam_radius`, `curvature`, `wavelength`, `index` | `waist` |
| beam | [`transform_q`](#transform_q) | `m`: ray_matrix, `q`: complex | `complex` |
| beam | [`waist_after_system`](#waist_after_system) | `m`: ray_matrix, `waist`: waist, `wavelength`, `index_in`, `index_out` | `waist` |
| cavity | [`g_parameter`](#g_parameter) | `length`, `curvature` | scalar |
| cavity | [`cavity_waist`](#cavity_waist) | `length`, `curvature_1`, `curvature_2`, `wavelength` | `waist` |
| cavity | [`mirror_spot_radii`](#mirror_spot_radii) | `length`, `curvature_1`, `curvature_2`, `wavelength` | scalars `out_mirror_1`, `out_mirror_2` |
| cavity | [`gouy_phase_one_pass`](#gouy_phase_one_pass) | `length`, `curvature_1`, `curvature_2` | scalar (radians) |
| lens | [`thick_lens_matrix`](#thick_lens_matrix) | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | `ray_matrix` |
| lens | [`thick_lens_focal_length`](#thick_lens_focal_length) | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | scalar |
| lens | [`thin_lens_image`](#thin_lens_image) | `focal_length`, `object_distance` | `image` |
| cardinal | [`cardinal_points`](#cardinal_points) | `m`: ray_matrix, `index_in`, `index_out` | `cardinal_points_result` |
| seidel | [`surface_seidel`](#surface_seidel) | `curvature`, `index_before`, `index_after`, `marginal`: ray, `chief`: ray | `seidel_sums` |

| Additional functions | [`grin_medium`](#grin_medium) | See section | See section |
| Additional functions | [`real_refract`](#real_refract) | See section | See section |
| Additional functions | [`real_transfer`](#real_transfer) | See section | See section |
| Additional functions | [`abbe_number`](#abbe_number) | See section | See section |
| Additional functions | [`partial_dispersion`](#partial_dispersion) | See section | See section |
| Additional functions | [`axial_colour`](#axial_colour) | See section | See section |
| Additional functions | [`secondary_spectrum`](#secondary_spectrum) | See section | See section |
| Additional functions | [`stop_shift_seidel`](#stop_shift_seidel) | See section | See section |
| Additional functions | [`thin_lens_seidel`](#thin_lens_seidel) | See section | See section |
| Additional functions | [`best_form_shape`](#best_form_shape) | See section | See section |

### How to read the calls

All calculation functions return an `int32_t` status.
Zero means success. Read the output pointers only after success.
A NUL-terminated string ends with a zero byte.
`L` means your one length unit. `1/L` means inverse length. `1` means no unit.
The examples use metres and vacuum wavelengths.
All input and output memory belongs to the caller. The library keeps no pointer.
A `const` pointer is a readable input. An output pointer must be writable.
Every pointer is required except `detail`, which may be `NULL`.
A required pointer must be aligned and valid for its stated type and length.
Keep `detail` separate from all other arguments.
Use separate locations for two output values.
Every output pointer is non-null, aligned and writable for its listed type.
Struct fields and their units are repeated in each result table.
See [Errors](#errors) for the shared pointer and status rules.

Choose one length unit throughout, including vacuum wavelengths; angles are in
radians and indices are dimensionless. Light travels along increasing z. A ray's
slope is the slope in the medium, rather than the reduced slope n u, so the
matrix determinant across indices n1 to n2 is n1/n2. Curvature is 1/R, zero for a
flat surface, positive when a refracting surface's centre lies after it, and
positive for a concave mirror. Mirrors are unfolded.

Cavity functions use index 1. For another medium, give the vacuum wavelength divided by its index.

Each example below is a body for `int main(void)`.
Include `<stdio.h>` and `"ricemath_paraxial.h"`, then finish with `return 0;`.
The first call uses `double`. The second call uses `float`.
Their printed fields follow the order in the result table.
For the helper examples, also include `<inttypes.h>` to print `int32_t`.

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:**

```c
int32_t rm_paraxial_propagation(double distance, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_propagation_f32(float distance, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `double` | L | length of the gap, in your length unit. Any finite number. A negative number moves the ray backward. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_propagation(0.25, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_propagation_f32(0.25f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 1 0.25 0 1
f32: 1 0.25 0 1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:**

```c
int32_t rm_paraxial_thin_lens(double focal_length, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_thin_lens_f32(float focal_length, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` | L | focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens. | Finite; not 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The reciprocal focal length is too large. Use a larger magnitude focal length or `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_thin_lens(0.1, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_thin_lens_f32(0.1f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 1 0 -10 1
f32: 1 0 -10 1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:**

```c
int32_t rm_paraxial_curved_mirror(double curvature, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_curved_mirror_f32(float curvature, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` | 1/L | one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: Twice the curvature is too large. Use a smaller magnitude curvature or `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_curved_mirror(1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_curved_mirror_f32(1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 1 0 -2 1
f32: 1 0 -2 1
```

**Method:** The slope changes by minus two times the curvature times the height.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:**

```c
int32_t rm_paraxial_curved_interface(double curvature, double index_before, double index_after, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_curved_interface_f32(float curvature, float index_before, float index_after, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` | 1/L | one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. | Finite. |
| `index_before` | `double` | 1 | refractive index in front of the surface, above 0. | Finite; > 0. |
| `index_after` | `double` | 1 | refractive index behind the surface, above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: An index ratio or matrix element is not finite. Change the indices or curvature, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_curved_interface(1.0, 1.0, 1.5, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_curved_interface_f32(1.0f, 1.0f, 1.5f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 1 0 -0.333333333333 0.666666666667
f32: 1 0 -0.333333343 0.666666687
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:**

```c
int32_t rm_paraxial_compose(const rm_paraxial_ray_matrix *second, const rm_paraxial_ray_matrix *first, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_compose_f32(const rm_paraxial_ray_matrix_f32 *second, const rm_paraxial_ray_matrix_f32 *first, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of the part that light meets second. | Non-null; all fields finite. |
| `first` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of the part that light meets first. All elements are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A matrix product element is not finite. Change the scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix second = {1.0, 0.25, 0.0, 1.0};
    rm_paraxial_ray_matrix first = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_compose(&second, &first, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 second = {1.0, 0.25, 0.0, 1.0};
    rm_paraxial_ray_matrix_f32 first = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_compose_f32(&second, &first, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: -1.5 0.25 -10 1
f32: -1.5 0.25 -10 1
```

**Method:** The two matrices are multiplied, with `second` on the left.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:**

```c
int32_t rm_paraxial_trace_ray(const rm_paraxial_ray_matrix *m, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_trace_ray_f32(const rm_paraxial_ray_matrix_f32 *m, const rm_paraxial_ray_f32 *ray, rm_paraxial_ray_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the system matrix, with finite elements. | Non-null; all fields finite. |
| `ray` | `const rm_paraxial_ray *` | height: L; slope: 1 | the start height, in your length unit, and the start slope, in radians. Both are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray with the new height and slope. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->height` | `double` | L | height above the axis. |
| `out->slope` | `double` | 1 | slope in the medium. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A new height or slope is not finite. Change the ray or matrix scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray ray = {0.001, 0.01};
    rm_paraxial_ray out = {0};
    int32_t code = rm_paraxial_trace_ray(&m, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.height, out.slope);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray_f32 ray = {0.001, 0.01};
    rm_paraxial_ray_f32 out = {0};
    int32_t code = rm_paraxial_trace_ray_f32(&m, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.height, (double)out.slope);
}
```

```text
double: 0.001 0
f32: 0.00100000005 -9.31322575e-10
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:**

```c
int32_t rm_paraxial_determinant(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_determinant_f32(const rm_paraxial_ray_matrix_f32 *m, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | a matrix with finite elements. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** One number. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | One number. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The determinant is not finite. Change the matrix scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    double out = {0};
    int32_t code = rm_paraxial_determinant(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    float out = {0};
    int32_t code = rm_paraxial_determinant_f32(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 1
f32: 1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:**

```c
int32_t rm_paraxial_rayleigh_range(double waist_radius, double wavelength, double index, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_rayleigh_range_f32(float waist_radius, float wavelength, float index, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` | L | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index of the medium. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The Rayleigh range, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The Rayleigh range, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The Rayleigh range is not finite. Change the radius or wavelength scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_rayleigh_range(0.001, 632.8e-9, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_rayleigh_range_f32(0.001f, 632.8e-9f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 4.96459016054
f32: 4.96459103
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:**

```c
int32_t rm_paraxial_beam_radius(double waist_radius, double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_beam_radius_f32(float waist_radius, float rayleigh_range, float z, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` | L | radius at the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `rayleigh_range` | `double` | L | the Rayleigh range, in the same unit. Finite and above 0. | Finite; > 0. |
| `z` | `double` | L | distance from the waist, in the same unit. Finite. Positive is after the waist. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The beam radius at `z`, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The beam radius at `z`, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The computed beam radius is not finite. Change the distance or beam scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_beam_radius(0.001, 1.0, 0.5, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_beam_radius_f32(0.001f, 1.0f, 0.5f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.00111803398875
f32: 0.00111803401
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:**

```c
int32_t rm_paraxial_wavefront_curvature(double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_wavefront_curvature_f32(float rayleigh_range, float z, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` | L | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `double` | L | distance from the waist, in the same unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1/L | The curvature, in 1 per your length unit. It is 0 at the waist. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The curvature is too large for the number type. Change the beam scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_wavefront_curvature(1.0, 0.5, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_wavefront_curvature_f32(1.0f, 0.5f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.4
f32: 0.399999976
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:**

```c
int32_t rm_paraxial_gouy_phase(double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_gouy_phase_f32(float rayleigh_range, float z, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` | L | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `double` | L | distance from the waist, in the same unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The phase, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The phase, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_gouy_phase(1.0, 0.5, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_gouy_phase_f32(1.0f, 0.5f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.463647609001
f32: 0.463647604
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:**

```c
int32_t rm_paraxial_divergence_half_angle(double waist_radius, double wavelength, double index, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_divergence_half_angle_f32(float waist_radius, float wavelength, float index, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` | L | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The half angle, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The half angle, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The half angle is not finite. Change the radius or wavelength scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_divergence_half_angle(0.001, 632.8e-9, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_divergence_half_angle_f32(0.001f, 632.8e-9f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.000201426495977
f32: 0.000201426476
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:**

```c
int32_t rm_paraxial_waist_from_beam(double beam_radius, double curvature, double wavelength, double index, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_waist_from_beam_f32(float beam_radius, float curvature, float wavelength, float index, rm_paraxial_waist_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | `double` | L | radius at the measured place, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature` | `double` | 1/L | wave front curvature there, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A waist: its radius and its distance from the measured place. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_waist *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->radius` | `double` | L | radius of the waist. |
| `out->position` | `double` | L | waist position from the reference plane; negative before it. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A waist field is not finite. Change the beam scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_waist out = {0};
    int32_t code = rm_paraxial_waist_from_beam(0.001, 1.0, 632.8e-9, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.radius, out.position);
}
{
    rm_paraxial_waist_f32 out = {0};
    int32_t code = rm_paraxial_waist_from_beam_f32(0.001f, 1.0f, 632.8e-9f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.radius, (double)out.position);
}
```

```text
double: 0.000197460575231 -0.96100932123
f32: 0.000197460569 -0.961009324
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:**

```c
int32_t rm_paraxial_transform_q(const rm_paraxial_ray_matrix *m, const rm_paraxial_complex *q, rm_paraxial_complex *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_transform_q_f32(const rm_paraxial_ray_matrix_f32 *m, const rm_paraxial_complex_f32 *q, rm_paraxial_complex_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the system matrix. All elements are finite. | Non-null; all fields finite. |
| `q` | `const rm_paraxial_complex *` | L | the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam. | Non-null; finite parts; im > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The q parameter after the system. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_complex *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->re` | `double` | L | real part of q (plane position minus waist position). |
| `out->im` | `double` | L | imaginary part of q (Rayleigh range for a physical beam). |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: `C*q + D` is zero, or a result part is not finite. Change the matrix or input beam, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_complex q = {0.25, 1.0};
    rm_paraxial_complex out = {0};
    int32_t code = rm_paraxial_transform_q(&m, &q, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.re, out.im);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_complex_f32 q = {0.25, 1.0};
    rm_paraxial_complex_f32 out = {0};
    int32_t code = rm_paraxial_transform_q_f32(&m, &q, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.re, (double)out.im);
}
```

```text
double: -0.101466992665 0.00977995110024
f32: -0.101466991 0.0097799506
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:**

```c
int32_t rm_paraxial_waist_after_system(const rm_paraxial_ray_matrix *m, const rm_paraxial_waist *waist, double wavelength, double index_in, double index_out, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_waist_after_system_f32(const rm_paraxial_ray_matrix_f32 *m, const rm_paraxial_waist_f32 *waist, float wavelength, float index_in, float index_out, rm_paraxial_waist_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the system matrix. All elements are finite. | Non-null; all fields finite. |
| `waist` | `const rm_paraxial_waist *` | L | the waist before the system: its radius and its position. | Non-null; radius finite and > 0; position finite. |
| `wavelength` | `double` | L | vacuum wavelength, in your length unit. Finite and above 0. | Finite; > 0. |
| `index_in` | `double` | 1 | index before the system, above 0. | Finite; > 0. |
| `index_out` | `double` | 1 | index after the system, above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The new waist: its radius and its position. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_waist *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->radius` | `double` | L | radius of the waist. |
| `out->position` | `double` | L | waist position from the reference plane; negative before it. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The q transform fails, the new imaginary part is not positive, or a waist field is not finite. Use a matrix that preserves a physical beam and a representable scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_waist waist = {0.001, -0.25};
    rm_paraxial_waist out = {0};
    int32_t code = rm_paraxial_waist_after_system(&m, &waist, 632.8e-9, 1.0, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.radius, out.position);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_waist_f32 waist = {0.001, -0.25};
    rm_paraxial_waist_f32 out = {0};
    int32_t code = rm_paraxial_waist_after_system_f32(&m, &waist, 632.8e-9f, 1.0f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.radius, (double)out.position);
}
```

```text
double: 2.01334619339e-05 0.100060803443
f32: 2.01334587e-05 0.100060798
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:**

```c
int32_t rm_paraxial_g_parameter(double length, double curvature, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_g_parameter_f32(float length, float curvature, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | L | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature` | `double` | 1/L | mirror curvature, in 1 per your length unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The g number. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | The g number. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The g number is not finite. Change the length or curvature scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_g_parameter(0.5, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_g_parameter_f32(0.5f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.5
f32: 0.5
```

**Method:** One minus the length times the curvature.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:**

```c
int32_t rm_paraxial_cavity_waist(double length, double curvature_1, double curvature_2, double wavelength, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_cavity_waist_f32(float length, float curvature_1, float curvature_2, float wavelength, rm_paraxial_waist_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | L | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature_1` | `double` | 1/L | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `double` | 1/L | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `double` | L | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
The stability rule is `0 < g1*g2 < 1`. The exact symmetric confocal case `g1 = g2 = 0` is also accepted. Other boundary cases fail.

**Result:** A waist: its radius and its distance from the first mirror. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_waist *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->radius` | `double` | L | radius of the waist. |
| `out->position` | `double` | L | waist position from the reference plane; negative before it. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The cavity has no stable mode, or a waist field is not finite. Change the mirror curvatures or separation to meet the stability rule.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_waist out = {0};
    int32_t code = rm_paraxial_cavity_waist(0.5, 1.0, 1.0, 632.8e-9, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.radius, out.position);
}
{
    rm_paraxial_waist_f32 out = {0};
    int32_t code = rm_paraxial_cavity_waist_f32(0.5f, 1.0f, 1.0f, 632.8e-9f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.radius, (double)out.position);
}
```

```text
double: 0.000295330715056 0.25
f32: 0.000295330712 0.25
```

**Method:** The waist comes from the g numbers of the two mirrors.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:**

```c
int32_t rm_paraxial_gouy_phase_one_pass(double length, double curvature_1, double curvature_2, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_gouy_phase_one_pass_f32(float length, float curvature_1, float curvature_2, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | L | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature_1` | `double` | 1/L | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `double` | 1/L | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
The stability rule is `0 < g1*g2 < 1`. The exact symmetric confocal case `g1 = g2 = 0` is also accepted. Other boundary cases fail.

**Result:** The phase, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The phase, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The cavity has no stable mode. Change the mirror curvatures or separation to meet the stability rule.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_gouy_phase_one_pass(0.5, 1.0, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_gouy_phase_one_pass_f32(0.5f, 1.0f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 1.0471975512
f32: 1.04719758
```

**Method:** The two g numbers give the phase through a stable `atan2` form of the arc cosine.

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:**

```c
int32_t rm_paraxial_thick_lens_matrix(double curvature_1, double curvature_2, double thickness, double lens_index, double medium_index, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_thick_lens_matrix_f32(float curvature_1, float curvature_2, float thickness, float lens_index, float medium_index, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `double` | 1/L | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `double` | 1/L | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `double` | L | thickness on the axis, in your length unit. Finite. | Finite; >= 0. |
| `lens_index` | `double` | 1 | index of the glass, above 0. | Finite; > 0. |
| `medium_index` | `double` | 1 | index around the lens, above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Thickness must be at least zero.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A matrix field is not finite. Change the lens scale or indices, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_thick_lens_matrix(10.0, -10.0, 0.005, 1.5, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_thick_lens_matrix_f32(10.0f, -10.0f, 0.005f, 1.5f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 0.983333333333 0.00333333333333 -9.91666666667 0.983333333333
f32: 0.983333349 0.00333333318 -9.91666698 0.983333349
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:**

```c
int32_t rm_paraxial_thick_lens_focal_length(double curvature_1, double curvature_2, double thickness, double lens_index, double medium_index, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_thick_lens_focal_length_f32(float curvature_1, float curvature_2, float thickness, float lens_index, float medium_index, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `double` | 1/L | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `double` | 1/L | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `double` | L | thickness on the axis, in your length unit. Finite. | Finite; >= 0. |
| `lens_index` | `double` | 1 | index of the glass, above 0. | Finite; > 0. |
| `medium_index` | `double` | 1 | index around the lens, above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Thickness must be at least zero.

**Result:** The focal length, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The focal length, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The lens has zero power, or its focal length is not finite. Use a lens with nonzero power and a representable scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_thick_lens_focal_length(10.0, -10.0, 0.005, 1.5, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_thick_lens_focal_length_f32(10.0f, -10.0f, 0.005f, 1.5f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.100840336134
f32: 0.10084033
```

**Method:** The lensmaker power is computed from the two curvatures, thickness and relative index, and its reciprocal gives the focal length.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:**

```c
int32_t rm_paraxial_thin_lens_image(double focal_length, double object_distance, rm_paraxial_image *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_thin_lens_image_f32(float focal_length, float object_distance, rm_paraxial_image_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` | L | focal length, in your length unit. Finite and not 0. | Finite; not 0. |
| `object_distance` | `double` | L | distance from the object to the lens, in the same unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** An image: its distance behind the lens and its magnification. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_image *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->distance` | `double` | L | image distance after the output plane; negative for a virtual image. |
| `out->magnification` | `double` | 1 | transverse image size divided by object size. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The object is at the focal plane, or an image field is not finite. Move the object away from that plane or change the scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_image out = {0};
    int32_t code = rm_paraxial_thin_lens_image(0.1, 0.2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.distance, out.magnification);
}
{
    rm_paraxial_image_f32 out = {0};
    int32_t code = rm_paraxial_thin_lens_image_f32(0.1f, 0.2f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.distance, (double)out.magnification);
}
```

```text
double: 0.2 -1
f32: 0.200000003 -1
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:**

```c
int32_t rm_paraxial_cardinal_points(const rm_paraxial_ray_matrix *m, double index_in, double index_out, rm_paraxial_cardinal_points_result *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_cardinal_points_f32(const rm_paraxial_ray_matrix_f32 *m, float index_in, float index_out, rm_paraxial_cardinal_points_result_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the system matrix. All elements are finite. | Non-null; all fields finite. |
| `index_in` | `double` | 1 | index in front of the system. Finite and above 0. | Finite; > 0. |
| `index_out` | `double` | 1 | index behind the system. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The power and the places of the focal, principal and nodal points. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_cardinal_points_result *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->power` | `double` | 1/L | optical power. |
| `out->front_focal_point` | `double` | L | front focal point from the input plane; positive along light travel. |
| `out->back_focal_point` | `double` | L | back focal point from the output plane; positive along light travel. |
| `out->front_principal_point` | `double` | L | front principal point from the input plane; positive along light travel. |
| `out->back_principal_point` | `double` | L | back principal point from the output plane; positive along light travel. |
| `out->front_nodal_point` | `double` | L | front nodal point from the input plane; positive along light travel. |
| `out->back_nodal_point` | `double` | L | back nodal point from the output plane; positive along light travel. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: `m->c` is zero, or a point is not finite. Use a system with nonzero power and a representable scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_cardinal_points_result out = {0};
    int32_t code = rm_paraxial_cardinal_points(&m, 1.0, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g %.12g %.12g %.12g\n", out.power, out.front_focal_point, out.back_focal_point, out.front_principal_point, out.back_principal_point, out.front_nodal_point, out.back_nodal_point);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_cardinal_points_result_f32 out = {0};
    int32_t code = rm_paraxial_cardinal_points_f32(&m, 1.0f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g %.9g %.9g %.9g\n", (double)out.power, (double)out.front_focal_point, (double)out.back_focal_point, (double)out.front_principal_point, (double)out.back_principal_point, (double)out.front_nodal_point, (double)out.back_nodal_point);
}
```

```text
double: 10 -0.1 0.1 -0 -0 -0 -0
f32: 10 -0.100000001 0.100000001 -0 -0 -0 -0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:**

```c
int32_t rm_paraxial_surface_seidel(double curvature, double index_before, double index_after, const rm_paraxial_ray *marginal, const rm_paraxial_ray *chief, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_surface_seidel_f32(float curvature, float index_before, float index_after, const rm_paraxial_ray_f32 *marginal, const rm_paraxial_ray_f32 *chief, rm_paraxial_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` | 1/L | curvature of the surface, in 1 per your length unit. Finite. | Finite. |
| `index_before` | `double` | 1 | index before the surface, above 0. | Finite; > 0. |
| `index_after` | `double` | 1 | index after the surface, above 0. | Finite; > 0. |
| `marginal` | `const rm_paraxial_ray *` | height: L; slope: 1 | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. | Non-null; all fields finite. |
| `chief` | `const rm_paraxial_ray *` | height: L; slope: 1 | the chief ray (a ray through the centre of the opening), as height and slope. Finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The five Seidel sums for the surface. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_seidel_sums *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->spherical` | `double` | L | spherical aberration. |
| `out->coma` | `double` | L | coma. |
| `out->astigmatism` | `double` | L | astigmatism. |
| `out->petzval` | `double` | L | curvature of field. |
| `out->distortion` | `double` | L | distortion. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A sum is not finite. Change the rays or surface scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray marginal = {0.001, 0.01};
    rm_paraxial_ray chief = {0.0, 0.01};
    rm_paraxial_seidel_sums out = {0};
    int32_t code = rm_paraxial_surface_seidel(1.0, 1.0, 1.5, &marginal, &chief, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g %.12g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
}
{
    rm_paraxial_ray_f32 marginal = {0.001, 0.01};
    rm_paraxial_ray_f32 chief = {0.0, 0.01};
    rm_paraxial_seidel_sums_f32 out = {0};
    int32_t code = rm_paraxial_surface_seidel_f32(1.0f, 1.0f, 1.5f, &marginal, &chief, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g %.9g\n", (double)out.spherical, (double)out.coma, (double)out.astigmatism, (double)out.petzval, (double)out.distortion);
}
```

```text
double: 6.99111111111e-10 6.35555555556e-10 5.77777777778e-10 3.33333333333e-11 5.55555555556e-10
f32: 6.99111158e-10 6.35555608e-10 5.77777826e-10 3.33333396e-11 5.55555602e-10
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:**

```c
int32_t rm_paraxial_grin_medium(double length, double gradient, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_grin_medium_f32(float length, float gradient, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | L | length of the rod, in your length unit. Finite. | Finite. |
| `gradient` | `double` | 1/L | strength of the index change, in 1 per your length unit. Finite. | Finite; >= 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
The gradient must be at least zero.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A matrix element is not finite. Change the length or gradient scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_grin_medium(0.5, 2.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_grin_medium_f32(0.5f, 2.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 0.540302305868 0.420735492404 -1.68294196962 0.540302305868
f32: 0.540302277 0.420735478 -1.68294191 0.540302277
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:**

```c
int32_t rm_paraxial_real_refract(double curvature, double index_before, double index_after, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_real_refract_f32(float curvature, float index_before, float index_after, const rm_paraxial_ray_f32 *ray, rm_paraxial_ray_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `double` | 1/L | one divided by the radius, in 1 per your length unit. Finite. | Finite. |
| `index_before` | `double` | 1 | index before the surface, above 0. | Finite; > 0. |
| `index_after` | `double` | 1 | index after the surface, above 0. | Finite; > 0. |
| `ray` | `const rm_paraxial_ray *` | height: L; slope: 1 | the height and the tangent of the slope angle. Both are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

The ray is specified at the vertex tangent plane. The result is carried back to that plane.
For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray after the surface. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->height` | `double` | L | height above the axis. |
| `out->slope` | `double` | 1 | tangent of the ray angle in the medium. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The ray misses the sphere, has total internal reflection, has no forward transmitted direction, or gives a nonfinite result. Change its height or direction, the curvature, or the indices.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray ray = {0.001, 0.01};
    rm_paraxial_ray out = {0};
    int32_t code = rm_paraxial_real_refract(1.0, 1.0, 1.5, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.height, out.slope);
}
{
    rm_paraxial_ray_f32 ray = {0.001, 0.01};
    rm_paraxial_ray_f32 out = {0};
    int32_t code = rm_paraxial_real_refract_f32(1.0f, 1.0f, 1.5f, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.height, (double)out.slope);
}
```

```text
double: 0.00100000183346 0.00633311191567
f32: 0.00100000191 0.00633311225
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:**

```c
int32_t rm_paraxial_real_transfer(double distance, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_real_transfer_f32(float distance, const rm_paraxial_ray_f32 *ray, rm_paraxial_ray_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `double` | L | length of the gap, in your length unit. Finite. | Finite. |
| `ray` | `const rm_paraxial_ray *` | height: L; slope: 1 | the height and the tangent of the slope angle. Both are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray at the end of the gap. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->height` | `double` | L | height above the axis. |
| `out->slope` | `double` | 1 | tangent of the ray angle in the medium. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The new height is not finite. Change the ray or distance scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray ray = {0.001, 0.01};
    rm_paraxial_ray out = {0};
    int32_t code = rm_paraxial_real_transfer(0.25, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.height, out.slope);
}
{
    rm_paraxial_ray_f32 ray = {0.001, 0.01};
    rm_paraxial_ray_f32 out = {0};
    int32_t code = rm_paraxial_real_transfer_f32(0.25f, &ray, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.height, (double)out.slope);
}
```

```text
double: 0.0035 0.01
f32: 0.00350000011 0.00999999978
```

**Method:** The height grows by the tangent of the slope times the distance.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:**

```c
int32_t rm_paraxial_abbe_number(double index_d, double index_f, double index_c, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_abbe_number_f32(float index_d, float index_f, float index_c, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | `double` | 1 | index at the yellow d line. Finite and above 0. | Finite; > 0. |
| `index_f` | `double` | 1 | index at the blue F line. Finite and above 0. | Finite; > 0. |
| `index_c` | `double` | 1 | index at the red C line. Finite and above 0, and not equal to `index_f`. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
`index_f` and `index_c` must differ.

**Result:** The Abbe number. A high number means little colour spread. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | The Abbe number. A high number means little colour spread. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The Abbe number is not finite. Use indices with a representable ratio or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_abbe_number(1.5, 1.51, 1.49, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_abbe_number_f32(1.5f, 1.51f, 1.49f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 25
f32: 25.0000248
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:**

```c
int32_t rm_paraxial_partial_dispersion(double index_short, double index_long, double index_f, double index_c, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_partial_dispersion_f32(float index_short, float index_long, float index_f, float index_c, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | `double` | 1 | index at the shorter wavelength. Finite and above 0. | Finite; > 0. |
| `index_long` | `double` | 1 | index at the longer wavelength. Finite and above 0. | Finite; > 0. |
| `index_f` | `double` | 1 | index at the F line. Finite and above 0. | Finite; > 0. |
| `index_c` | `double` | 1 | index at the C line. Finite and above 0, and not equal to `index_f`. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
`index_f` and `index_c` must differ.

**Result:** The partial dispersion, a number without a unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | The partial dispersion, a number without a unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The ratio is not finite. Use indices with a representable ratio or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_partial_dispersion(1.505, 1.495, 1.51, 1.49, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_partial_dispersion_f32(1.505f, 1.495f, 1.51f, 1.49f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.5
f32: 0.5
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:**

```c
int32_t rm_paraxial_axial_colour(double focal_length, double abbe, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_axial_colour_f32(float focal_length, float abbe, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` | L | focal length, in your length unit. Finite and not 0. | Finite; not 0. |
| `abbe` | `double` | 1 | Abbe number of the glass. Finite and not 0. | Finite; not 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The focus shift, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The focus shift, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The focus shift is not finite. Change the focal length or Abbe number, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_axial_colour(0.1, 50.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_axial_colour_f32(0.1f, 50.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.002
f32: 0.00200000009
```

**Method:** The focal length divided by the Abbe number.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:**

```c
int32_t rm_paraxial_secondary_spectrum(double focal_length, double partial_1, double abbe_1, double partial_2, double abbe_2, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_secondary_spectrum_f32(float focal_length, float partial_1, float abbe_1, float partial_2, float abbe_2, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `double` | L | focal length of the pair, in your length unit. Finite and not 0. | Finite; not 0. |
| `partial_1` | `double` | 1 | partial dispersion of the first glass. Finite. | Finite. |
| `abbe_1` | `double` | 1 | Abbe number of the first glass. Finite and not 0. | Finite; not 0. |
| `partial_2` | `double` | 1 | partial dispersion of the second glass. Finite. | Finite. |
| `abbe_2` | `double` | 1 | Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`. | Finite; not 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
`abbe_1` and `abbe_2` must differ. Either sign is accepted.

**Result:** The focus shift that stays, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The focus shift that stays, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The focus shift is not finite. Change the focal length or glass values, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_secondary_spectrum(0.1, 0.55, 60.0, 0.53, 30.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_secondary_spectrum_f32(0.1f, 0.55f, 60.0f, 0.53f, 30.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 6.66666666667e-05
f32: 6.66667984e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:**

```c
int32_t rm_paraxial_stop_shift_seidel(const rm_paraxial_seidel_sums *sums, double e, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_stop_shift_seidel_f32(const rm_paraxial_seidel_sums_f32 *sums, float e, rm_paraxial_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `const rm_paraxial_seidel_sums *` | L | the five Seidel sums for the first stop place. Finite. | Non-null; all fields finite. |
| `e` | `double` | 1 | the stop shift, a number without a unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The five Seidel sums for the new stop place. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_seidel_sums *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->spherical` | `double` | L | spherical aberration. |
| `out->coma` | `double` | L | coma. |
| `out->astigmatism` | `double` | L | astigmatism. |
| `out->petzval` | `double` | L | curvature of field. |
| `out->distortion` | `double` | L | distortion. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A new sum is not finite. Change the input sums or stop shift, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_seidel_sums sums = {1e-8, 2e-9, 3e-9, 4e-9, 5e-9};
    rm_paraxial_seidel_sums out = {0};
    int32_t code = rm_paraxial_stop_shift_seidel(&sums, 0.2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g %.12g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
}
{
    rm_paraxial_seidel_sums_f32 sums = {1e-8, 2e-9, 3e-9, 4e-9, 5e-9};
    rm_paraxial_seidel_sums_f32 out = {0};
    int32_t code = rm_paraxial_stop_shift_seidel_f32(&sums, 0.2f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g %.9g\n", (double)out.spherical, (double)out.coma, (double)out.astigmatism, (double)out.petzval, (double)out.distortion);
}
```

```text
double: 1e-08 4e-09 4.2e-09 4e-09 7.92e-09
f32: 9.99999994e-09 3.99999989e-09 4.1999999e-09 3.99999989e-09 7.91999977e-09
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:**

```c
int32_t rm_paraxial_thin_lens_seidel(double power, double lens_index, double shape, double position, double height, double lagrange, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_thin_lens_seidel_f32(float power, float lens_index, float shape, float position, float height, float lagrange, rm_paraxial_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` | 1/L | power of the lens, in 1 per your length unit. Finite and not 0. | Finite; not 0. |
| `lens_index` | `double` | 1 | index of the glass. Finite and above 1. | Finite; > 1. |
| `shape` | `double` | 1 | the shape factor of the lens. Finite. | Finite. |
| `position` | `double` | 1 | the object position factor. Finite. | Finite. |
| `height` | `double` | L | marginal ray height at the lens, in your length unit. Finite. | Finite. |
| `lagrange` | `double` | L | the Lagrange invariant of the system. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The five Seidel sums for the lens. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_seidel_sums *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->spherical` | `double` | L | spherical aberration. |
| `out->coma` | `double` | L | coma. |
| `out->astigmatism` | `double` | L | astigmatism. |
| `out->petzval` | `double` | L | curvature of field. |
| `out->distortion` | `double` | L | distortion. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A sum is not finite. Change the lens or ray scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_seidel_sums out = {0};
    int32_t code = rm_paraxial_thin_lens_seidel(10.0, 1.5, 0.0, 0.0, 0.001, 0.00001, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g %.12g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
}
{
    rm_paraxial_seidel_sums_f32 out = {0};
    int32_t code = rm_paraxial_thin_lens_seidel_f32(10.0f, 1.5f, 0.0f, 0.0f, 0.001f, 0.00001f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g %.9g\n", (double)out.spherical, (double)out.coma, (double)out.astigmatism, (double)out.petzval, (double)out.distortion);
}
```

```text
double: 2.25e-09 0 1e-09 6.66666666667e-10 0
f32: 2.25000063e-09 0 9.99999972e-10 6.66666666e-10 0
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:**

```c
int32_t rm_paraxial_best_form_shape(double lens_index, double position, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_best_form_shape_f32(float lens_index, float position, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | `double` | 1 | index of the glass. Finite and above 1. | Finite; > 1. |
| `position` | `double` | 1 | the object position factor. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

This is a stationary shape of the spherical sum. It need not give the smallest absolute sum.

**Result:** The shape factor of the best lens. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | The shape factor of the best lens. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The shape is not finite. Change the index or position factor, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_best_form_shape(1.5, 0.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_best_form_shape_f32(1.5f, 0.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: -0
f32: -0
```

**Method:** The shape that sets the spherical sum to its smallest value.

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:**

```c
int32_t rm_paraxial_mode_overlap(const rm_paraxial_complex *q1, const rm_paraxial_complex *q2, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_mode_overlap_f32(const rm_paraxial_complex_f32 *q1, const rm_paraxial_complex_f32 *q2, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `const rm_paraxial_complex *` | L | the q parameter of the first beam. | Non-null; finite parts; im > 0. |
| `q2` | `const rm_paraxial_complex *` | L | the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. | Non-null; finite parts; im > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | A number from 0 to 1. A value of 1 means a perfect fit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The computed coupling is not finite. Change the beam scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_complex q1 = {0.25, 1.0};
    rm_paraxial_complex q2 = {0.25, 1.0};
    double out = {0};
    int32_t code = rm_paraxial_mode_overlap(&q1, &q2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    rm_paraxial_complex_f32 q1 = {0.25, 1.0};
    rm_paraxial_complex_f32 q2 = {0.25, 1.0};
    float out = {0};
    int32_t code = rm_paraxial_mode_overlap_f32(&q1, &q2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 1
f32: 1
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:**

```c
int32_t rm_paraxial_system_image(const rm_paraxial_ray_matrix *m, double object_distance, rm_paraxial_image *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_system_image_f32(const rm_paraxial_ray_matrix_f32 *m, float object_distance, rm_paraxial_image_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the system matrix, from the object plane to the image plane. All elements are finite. | Non-null; all fields finite. |
| `object_distance` | `double` | L | distance from the front of the system to the object, in your length unit. Finite. | Finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** An image: its distance and its magnification. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_image *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->distance` | `double` | L | image distance after the output plane; negative for a virtual image. |
| `out->magnification` | `double` | 1 | transverse image size divided by object size. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The image is at infinity, or a result is not finite. Change the object distance or system matrix.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_image out = {0};
    int32_t code = rm_paraxial_system_image(&m, 0.2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.distance, out.magnification);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_image_f32 out = {0};
    int32_t code = rm_paraxial_system_image_f32(&m, 0.2f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.distance, (double)out.magnification);
}
```

```text
double: 0.2 -1
f32: 0.200000003 -1
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:**

```c
int32_t rm_paraxial_matrix_from_cardinal(double power, double front_principal_point, double back_principal_point, double index_in, double index_out, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_matrix_from_cardinal_f32(float power, float front_principal_point, float back_principal_point, float index_in, float index_out, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` | 1/L | the power of the system, in 1 per your length unit. Finite and not 0. | Finite. |
| `front_principal_point` | `double` | L | place of the front principal point, in your length unit. Finite. | Finite. |
| `back_principal_point` | `double` | L | place of the back principal point, in the same unit. Finite. | Finite. |
| `index_in` | `double` | 1 | index in front. Finite and above 0. | Finite; > 0. |
| `index_out` | `double` | 1 | index behind. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The power is zero, or a matrix field is not finite. Supply nonzero power and representable point positions.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_matrix_from_cardinal(10.0, 0.01, -0.01, 1.0, 1.0, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_matrix_from_cardinal_f32(10.0f, 0.01f, -0.01f, 1.0f, 1.0f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 0.9 0.019 -10 0.9
f32: 0.899999976 0.019000005 -10 0.899999976
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:**

```c
int32_t rm_paraxial_round_trip_stability(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_round_trip_stability_f32(const rm_paraxial_ray_matrix_f32 *m, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of one full round trip. All elements are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Supply a matrix with determinant one in the same medium. This is a caller condition.
It must have `b != 0` and `abs((a + d) / 2) < 1`.

**Result:** A number. The cavity is stable when its size is below 1. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | 1 | A number. The cavity is stable when its size is below 1. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: `b` is zero or the absolute half trace is at least 1. Supply a stable round-trip matrix.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {0.0, 0.5, -2.0, 0.0};
    double out = {0};
    int32_t code = rm_paraxial_round_trip_stability(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    rm_paraxial_ray_matrix_f32 m = {0.0, 0.5, -2.0, 0.0};
    float out = {0};
    int32_t code = rm_paraxial_round_trip_stability_f32(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0
f32: 0
```

**Method:** Half of the sum of A and D of the round trip matrix.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:**

```c
int32_t rm_paraxial_round_trip_q(const rm_paraxial_ray_matrix *m, rm_paraxial_complex *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_round_trip_q_f32(const rm_paraxial_ray_matrix_f32 *m, rm_paraxial_complex_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of one full round trip. All elements are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Supply a matrix with determinant one in the same medium. This is a caller condition.
It must have `b != 0` and `abs((a + d) / 2) < 1`.

**Result:** The q parameter of the repeating beam, a complex number. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_complex *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->re` | `double` | L | real part of q (plane position minus waist position). |
| `out->im` | `double` | L | imaginary part of q (Rayleigh range for a physical beam). |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The round trip is not stable, `b` is zero, or the mode has no finite parts with positive imaginary part. Supply a stable matrix and a representable scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {0.0, 0.5, -2.0, 0.0};
    rm_paraxial_complex out = {0};
    int32_t code = rm_paraxial_round_trip_q(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out.re, out.im);
}
{
    rm_paraxial_ray_matrix_f32 m = {0.0, 0.5, -2.0, 0.0};
    rm_paraxial_complex_f32 out = {0};
    int32_t code = rm_paraxial_round_trip_q_f32(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out.re, (double)out.im);
}
```

```text
double: 0 0.5
f32: 0 0.5
```

**Method:** The q law is set equal to q, and the result is solved for q.

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:**

```c
int32_t rm_paraxial_round_trip_gouy(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_round_trip_gouy_f32(const rm_paraxial_ray_matrix_f32 *m, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of one full round trip. All elements are finite. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Supply a matrix with determinant one in the same medium. This is a caller condition.
It must have `b != 0` and `abs((a + d) / 2) < 1`.

**Result:** The phase, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The phase, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: `b` is zero or the absolute half trace is at least 1. Supply a stable round-trip matrix.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {0.0, 0.5, -2.0, 0.0};
    double out = {0};
    int32_t code = rm_paraxial_round_trip_gouy(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    rm_paraxial_ray_matrix_f32 m = {0.0, 0.5, -2.0, 0.0};
    float out = {0};
    int32_t code = rm_paraxial_round_trip_gouy_f32(&m, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 1.57079632679
f32: 1.57079637
```

**Method:** The half trace gives an angle through `atan2`, and the sign of B selects its branch in `[0, 2*pi)`.

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:**

```c
int32_t rm_paraxial_rayleigh_range_m2(double waist_radius, double wavelength, double index, double m2, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_rayleigh_range_m2_f32(float waist_radius, float wavelength, float index, float m2, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` | L | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `m2` | `double` | 1 | the M squared value. Finite and at least 1. | Finite; >= 1. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The Rayleigh range, in your length unit. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | L | The Rayleigh range, in your length unit. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The Rayleigh range is not finite. Change the beam scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_rayleigh_range_m2(0.001, 632.8e-9, 1.0, 1.2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_rayleigh_range_m2_f32(0.001f, 632.8e-9f, 1.0f, 1.2f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 4.13715846712
f32: 4.13715887
```

**Method:** The ideal Rayleigh range divided by `m2`.

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:**

```c
int32_t rm_paraxial_divergence_half_angle_m2(double waist_radius, double wavelength, double index, double m2, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_divergence_half_angle_m2_f32(float waist_radius, float wavelength, float index, float m2, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `double` | L | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `m2` | `double` | 1 | the M squared value. Finite and at least 1. | Finite; >= 1. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The half angle, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The half angle, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The half angle is not finite. Change the beam scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_divergence_half_angle_m2(0.001, 632.8e-9, 1.0, 1.2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_divergence_half_angle_m2_f32(0.001f, 632.8e-9f, 1.0f, 1.2f, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 0.000241711795173
f32: 0.000241711779
```

**Method:** The ideal half angle times `m2`.

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:**

```c
int32_t rm_paraxial_gouy_phase_hermite_gauss(double rayleigh_range, double z, uint32_t m, uint32_t n, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_gouy_phase_hermite_gauss_f32(float rayleigh_range, float z, uint32_t m, uint32_t n, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` | L | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `double` | L | distance from the waist, in the same unit. Finite. | Finite. |
| `m` | `uint32_t` | count | mode number across, a whole number of 0 or more. | 0 to UINT32_MAX. |
| `n` | `uint32_t` | count | mode number up and down, a whole number of 0 or more. | 0 to UINT32_MAX. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The phase, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The phase, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The phase is not finite. Use smaller mode orders or `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_gouy_phase_hermite_gauss(1.0, 0.5, 1, 4, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_gouy_phase_hermite_gauss_f32(1.0f, 0.5f, 1, 4, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 2.781885654
f32: 2.78188562
```

**Method:** The basic Gouy phase is multiplied by `(m + n + 1)`.

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:**

```c
int32_t rm_paraxial_gouy_phase_laguerre_gauss(double rayleigh_range, double z, uint32_t p, int32_t l, double *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_gouy_phase_laguerre_gauss_f32(float rayleigh_range, float z, uint32_t p, int32_t l, float *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `double` | L | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `double` | L | distance from the waist, in the same unit. Finite. | Finite. |
| `p` | `uint32_t` | count | ring number, a whole number of 0 or more. | 0 to UINT32_MAX. |
| `l` | `int32_t` | 1 | twist number, any whole number. | INT32_MIN to INT32_MAX. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** The phase, in radians. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `double *` | rad | The phase, in radians. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The phase is not finite. Use smaller mode orders or `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out = {0};
    int32_t code = rm_paraxial_gouy_phase_laguerre_gauss(1.0, 0.5, 1, -1, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g\n", out);
}
{
    float out = {0};
    int32_t code = rm_paraxial_gouy_phase_laguerre_gauss_f32(1.0f, 0.5f, 1, -1, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g\n", (double)out);
}
```

```text
double: 1.854590436
f32: 1.85459042
```

**Method:** The basic Gouy phase is multiplied by `(2*p + abs(l) + 1)`.

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:**

```c
int32_t rm_paraxial_matrix_power(const rm_paraxial_ray_matrix *m, uint32_t n, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_matrix_power_f32(const rm_paraxial_ray_matrix_f32 *m, uint32_t n, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | the matrix of one pass, with finite elements. | Non-null; all fields finite. |
| `n` | `uint32_t` | count | the number of passes, a whole number of 0 or more. | 0 to UINT32_MAX. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A repeated matrix product is not finite. Use fewer passes, change the matrix, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_matrix_power(&m, 4, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 m = {1.0, 0.0, -10.0, 1.0};
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_matrix_power_f32(&m, 4, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 1 0 -40 1
f32: 1 0 -40 1
```

**Method:** Exponentiation by squaring computes the matrix raised to the power `n`.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:**

```c
int32_t rm_paraxial_mirror_spot_radii(double length, double curvature_1, double curvature_2, double wavelength, double *out_mirror_1, double *out_mirror_2, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_mirror_spot_radii_f32(float length, float curvature_1, float curvature_2, float wavelength, float *out_mirror_1, float *out_mirror_2, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `double` | L | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature_1` | `double` | 1/L | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `double` | 1/L | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `double` | L | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
The stability rule is `0 < g1*g2 < 1`. The exact symmetric confocal case `g1 = g2 = 0` is also accepted. Other boundary cases fail.

**Result:** Two radii: on the first mirror and on the second mirror. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out_mirror_1` | `double *` | L | Spot radius on mirror 1. |
| `out_mirror_2` | `double *` | L | Spot radius on mirror 2. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The cavity has no stable mode, or a radius is not finite. Change the mirror curvatures or separation to meet the stability rule.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out_mirror_1 = {0};
    double out_mirror_2 = {0};
    int32_t code = rm_paraxial_mirror_spot_radii(0.5, 1.0, 1.0, 632.8e-9, &out_mirror_1, &out_mirror_2, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out_mirror_1, out_mirror_2);
}
{
    float out_mirror_1 = {0};
    float out_mirror_2 = {0};
    int32_t code = rm_paraxial_mirror_spot_radii_f32(0.5f, 1.0f, 1.0f, 632.8e-9f, &out_mirror_1, &out_mirror_2, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out_mirror_1, (double)out_mirror_2);
}
```

```text
double: 0.000341018535676 0.000341018535676
f32: 0.000341018516 0.000341018516
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:**

```c
int32_t rm_paraxial_mode_matching_distances(double waist_in, double waist_out, double focal_length, double wavelength, double index, double *out_distance_in, double *out_distance_out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_mode_matching_distances_f32(float waist_in, float waist_out, float focal_length, float wavelength, float index, float *out_distance_in, float *out_distance_out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | `double` | L | radius of the first waist, in your length unit. Above 0. | Finite; > 0. |
| `waist_out` | `double` | L | radius of the wanted waist, in the same unit. Above 0. | Finite; > 0. |
| `focal_length` | `double` | L | focal length of the lens, in the same unit. Above 0. | Finite; > 0. |
| `wavelength` | `double` | L | vacuum wavelength, in the same unit. Above 0. | Finite; > 0. |
| `index` | `double` | 1 | refractive index. Above 0. | Finite; > 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
The lens focal length must be at least the square root of the product of the two Rayleigh ranges. The function chooses the branch with the plus square root; returned distances are signed.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out_distance_in` | `double *` | L | Signed distance from the input waist to the lens. |
| `out_distance_out` | `double *` | L | Signed distance from the lens to the output waist. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: The focal length is too short for the two waists, or a distance is not finite. Increase the focal length or change the waists or scale.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out_distance_in = {0};
    double out_distance_out = {0};
    int32_t code = rm_paraxial_mode_matching_distances(0.0001, 0.0002, 0.2, 632.8e-9, 1.0, &out_distance_in, &out_distance_out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out_distance_in, out_distance_out);
}
{
    float out_distance_in = {0};
    float out_distance_out = {0};
    int32_t code = rm_paraxial_mode_matching_distances_f32(0.0001f, 0.0002f, 0.2f, 632.8e-9f, 1.0f, &out_distance_in, &out_distance_out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out_distance_in, (double)out_distance_out);
}
```

```text
double: 0.28680601623 0.547224064921
f32: 0.286806017 0.547224104
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:**

```c
int32_t rm_paraxial_achromat_powers(double power, double abbe_1, double abbe_2, double *out_power_1, double *out_power_2, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_achromat_powers_f32(float power, float abbe_1, float abbe_2, float *out_power_1, float *out_power_2, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `double` | 1/L | the wanted power of the pair, in 1 per your length unit. Finite and not 0. | Finite; not 0. |
| `abbe_1` | `double` | 1 | Abbe number of the first glass. Finite and not 0. | Finite; not 0. |
| `abbe_2` | `double` | 1 | Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`. | Finite; not 0. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
`abbe_1` and `abbe_2` must differ. Either sign is accepted.

**Result:** Two powers: one for each lens. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out_power_1` | `double *` | 1/L | Power of the first lens. |
| `out_power_2` | `double *` | 1/L | Power of the second lens. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A component power is not finite. Change the total power or Abbe numbers, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double out_power_1 = {0};
    double out_power_2 = {0};
    int32_t code = rm_paraxial_achromat_powers(10.0, 60.0, 30.0, &out_power_1, &out_power_2, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g\n", out_power_1, out_power_2);
}
{
    float out_power_1 = {0};
    float out_power_2 = {0};
    int32_t code = rm_paraxial_achromat_powers_f32(10.0f, 60.0f, 30.0f, &out_power_1, &out_power_2, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g\n", (double)out_power_1, (double)out_power_2);
}
```

```text
double: 20 -10
f32: 20 -10
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:**

```c
int32_t rm_paraxial_system_seidel(const double *curvatures, size_t curvatures_len, const double *indices, size_t indices_len, const double *gaps, size_t gaps_len, const rm_paraxial_ray *marginal, const rm_paraxial_ray *chief, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_system_seidel_f32(const float *curvatures, size_t curvatures_len, const float *indices, size_t indices_len, const float *gaps, size_t gaps_len, const rm_paraxial_ray_f32 *marginal, const rm_paraxial_ray_f32 *chief, rm_paraxial_seidel_sums_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | `const double *` | 1/L | a list with the curvature of each surface, in 1 per your length unit. Finite. | Non-null even at length 0; finite entries. |
| `curvatures_len` | `size_t` | count | Number of entries in `curvatures`. | Byte length must fit PTRDIFF_MAX; lengths must match the arrays below. |
| `indices` | `const double *` | 1 | a list with the index after each surface. Above 0. | Non-null even at length 0; finite entries; each > 0. |
| `indices_len` | `size_t` | count | Number of entries in `indices`. | Byte length must fit PTRDIFF_MAX; lengths must match the arrays below. |
| `gaps` | `const double *` | L | a list with the distance from each surface to the next one, in your length unit. Finite. | Non-null even at length 0; finite entries. |
| `gaps_len` | `size_t` | count | Number of entries in `gaps`. | Byte length must fit PTRDIFF_MAX; lengths must match the arrays below. |
| `marginal` | `const rm_paraxial_ray *` | height: L; slope: 1 | the marginal ray at the first surface. | Non-null; all fields finite. |
| `chief` | `const rm_paraxial_ray *` | height: L; slope: 1 | the chief ray at the first surface. | Non-null; all fields finite. |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
For `s` surfaces, give `s` curvatures, `s + 1` indices, and `max(s - 1, 0)` gaps.
The indices include the medium before the first surface. There is no surface-count cap.
An empty system has one index and returns zero sums.

**Result:** The five Seidel sums for the whole system. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_seidel_sums *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->spherical` | `double` | L | spherical aberration. |
| `out->coma` | `double` | L | coma. |
| `out->astigmatism` | `double` | L | astigmatism. |
| `out->petzval` | `double` | L | curvature of field. |
| `out->distortion` | `double` | L | distortion. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A surface sum, running sum, transfer matrix or traced ray is not finite. Change the optical system or scale, or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    double curvatures[] = {10.0, -10.0};
    double indices[] = {1.0, 1.5, 1.0};
    double gaps[] = {0.005};
    rm_paraxial_ray marginal = {0.001, 0.01};
    rm_paraxial_ray chief = {0.0, 0.01};
    rm_paraxial_seidel_sums out = {0};
    int32_t code = rm_paraxial_system_seidel(curvatures, 2, indices, 3, gaps, 1, &marginal, &chief, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g %.12g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
}
{
    float curvatures[] = {10.0, -10.0};
    float indices[] = {1.0, 1.5, 1.0};
    float gaps[] = {0.005};
    rm_paraxial_ray_f32 marginal = {0.001, 0.01};
    rm_paraxial_ray_f32 chief = {0.0, 0.01};
    rm_paraxial_seidel_sums_f32 out = {0};
    int32_t code = rm_paraxial_system_seidel_f32(curvatures, 2, indices, 3, gaps, 1, &marginal, &chief, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g %.9g\n", (double)out.spherical, (double)out.coma, (double)out.astigmatism, (double)out.petzval, (double)out.distortion);
}
```

```text
double: 3.35737566551e-09 1.3273103588e-09 9.89322106481e-10 6.66666666667e-10 5.05469907407e-11
f32: 3.35737571e-09 1.32731026e-09 9.8932218e-10 6.66666944e-10 5.05469e-11
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:**

```c
int32_t rm_paraxial_system_matrix(const rm_paraxial_ray_matrix *elements, size_t elements_len, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
int32_t rm_paraxial_system_matrix_f32(const rm_paraxial_ray_matrix_f32 *elements, size_t elements_len, rm_paraxial_ray_matrix_f32 *out, rm_paraxial_error_detail *detail);
```

**Inputs:**

| Name | C type (`double` version) | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `const rm_paraxial_ray_matrix *` | a, d: 1; b: L; c: 1/L | a list of matrices in the order that the light meets them. Each element is finite. | Non-null even at length 0; all matrix fields finite. |
| `elements_len` | `size_t` | count | Number of entries in `elements`. | 0 to RM_PARAXIAL_MAX_ELEMENTS (64). |
| `detail` | `rm_paraxial_error_detail *` | none | Error detail written on every outcome. | May be NULL; otherwise one separate writable struct. |

For `_f32`, use `float` and the `_f32` struct types. Integer and detail types stay the same.
Use light-travel order. Length 0 gives the identity. The pointer must still be non-null.

**Result:** A ray matrix. The status is `RM_PARAXIAL_OK` on success.

| Output or field | C type (`double` version) | Unit | Meaning |
|---|---|---|---|
| `out` | `rm_paraxial_ray_matrix *` | per field | Non-null, aligned, writable caller-owned result struct. |
| `out->a` | `double` | 1 | height per height. |
| `out->b` | `double` | L | height per slope. |
| `out->c` | `double` | 1/L | slope per height. |
| `out->d` | `double` | 1 | slope per slope. |

**Errors:**

- `RM_PARAXIAL_INVALID_INPUT`: an input violates the limits above. Correct that input.
- `RM_PARAXIAL_NO_VALUE`: A matrix product is not finite. Change the element scale or use `double`.
- `RM_PARAXIAL_NULL_POINTER`: a required pointer is null. Supply valid caller-owned memory.
- `RM_PARAXIAL_PANIC` or `RM_PARAXIAL_UNKNOWN_ERROR`: an internal failure. Report the call and its detail.

**Example:**

```c example
{
    rm_paraxial_ray_matrix elements[] = {{1.0, 0.0, -10.0, 1.0}, {1.0, 0.1, 0.0, 1.0}};
    rm_paraxial_ray_matrix out = {0};
    int32_t code = rm_paraxial_system_matrix(elements, 2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("double: %.12g %.12g %.12g %.12g\n", out.a, out.b, out.c, out.d);
}
{
    rm_paraxial_ray_matrix_f32 elements[] = {{1.0, 0.0, -10.0, 1.0}, {1.0, 0.1, 0.0, 1.0}};
    rm_paraxial_ray_matrix_f32 out = {0};
    int32_t code = rm_paraxial_system_matrix_f32(elements, 2, &out, NULL);
    if (code != RM_PARAXIAL_OK) return 1;
    printf("f32: %.9g %.9g %.9g %.9g\n", (double)out.a, (double)out.b, (double)out.c, (double)out.d);
}
```

```text
double: 0 0.1 -10 1
f32: 0 0.100000001 -10 1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### error_kind

**In plain words:** Returns the kind part of a status code.

**Call:**

```c
int32_t rm_paraxial_error_kind(int32_t code);
```

**Inputs:** 

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Full status code. | Any value. |

**Result:** `int32_t`. Kind number, with no unit.

**Errors:** None.

**Example:**

```c example
printf("kind: %" PRId32 "\n", rm_paraxial_error_kind(257));
```

```text
kind: 1
```

**Method:** The low byte is extracted with `code & 255`.

### error_kind_name

**In plain words:** Returns a readable name for the kind of a status code.

**Call:**

```c
const char *rm_paraxial_error_kind_name(int32_t code);
```

**Inputs:** 

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | Full status code. | Any value. |

**Result:** `const char *`. A static NUL-terminated string. Do not free or modify it.

**Errors:** None. Unrecognized kinds return `"unknown"`.

**Example:**

```c example
printf("name: %s\n", rm_paraxial_error_kind_name(257));
```

```text
name: invalid_input
```

**Method:** The low byte selects a name from the status table.

### version

**In plain words:** Returns the version of the core library.

**Call:**

```c
const char *rm_paraxial_version(void);
```

**Inputs:** None.

**Result:** `const char *`. A static NUL-terminated version string. Do not free or modify it.

**Errors:** None.

**Example:**

```c example
printf("version: %s\n", rm_paraxial_version());
```

```text
version: 0.1.1
```

**Method:** The core version string is returned.

## Errors

Success is `RM_PARAXIAL_OK` (0). An error is encoded as
`kind + 256 * (position + 1)`, where `position` is the zero-based C argument
position. If no argument can be identified, the code is just `kind`.
Thus `code >> 8` gives the position plus one, or zero when absent.

| Kind | Constant | Name / meaning |
|---|---|---|
| 0 | `RM_PARAXIAL_OK` | `ok`: success |
| 1 | `RM_PARAXIAL_INVALID_INPUT` | `invalid_input`: invalid numeric or structured input, or slice too long |
| 2 | `RM_PARAXIAL_NO_VALUE` | `no_value`: valid inputs have no finite result |
| 3 | `RM_PARAXIAL_NULL_POINTER` | `null_pointer`: required pointer is null |
| 4 | `RM_PARAXIAL_PANIC` | `panic`: internal panic caught with std |
| 5 | `RM_PARAXIAL_UNKNOWN_ERROR` | `unknown_error`: unrecognized core error variant |

`rm_paraxial_error_kind(code)` returns the low byte (`code & 255`).
`rm_paraxial_error_kind_name(code)` accepts the full code and returns a static,
NUL-terminated name from the table, or `unknown` for another kind.
`rm_paraxial_version(void)` returns the core version as a static NUL-terminated
string. Do not free or modify either returned string.

### Error details

`rm_paraxial_error_detail` is shared by f64 and f32 calls. Its size is 208 bytes,
with the following byte offsets and field types:

| Offset | Field | Type / meaning |
|---|---|---|
| 0 | `code` | `int32_t`: the returned status code |
| 4 | `set` | `uint32_t`: bits indicating valid numeric fields |
| 8 | `expected` | `uint64_t`: expected integer |
| 16 | `found` | `uint64_t`: found integer |
| 24 | `index` | `uint64_t`: index |
| 32 | `expected_value` | `double`: expected floating value |
| 40 | `found_value` | `double`: found floating value |
| 48 | `field` | `char[32]`: core field name |
| 80 | `reason` | `char[128]`: explanation |

The `set` bits are `RM_PARAXIAL_DETAIL_EXPECTED` (1),
`RM_PARAXIAL_DETAIL_FOUND` (2), `RM_PARAXIAL_DETAIL_INDEX` (4),
`RM_PARAXIAL_DETAIL_EXPECTED_VALUE` (8), and `RM_PARAXIAL_DETAIL_FOUND_VALUE` (16).
Numeric fields without a set bit are zero. Core errors supply no numbers.
Only the length limit of `rm_paraxial_system_matrix` (including `_f32`) supplies
`expected` (64) and `found` (the supplied length), setting both bits.

`field` preserves the core name; the status code identifies the C argument.
For example, the core field `elements` maps to the C slice pointer argument,
while a C length-limit error has field `elements_len`. Errors without a field
use an empty string. `field` and `reason` contain UTF-8, truncated at a character
boundary to fit and always NUL-terminated; unused bytes are zero.

Passing `NULL` for `detail` is allowed. Otherwise the library writes the whole
struct once on every outcome, after panic handling and any successful result
writes. On success every field is zero. It needs no initialization. Use one
caller-owned struct for each call in progress; it must not overlap any other
argument, including inputs or result pointers. Overlap is not checked.

Value outputs are written only on success; on error they retain their previous
contents. All required pointer arguments are checked for null before conversions
and core validation, in argument order. Null gives kind 3 even for an empty
slice. Other invalid pointers cannot be diagnosed: non-null inputs must be
aligned, initialized and readable for their declared types and lengths; outputs
must be aligned and writable. Struct and slice inputs may overlap a value output
because they are copied before results are written. Keep the two mirror spot
outputs separate to retain both results.

With `std`, core panics are caught and return kind 4. Without `std`, panics are
not caught; the static library's panic handler spins. Normal input errors return
status codes in either mode.

There is no stored error state, global mutable state, or allocation. Calls may
run concurrently on any thread. Callers must synchronize access to shared
writable memory and give each call in progress its own detail struct. Error
strings returned by the helpers are immutable and may be shared.

### Empty lists and null pointers

An empty matrix list still needs a non-null pointer.
This example also checks that an error leaves the result unchanged.

```c example
rm_paraxial_ray_matrix element = {1.0, 0.0, 0.0, 1.0};
rm_paraxial_ray_matrix out = {7.0, 8.0, 9.0, 10.0};
rm_paraxial_error_detail detail;
int32_t code = rm_paraxial_system_matrix(NULL, 0, &out, &detail);
if (rm_paraxial_error_kind(code) != RM_PARAXIAL_NULL_POINTER) return 1;
printf("null list: %s; unchanged a: %.0f\n",
       rm_paraxial_error_kind_name(code), out.a);
code = rm_paraxial_system_matrix(&element, 0, &out, &detail);
if (code != RM_PARAXIAL_OK || detail.code != RM_PARAXIAL_OK) return 1;
printf("empty list: %.0f %.0f %.0f %.0f; detail: %" PRId32 "\n",
       out.a, out.b, out.c, out.d, detail.code);
code = rm_paraxial_system_matrix(&element, RM_PARAXIAL_MAX_ELEMENTS + 1,
                                 &out, &detail);
if (rm_paraxial_error_kind(code) != RM_PARAXIAL_INVALID_INPUT) return 1;
printf("long list: %s; expected: %" PRIu64 "; found: %" PRIu64 "\n",
       detail.field, detail.expected, detail.found);
printf("unknown kind: %s\n", rm_paraxial_error_kind_name(255));
```

```text
null list: null_pointer; unchanged a: 7
empty list: 1 0 0 1; detail: 0
long list: elements_len; expected: 64; found: 65
unknown kind: unknown
```

## Number types

Use `double` for 64-bit floating-point values (about 15 to 16 decimal digits).
Use `float` for 32-bit values (about 6 to 7 decimal digits).
Append `_f32` to the calculation name and its struct types for `float`.
The library computes in that precision; `_f32` is not a cast of a `double` result.
Both versions use the same status codes and error-detail type.
Finite means neither NaN (not a number) nor infinity.
A finite input can still give a result that is too large for the number type.

The following C structs contain fields in the listed order. All fields are
`double`; their `_f32` counterparts have the same fields in `float`.

| Struct (prefix `rm_paraxial_`) | Fields and meaning |
|---|---|
| `ray_matrix` | `a`: height per height; `b`: height per slope (length); `c`: slope per height (inverse length); `d`: slope per slope. |
| `ray` | `height` (length), `slope` (dimensionless). |
| `complex` | `re`, `im`: real and imaginary components; q = z + i zR has length units. |
| `waist` | `radius` (length), `position` relative to the reference plane (length), negative before that plane. |
| `image` | `distance` (length), negative for a virtual image; `magnification` (dimensionless transverse magnification). |
| `cardinal_points_result` | `power` (inverse length); `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` (length). Front points are measured from the input plane, back points from the output plane; positive along light travel. |
| `seidel_sums` | `spherical`, `coma`, `astigmatism`, `petzval` (curvature of field), `distortion`: surface sums, each in length units. |

`system_seidel` takes three non-null scalar array pointers (even when empty), each followed by its `size_t` length. Indices contain one more entry than curvatures; gaps contain one fewer (zero for an empty system). No surface cap applies.
Each array byte length must fit `PTRDIFF_MAX` (the largest signed pointer difference); an oversized length reports invalid input at its length argument before any array is read. An empty system returns zero sums.

`RM_PARAXIAL_MAX_ELEMENTS` is 64: a system matrix slice must have at most 64 matrices.
Elements appear in the order encountered by light; an empty slice returns the
identity, but still requires a non-null pointer. No allocation is performed.

## Accuracy

Successful C results have the same bits as the Rust core results.
Both number types are compared with independent high-precision calculations.
The reference calculations use mpmath with at least 60 decimal digits.
Separate NumPy calculations check ordinary cases in 64-bit arithmetic.
Tests also check relations such as matrix products and a beam at its Rayleigh range.
The [accuracy report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) covers the original 25 functions.
Its largest measured error is 0.927 of the permitted bound for `double`, and 0.770 for `float`.
A value of 1 would reach the bound. These are fractions of a scaled rounding-error bound, not relative errors.
The bound uses 16 times machine epsilon times a scale that includes input sensitivity.
Machine epsilon is the spacing above 1: `2^-52` for `double` and `2^-23` for `float`.
The report is a measured set of cases, not a promise for every input.
Paraxial results assume small ray angles. The Seidel sums describe third-order image errors.
Use `real_refract` and `real_transfer` for exact ray steps.

## Release notes

### Unreleased

- Plain-language explanations and checked examples for every C function.

### 0.1.1 (2026-12-12)

- Static and shared C libraries, plus a static library without `std`.
- A header for both `double` and `float` calls.

See the full [changelog](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Report problems or ask for help on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

`capi/` is a thin, stateless layer over the Rust crate. It adds no formula.
Only the C boundary uses `unsafe`; the core Rust crate forbids unsafe code.

The header `capi/include/ricemath_paraxial.h` is generated from the C boundary:

```sh
python3 -I tools/gen_capi.py
```

The gate checks it with `python3 -I tools/gen_capi.py --check`, and compiles it as
C and C++. Include the generated header rather than declaring functions yourself.

The complete additional program is [capi/examples/example.c](https://github.com/ricemath/ricemath-paraxial/blob/main/capi/examples/example.c).
The gate builds it against the static and shared host libraries.
It compares their outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
system_matrix: 0 0.5 -2 0
rayleigh_range: 4.9630215696521223
cavity_waist: 0.00029537738183635283 0.25
cardinal_points: 0.019999666666666666 49.999166652777546
rayleigh_range_f32: 4.96302223
thin_lens error: 257 1 1 invalid_input focal_length
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
