# ricemath-paraxial, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

The C library is a thin layer over the Rust library. It adds no formula. Each result has the same bits as the Rust result. It has 49 functions in double precision (`double`) and in single precision (`float`, with names that end in `_f32`). The header also works in C++.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

The C library is in this repository. It is in no package registry. You need a Rust toolchain (`cargo`) and a C compiler.

- **Platforms:** Linux with `cc`, tested on each change. The library has no operating-system code, so other systems that Rust supports can build it too.
- **C standard:** C99 or newer. C++ also works.
- **Version:** `rm_paraxial_version()` returns the version of the library as a string.

Build the static and shared libraries from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-paraxial
cd ricemath-paraxial
cargo build --release -p ricemath-paraxial-capi
```

This writes `target/release/libricemath_paraxial_capi.a` (static) and the shared library in the same folder.

Put this line in your C file (the header is `capi/include/ricemath_paraxial.h`):

```c
#include "ricemath_paraxial.h"
```

Link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o prog
```

Or link the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_paraxial_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

## Quick start

A program that gets a result. A laser beam has a waist of 1 mm radius and a wavelength of 633 nm. How far from the waist does the beam area double? (This distance is the Rayleigh range.)

```c
#include "ricemath_paraxial.h"
#include <stdio.h>

int main(void)
{
    double range;
    int32_t code = rm_paraxial_rayleigh_range(1e-3, 633e-9, 1.0, &range, NULL);
    if (code != 0) {
        return 1;
    }
    printf("Rayleigh range: %.10g\n", range);
    return 0;
}
```

Printed:

```text
Rayleigh range: 4.96302157
```

A program that shows an error. A thin lens cannot have a focal length of 0.

```c
#include "ricemath_paraxial.h"
#include <stdio.h>

int main(void)
{
    rm_paraxial_ray_matrix m;
    rm_paraxial_error_detail detail;
    int32_t code = rm_paraxial_thin_lens(0.0, &m, &detail);
    if (code != 0) {
        printf("code %d, kind %s, argument %d, field %s\n", (int)code,
               rm_paraxial_error_kind_name(code), (int)(code >> 8), detail.field);
        printf("reason: %s\n", detail.reason);
    }
    return 0;
}
```

Printed:

```text
code 257, kind invalid_input, argument 1, field focal_length
reason: must not be 0
```

The number after `argument` is the position of the wrong argument plus one. Here the first argument is wrong, so the number is 1.

## Functions

Each function has a section with its short name. The C name adds the prefix `rm_paraxial_` (for example `rm_paraxial_thin_lens`). The single precision name also ends in `_f32`. A struct input is a `const` pointer. A list is a pointer, then a `size_t` length. Result pointers come after the inputs. The last argument is always `detail`.

Units: use one length unit for everything, also for the vacuum wavelength. Angles are in radians. Indices have no unit. Light travels along increasing z. The slope of a ray is the slope in the medium, not the reduced slope n u. Curvature is 1/R. It is zero for a flat surface, positive when the centre of a refracting surface lies after it, and positive for a concave mirror. Mirrors are unfolded. Cavity functions assume index 1. For a cavity in another medium, give the vacuum wavelength divided by the index.

Index of the functions:

- **Ray matrices:** [`propagation`](#propagation), [`thin_lens`](#thin_lens), [`curved_mirror`](#curved_mirror), [`curved_interface`](#curved_interface), [`compose`](#compose), [`grin_medium`](#grin_medium), [`matrix_power`](#matrix_power), [`system_matrix`](#system_matrix), [`trace_ray`](#trace_ray), [`real_refract`](#real_refract), [`real_transfer`](#real_transfer), [`determinant`](#determinant)
- **Gaussian beams:** [`rayleigh_range`](#rayleigh_range), [`beam_radius`](#beam_radius), [`wavefront_curvature`](#wavefront_curvature), [`gouy_phase`](#gouy_phase), [`divergence_half_angle`](#divergence_half_angle), [`waist_from_beam`](#waist_from_beam), [`rayleigh_range_m2`](#rayleigh_range_m2), [`divergence_half_angle_m2`](#divergence_half_angle_m2), [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss), [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss)
- **Beams through systems:** [`transform_q`](#transform_q), [`waist_after_system`](#waist_after_system), [`mode_overlap`](#mode_overlap), [`mode_matching_distances`](#mode_matching_distances)
- **Cavities:** [`g_parameter`](#g_parameter), [`cavity_waist`](#cavity_waist), [`mirror_spot_radii`](#mirror_spot_radii), [`gouy_phase_one_pass`](#gouy_phase_one_pass), [`round_trip_stability`](#round_trip_stability), [`round_trip_q`](#round_trip_q), [`round_trip_gouy`](#round_trip_gouy)
- **Lenses:** [`thick_lens_matrix`](#thick_lens_matrix), [`thick_lens_focal_length`](#thick_lens_focal_length), [`thin_lens_image`](#thin_lens_image), [`abbe_number`](#abbe_number), [`partial_dispersion`](#partial_dispersion), [`axial_colour`](#axial_colour), [`achromat_powers`](#achromat_powers), [`secondary_spectrum`](#secondary_spectrum)
- **Focal, principal and nodal points:** [`cardinal_points`](#cardinal_points), [`system_image`](#system_image), [`matrix_from_cardinal`](#matrix_from_cardinal)
- **Seidel aberrations:** [`surface_seidel`](#surface_seidel), [`system_seidel`](#system_seidel), [`stop_shift_seidel`](#stop_shift_seidel), [`thin_lens_seidel`](#thin_lens_seidel), [`best_form_shape`](#best_form_shape)

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** the C name is `rm_paraxial_propagation`.

  ```c
  int32_t rm_paraxial_propagation(double distance, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | `double` | length | length of the gap, in your length unit | Any finite number. A negative number moves the ray backward. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: `distance` is NaN (not a number) or infinite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_propagation_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_propagation(0.5, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("propagation: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
propagation: 1 0.5 0 1
```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.


### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** the C name is `rm_paraxial_thin_lens`.

  ```c
  int32_t rm_paraxial_thin_lens(double focal_length, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `double` | length | focal length, in your length unit | Any finite number except 0. A negative number is a diverging lens. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: `focal_length` is 0, NaN or infinite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_thin_lens_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_thin_lens(0.1, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("thin_lens: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
thin_lens: 1 0 -10 1
```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.


### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** the C name is `rm_paraxial_curved_mirror`.

  ```c
  int32_t rm_paraxial_curved_mirror(double curvature, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `double` | 1/length | one divided by the mirror radius, in 1 per your length unit | Any finite number. 0 is a flat mirror. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: `curvature` is NaN or infinite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_curved_mirror_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_curved_mirror(2.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("curved_mirror: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
curved_mirror: 1 0 -4 1
```

- **Method:** The slope changes by minus two times the curvature times the height.


### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** the C name is `rm_paraxial_curved_interface`.

  ```c
  int32_t rm_paraxial_curved_interface(double curvature, double index_before, double index_after, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `double` | 1/length | one divided by the radius, in 1 per your length unit | Any finite number. 0 is flat. |
  | `index_before` | `double` | none | refractive index in front of the surface, above 0 | see the meaning |
  | `index_after` | `double` | none | refractive index behind the surface, above 0 | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: `curvature` is not finite, or an index is not finite or is not above 0. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_curved_interface_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_curved_interface(0.02, 1.0, 1.5, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("curved_interface: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
curved_interface: 1 0 -0.006666666667 0.6666666667
```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.


### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** the C name is `rm_paraxial_compose`.

  ```c
  int32_t rm_paraxial_compose(const rm_paraxial_ray_matrix *second, const rm_paraxial_ray_matrix *first, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `second` | `const rm_paraxial_ray_matrix *` | none | the matrix of the part that light meets second | see the meaning. Must not be NULL. The function only reads it. |
  | `first` | `const rm_paraxial_ray_matrix *` | none | the matrix of the part that light meets first | All elements are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An element is not finite, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_compose_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix second = {1.0, 0.0, -10.0, 1.0};
rm_paraxial_ray_matrix first = {1.0, 0.5, 0.0, 1.0};
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_compose(&second, &first, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("compose: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
compose: 1 0.5 -10 -4
```

- **Method:** The two matrices are multiplied, with `second` on the left.


### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** the C name is `rm_paraxial_grin_medium`.

  ```c
  int32_t rm_paraxial_grin_medium(double length, double gradient, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `double` | length | length of the rod, in your length unit | Finite. |
  | `gradient` | `double` | 1/length | strength of the index change, in 1 per your length unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_grin_medium_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_grin_medium(0.01, 100.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("grin_medium: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
grin_medium: 0.5403023059 0.008414709848 -84.14709848 0.5403023059
```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.


### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:** the C name is `rm_paraxial_matrix_power`.

  ```c
  int32_t rm_paraxial_matrix_power(const rm_paraxial_ray_matrix *m, uint32_t n, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the matrix of one pass, with finite elements | see the meaning. Must not be NULL. The function only reads it. |
  | `n` | `uint32_t` | none | the number of passes, a whole number of 0 or more | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An element of `m` is not finite, or a product is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_matrix_power_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_matrix_power(&m, 3, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("matrix_power: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
matrix_power: -1 0 0 -1
```

- **Method:** The matrix is multiplied by itself `n` times.


### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** the C name is `rm_paraxial_system_matrix`.

  ```c
  int32_t rm_paraxial_system_matrix(const rm_paraxial_ray_matrix *elements, size_t elements_len, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elements` | `const rm_paraxial_ray_matrix *` | none | a list of matrices in the order that the light meets them | Each element is finite. Must not be NULL. The function only reads it. At most 64 matrices. |
  | `elements_len` | `size_t` | none | number of values in `elements` | 0 or more. The list must hold this many values. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An element is not finite, or a product is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_system_matrix_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix elements[3] = {{1.0, 0.5, 0.0, 1.0}, {1.0, 0.0, -2.0, 1.0}, {1.0, 0.5, 0.0, 1.0}};
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_system_matrix(elements, 3, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("system_matrix: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
system_matrix: 0 0.5 -2 0
```

- **Method:** The matrices are multiplied in order, with the first part on the right.


### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** the C name is `rm_paraxial_trace_ray`.

  ```c
  int32_t rm_paraxial_trace_ray(const rm_paraxial_ray_matrix *m, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the system matrix, with finite elements | see the meaning. Must not be NULL. The function only reads it. |
  | `ray` | `const rm_paraxial_ray *` | length | the start height, in your length unit, and the start slope, in radians | Both are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray with the new height and slope.
  - Fields of `rm_paraxial_ray`:
    - `height` (`double`): Height (length).
    - `slope` (`double`): Slope in the medium (dimensionless).
- **Errors:** `invalid_input` (kind 1). Cause: The matrix or the ray is not finite, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_trace_ray_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
rm_paraxial_ray ray = {0.005, 0.01};
rm_paraxial_ray out;
int32_t code = rm_paraxial_trace_ray(&m, &ray, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("trace_ray: %.10g %.10g\n", out.height, out.slope);
```

Printed:

```text
trace_ray: 0.01 -0.01
```

- **Method:** The matrix is multiplied by the height and slope of the ray.


### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** the C name is `rm_paraxial_real_refract`.

  ```c
  int32_t rm_paraxial_real_refract(double curvature, double index_before, double index_after, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `double` | 1/length | one divided by the radius, in 1 per your length unit | Finite. |
  | `index_before` | `double` | none | index before the surface, above 0 | see the meaning |
  | `index_after` | `double` | none | index after the surface, above 0 | see the meaning |
  | `ray` | `const rm_paraxial_ray *` | none | the height and the tangent of the slope angle | Both are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray after the surface.
  - Fields of `rm_paraxial_ray`:
    - `height` (`double`): Height (length).
    - `slope` (`double`): Slope in the medium (dimensionless).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_real_refract_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray ray = {0.005, 0.01};
rm_paraxial_ray out;
int32_t code = rm_paraxial_real_refract(0.02, 1.0, 1.5, &ray, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("real_refract: %.10g %.10g\n", out.height, out.slope);
```

Printed:

```text
real_refract: 0.005000000842 0.006633144795
```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.


### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** the C name is `rm_paraxial_real_transfer`.

  ```c
  int32_t rm_paraxial_real_transfer(double distance, const rm_paraxial_ray *ray, rm_paraxial_ray *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | `double` | length | length of the gap, in your length unit | Finite. |
  | `ray` | `const rm_paraxial_ray *` | none | the height and the tangent of the slope angle | Both are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray at the end of the gap.
  - Fields of `rm_paraxial_ray`:
    - `height` (`double`): Height (length).
    - `slope` (`double`): Slope in the medium (dimensionless).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_real_transfer_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray ray = {0.005, 0.01};
rm_paraxial_ray out;
int32_t code = rm_paraxial_real_transfer(0.1, &ray, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("real_transfer: %.10g %.10g\n", out.height, out.slope);
```

Printed:

```text
real_transfer: 0.006 0.01
```

- **Method:** The height grows by the tangent of the slope times the distance.


### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** the C name is `rm_paraxial_determinant`.

  ```c
  int32_t rm_paraxial_determinant(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | a matrix with finite elements | see the meaning. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: One number.
- **Errors:** `invalid_input` (kind 1). Cause: An element is not finite, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_determinant_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
double out;
int32_t code = rm_paraxial_determinant(&m, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("determinant: %.10g\n", out);
```

Printed:

```text
determinant: 1
```

- **Method:** The product of the two diagonal elements minus the product of the other two.


### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** the C name is `rm_paraxial_rayleigh_range`.

  ```c
  int32_t rm_paraxial_rayleigh_range(double waist_radius, double wavelength, double index, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `double` | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | `double` | none | refractive index of the medium | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The Rayleigh range, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0, or the result is too large for the number type. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_rayleigh_range_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_rayleigh_range(1e-3, 633e-9, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("rayleigh_range: %.10g\n", out);
```

Printed:

```text
rayleigh_range: 4.96302157
```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.


### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** the C name is `rm_paraxial_beam_radius`.

  ```c
  int32_t rm_paraxial_beam_radius(double waist_radius, double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `double` | length | radius at the waist, in your length unit | Finite and above 0. |
  | `rayleigh_range` | `double` | length | the Rayleigh range, in the same unit | Finite and above 0. |
  | `z` | `double` | length | distance from the waist, in the same unit | Finite. Positive is after the waist. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The beam radius at `z`, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_beam_radius_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_beam_radius(1e-3, 4.96, 2.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("beam_radius: %.10g\n", out);
```

Printed:

```text
beam_radius: 0.001078235156
```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.


### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** the C name is `rm_paraxial_wavefront_curvature`.

  ```c
  int32_t rm_paraxial_wavefront_curvature(double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `double` | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | `double` | length | distance from the waist, in the same unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The curvature, in 1 per your length unit. It is 0 at the waist.
- **Errors:** `invalid_input` (kind 1). Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_wavefront_curvature_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_wavefront_curvature(4.96, 2.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("wavefront_curvature: %.10g\n", out);
```

Printed:

```text
wavefront_curvature: 0.06992615798
```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.


### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** the C name is `rm_paraxial_gouy_phase`.

  ```c
  int32_t rm_paraxial_gouy_phase(double rayleigh_range, double z, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `double` | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | `double` | length | distance from the waist, in the same unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The phase, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_gouy_phase_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_gouy_phase(4.96, 2.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("gouy_phase: %.10g\n", out);
```

Printed:

```text
gouy_phase: 0.3832841477
```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.


### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** the C name is `rm_paraxial_divergence_half_angle`.

  ```c
  int32_t rm_paraxial_divergence_half_angle(double waist_radius, double wavelength, double index, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `double` | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | `double` | none | refractive index | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The half angle, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_divergence_half_angle_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_divergence_half_angle(1e-3, 633e-9, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("divergence_half_angle: %.10g\n", out);
```

Printed:

```text
divergence_half_angle: 0.000201490158
```

- **Method:** The wavelength divided by pi, the index and the waist radius.


### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** the C name is `rm_paraxial_waist_from_beam`.

  ```c
  int32_t rm_paraxial_waist_from_beam(double beam_radius, double curvature, double wavelength, double index, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `beam_radius` | `double` | length | radius at the measured place, in your length unit | Finite and above 0. |
  | `curvature` | `double` | 1/length | wave front curvature there, in 1 per your length unit | Finite. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | `double` | none | refractive index | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_waist *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A waist: its radius and its distance from the measured place.
  - Fields of `rm_paraxial_waist`:
    - `radius` (`double`): Waist radius (length).
    - `position` (`double`): Signed position relative to the reference plane (length).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0 where it must be, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_waist_from_beam_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_waist out;
int32_t code = rm_paraxial_waist_from_beam(1.2e-3, 0.5, 633e-9, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("waist_from_beam: %.10g %.10g\n", out.radius, out.position);
```

Printed:

```text
waist_from_beam: 0.0003233924273 -1.854746303
```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.


### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** the C name is `rm_paraxial_rayleigh_range_m2`.

  ```c
  int32_t rm_paraxial_rayleigh_range_m2(double waist_radius, double wavelength, double index, double m2, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `double` | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | `double` | none | refractive index | Finite and above 0. |
  | `m2` | `double` | none | the M squared value | Finite and at least 1. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The Rayleigh range, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0, or `m2` is below 1. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_rayleigh_range_m2_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_rayleigh_range_m2(1e-3, 633e-9, 1.0, 1.5, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("rayleigh_range_m2: %.10g\n", out);
```

Printed:

```text
rayleigh_range_m2: 3.308681046
```

- **Method:** The ideal Rayleigh range divided by `m2`.


### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** the C name is `rm_paraxial_divergence_half_angle_m2`.

  ```c
  int32_t rm_paraxial_divergence_half_angle_m2(double waist_radius, double wavelength, double index, double m2, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `double` | length | radius of the waist, in your length unit | Finite and above 0. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Finite and above 0. |
  | `index` | `double` | none | refractive index | Finite and above 0. |
  | `m2` | `double` | none | the M squared value | Finite and at least 1. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The half angle, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0, or `m2` is below 1. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_divergence_half_angle_m2_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_divergence_half_angle_m2(1e-3, 633e-9, 1.0, 1.5, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("divergence_half_angle_m2: %.10g\n", out);
```

Printed:

```text
divergence_half_angle_m2: 0.0003022352369
```

- **Method:** The ideal half angle times `m2`.


### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:** the C name is `rm_paraxial_gouy_phase_hermite_gauss`.

  ```c
  int32_t rm_paraxial_gouy_phase_hermite_gauss(double rayleigh_range, double z, uint32_t m, uint32_t n, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `double` | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | `double` | length | distance from the waist, in the same unit | Finite. |
  | `m` | `uint32_t` | none | mode number across, a whole number of 0 or more | see the meaning |
  | `n` | `uint32_t` | none | mode number up and down, a whole number of 0 or more | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The phase, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_gouy_phase_hermite_gauss_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_gouy_phase_hermite_gauss(4.96, 2.0, 1, 2, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("gouy_phase_hermite_gauss: %.10g\n", out);
```

Printed:

```text
gouy_phase_hermite_gauss: 1.533136591
```

- **Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.


### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:** the C name is `rm_paraxial_gouy_phase_laguerre_gauss`.

  ```c
  int32_t rm_paraxial_gouy_phase_laguerre_gauss(double rayleigh_range, double z, uint32_t p, int32_t l, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `double` | length | the Rayleigh range, in your length unit | Finite and above 0. |
  | `z` | `double` | length | distance from the waist, in the same unit | Finite. |
  | `p` | `uint32_t` | none | ring number, a whole number of 0 or more | see the meaning |
  | `l` | `int32_t` | none | twist number, any whole number | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The phase, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_gouy_phase_laguerre_gauss_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_gouy_phase_laguerre_gauss(4.96, 2.0, 1, -2, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("gouy_phase_laguerre_gauss: %.10g\n", out);
```

Printed:

```text
gouy_phase_laguerre_gauss: 1.916420739
```

- **Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.


### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** the C name is `rm_paraxial_transform_q`.

  ```c
  int32_t rm_paraxial_transform_q(const rm_paraxial_ray_matrix *m, const rm_paraxial_complex *q, rm_paraxial_complex *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the system matrix | All elements are finite. Must not be NULL. The function only reads it. |
  | `q` | `const rm_paraxial_complex *` | none | the q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_complex *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The q parameter after the system.
  - Fields of `rm_paraxial_complex`:
    - `re` (`double`): Real component.
    - `im` (`double`): Imaginary component.
- **Errors:** `invalid_input` (kind 1). Cause: An element of `m` or a part of `q` is not finite, or the result has no finite value. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_transform_q_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
rm_paraxial_complex q = {0.2, 0.5};
rm_paraxial_complex out;
int32_t code = rm_paraxial_transform_q(&m, &q, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("transform_q: %.10g %.10g\n", out.re, out.im);
```

Printed:

```text
transform_q: -0.6724137931 0.4310344828
```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).


### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** the C name is `rm_paraxial_waist_after_system`.

  ```c
  int32_t rm_paraxial_waist_after_system(const rm_paraxial_ray_matrix *m, const rm_paraxial_waist *waist, double wavelength, double index_in, double index_out, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the system matrix | All elements are finite. Must not be NULL. The function only reads it. |
  | `waist` | `const rm_paraxial_waist *` | none | the waist before the system: its radius and its position | see the meaning. Must not be NULL. The function only reads it. |
  | `wavelength` | `double` | length | vacuum wavelength, in your length unit | Finite and above 0. |
  | `index_in` | `double` | none | index before the system, above 0 | see the meaning |
  | `index_out` | `double` | none | index after the system, above 0 | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_waist *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The new waist: its radius and its position.
  - Fields of `rm_paraxial_waist`:
    - `radius` (`double`): Waist radius (length).
    - `position` (`double`): Signed position relative to the reference plane (length).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0 where it must be, or the result has no finite value. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_waist_after_system_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
rm_paraxial_waist waist = {0.001, 0.0};
rm_paraxial_waist out;
int32_t code = rm_paraxial_waist_after_system(&m, &waist, 633e-9, 1.0, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("waist_after_system: %.10g %.10g\n", out.radius, out.position);
```

Printed:

```text
waist_after_system: 0.000100745079 0.5
```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.


### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** the C name is `rm_paraxial_mode_overlap`.

  ```c
  int32_t rm_paraxial_mode_overlap(const rm_paraxial_complex *q1, const rm_paraxial_complex *q2, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q1` | `const rm_paraxial_complex *` | none | the q parameter of the first beam | see the meaning. Must not be NULL. The function only reads it. |
  | `q2` | `const rm_paraxial_complex *` | length | the q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A number from 0 to 1. A value of 1 means a perfect fit.
- **Errors:** `invalid_input` (kind 1). Cause: `q1` or `q2` is not valid, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_mode_overlap_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_complex q1 = {0.0, 0.5};
rm_paraxial_complex q2 = {0.1, 0.6};
double out;
int32_t code = rm_paraxial_mode_overlap(&q1, &q2, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("mode_overlap: %.10g\n", out);
```

Printed:

```text
mode_overlap: 0.9836065574
```

- **Method:** The overlap integral of two Gaussian beams in closed form.


### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** the C name is `rm_paraxial_mode_matching_distances`.

  ```c
  int32_t rm_paraxial_mode_matching_distances(double waist_in, double waist_out, double focal_length, double wavelength, double index, double *out_distance_in, double *out_distance_out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_in` | `double` | length | radius of the first waist, in your length unit | Above 0. |
  | `waist_out` | `double` | length | radius of the wanted waist, in the same unit | Above 0. |
  | `focal_length` | `double` | length | focal length of the lens, in the same unit | Above 0. |
  | `wavelength` | `double` | length | vacuum wavelength, in the same unit | Above 0. |
  | `index` | `double` | none | refractive index | Above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out_distance_in` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - `out_distance_out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: Two distances: from the first waist to the lens, and from the lens to the new waist.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is not above 0, or the focal length is too short for this pair of waists. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_mode_matching_distances_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out_distance_in;
double out_distance_out;
int32_t code = rm_paraxial_mode_matching_distances(1e-4, 2e-4, 0.5, 633e-9, 1.0, &out_distance_in, &out_distance_out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("mode_matching_distances: %.10g %.10g\n", out_distance_in, out_distance_out);
```

Printed:

```text
mode_matching_distances: 0.7450241655 1.480096662
```

- **Method:** The distances come from the condition that the lens must turn the first waist into the second.


### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** the C name is `rm_paraxial_g_parameter`.

  ```c
  int32_t rm_paraxial_g_parameter(double length, double curvature, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `double` | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature` | `double` | 1/length | mirror curvature, in 1 per your length unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The g number.
- **Errors:** `invalid_input` (kind 1). Cause: `length` is not finite or not above 0, or `curvature` is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_g_parameter_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_g_parameter(0.5, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("g_parameter: %.10g\n", out);
```

Printed:

```text
g_parameter: 0.5
```

- **Method:** One minus the length times the curvature.


### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** the C name is `rm_paraxial_cavity_waist`.

  ```c
  int32_t rm_paraxial_cavity_waist(double length, double curvature_1, double curvature_2, double wavelength, rm_paraxial_waist *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `double` | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | `double` | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | `double` | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |
  | `wavelength` | `double` | length | wavelength in the cavity, in the same length unit | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_waist *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A waist: its radius and its distance from the first mirror.
  - Fields of `rm_paraxial_waist`:
    - `radius` (`double`): Waist radius (length).
    - `position` (`double`): Signed position relative to the reference plane (length).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or the cavity is not stable and has no steady beam. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_cavity_waist_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_waist out;
int32_t code = rm_paraxial_cavity_waist(0.5, 1.0, 1.0, 633e-9, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("cavity_waist: %.10g %.10g\n", out.radius, out.position);
```

Printed:

```text
cavity_waist: 0.0002953773818 0.25
```

- **Method:** The waist comes from the g numbers of the two mirrors.


### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** the C name is `rm_paraxial_mirror_spot_radii`.

  ```c
  int32_t rm_paraxial_mirror_spot_radii(double length, double curvature_1, double curvature_2, double wavelength, double *out_mirror_1, double *out_mirror_2, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `double` | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | `double` | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | `double` | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |
  | `wavelength` | `double` | length | wavelength in the cavity, in the same length unit | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out_mirror_1` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - `out_mirror_2` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: Two radii: on the first mirror and on the second mirror.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or the cavity is not stable. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_mirror_spot_radii_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out_mirror_1;
double out_mirror_2;
int32_t code = rm_paraxial_mirror_spot_radii(0.5, 1.0, 1.0, 633e-9, &out_mirror_1, &out_mirror_2, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("mirror_spot_radii: %.10g %.10g\n", out_mirror_1, out_mirror_2);
```

Printed:

```text
mirror_spot_radii: 0.0003410724218 0.0003410724218
```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.


### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** the C name is `rm_paraxial_gouy_phase_one_pass`.

  ```c
  int32_t rm_paraxial_gouy_phase_one_pass(double length, double curvature_1, double curvature_2, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `double` | length | distance between the mirrors, in your length unit | Finite and above 0. |
  | `curvature_1` | `double` | 1/length | curvature of the first mirror, in 1 per your length unit | Finite. |
  | `curvature_2` | `double` | 1/length | curvature of the second mirror, in 1 per your length unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The phase, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or the cavity is not stable. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_gouy_phase_one_pass_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_gouy_phase_one_pass(0.5, 1.0, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("gouy_phase_one_pass: %.10g\n", out);
```

Printed:

```text
gouy_phase_one_pass: 1.047197551
```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.


### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** the C name is `rm_paraxial_round_trip_stability`.

  ```c
  int32_t rm_paraxial_round_trip_stability(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the matrix of one full round trip | All elements are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A number. The cavity is stable when its size is below 1.
- **Errors:** `invalid_input` (kind 1). Cause: An element of `m` is not finite, or the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_round_trip_stability_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {0.5, 1.0, -0.75, 0.5};
double out;
int32_t code = rm_paraxial_round_trip_stability(&m, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("round_trip_stability: %.10g\n", out);
```

Printed:

```text
round_trip_stability: 0.5
```

- **Method:** Half of the sum of A and D of the round trip matrix.


### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** the C name is `rm_paraxial_round_trip_q`.

  ```c
  int32_t rm_paraxial_round_trip_q(const rm_paraxial_ray_matrix *m, rm_paraxial_complex *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the matrix of one full round trip | All elements are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_complex *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The q parameter of the repeating beam, a complex number.
  - Fields of `rm_paraxial_complex`:
    - `re` (`double`): Real component.
    - `im` (`double`): Imaginary component.
- **Errors:** `invalid_input` (kind 1). Cause: An element of `m` is not finite, or the cavity is not stable. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_round_trip_q_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {0.5, 1.0, -0.75, 0.5};
rm_paraxial_complex out;
int32_t code = rm_paraxial_round_trip_q(&m, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("round_trip_q: %.10g %.10g\n", out.re, out.im);
```

Printed:

```text
round_trip_q: 0 1.154700538
```

- **Method:** The q law is set equal to q, and the result is solved for q.


### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** the C name is `rm_paraxial_round_trip_gouy`.

  ```c
  int32_t rm_paraxial_round_trip_gouy(const rm_paraxial_ray_matrix *m, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the matrix of one full round trip | All elements are finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The phase, in radians.
- **Errors:** `invalid_input` (kind 1). Cause: An element of `m` is not finite, or the cavity is not stable. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_round_trip_gouy_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {0.5, 1.0, -0.75, 0.5};
double out;
int32_t code = rm_paraxial_round_trip_gouy(&m, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("round_trip_gouy: %.10g\n", out);
```

Printed:

```text
round_trip_gouy: 1.047197551
```

- **Method:** The arc cosine of half of the sum of A and D.


### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** the C name is `rm_paraxial_thick_lens_matrix`.

  ```c
  int32_t rm_paraxial_thick_lens_matrix(double curvature_1, double curvature_2, double thickness, double lens_index, double medium_index, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | `double` | 1/length | curvature of the first face, in 1 per your length unit | Finite. |
  | `curvature_2` | `double` | 1/length | curvature of the second face, in 1 per your length unit | Finite. |
  | `thickness` | `double` | length | thickness on the axis, in your length unit | Finite. |
  | `lens_index` | `double` | none | index of the glass, above 0 | see the meaning |
  | `medium_index` | `double` | none | index around the lens, above 0 | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or an element of the result is too large. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_thick_lens_matrix_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("thick_lens_matrix: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
thick_lens_matrix: 0.9999666667 0.003333333333 -0.01999966667 0.9999666667
```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.


### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** the C name is `rm_paraxial_thick_lens_focal_length`.

  ```c
  int32_t rm_paraxial_thick_lens_focal_length(double curvature_1, double curvature_2, double thickness, double lens_index, double medium_index, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | `double` | 1/length | curvature of the first face, in 1 per your length unit | Finite. |
  | `curvature_2` | `double` | 1/length | curvature of the second face, in 1 per your length unit | Finite. |
  | `thickness` | `double` | length | thickness on the axis, in your length unit | Finite. |
  | `lens_index` | `double` | none | index of the glass, above 0 | see the meaning |
  | `medium_index` | `double` | none | index around the lens, above 0 | see the meaning |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The focal length, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_thick_lens_focal_length_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_thick_lens_focal_length(0.02, -0.02, 0.005, 1.5, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("thick_lens_focal_length: %.10g\n", out);
```

Printed:

```text
thick_lens_focal_length: 50.00083335
```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.


### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** the C name is `rm_paraxial_thin_lens_image`.

  ```c
  int32_t rm_paraxial_thin_lens_image(double focal_length, double object_distance, rm_paraxial_image *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `double` | length | focal length, in your length unit | Finite and not 0. |
  | `object_distance` | `double` | length | distance from the object to the lens, in the same unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_image *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: An image: its distance behind the lens and its magnification.
  - Fields of `rm_paraxial_image`:
    - `distance` (`double`): Image distance (length), negative for a virtual image.
    - `magnification` (`double`): Transverse magnification (dimensionless).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_thin_lens_image_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_image out;
int32_t code = rm_paraxial_thin_lens_image(0.1, 0.2, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("thin_lens_image: %.10g %.10g\n", out.distance, out.magnification);
```

Printed:

```text
thin_lens_image: 0.2 -1
```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.


### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** the C name is `rm_paraxial_abbe_number`.

  ```c
  int32_t rm_paraxial_abbe_number(double index_d, double index_f, double index_c, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index_d` | `double` | none | index at the yellow d line | Finite and above 0. |
  | `index_f` | `double` | none | index at the blue F line | Finite and above 0. |
  | `index_c` | `double` | none | index at the red C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The Abbe number. A high number means little colour spread.
- **Errors:** `invalid_input` (kind 1). Cause: An index is not valid, `index_f` equals `index_c`, or the result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_abbe_number_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_abbe_number(1.5168, 1.5224, 1.5143, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("abbe_number: %.10g\n", out);
```

Printed:

```text
abbe_number: 63.80246914
```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.


### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** the C name is `rm_paraxial_partial_dispersion`.

  ```c
  int32_t rm_paraxial_partial_dispersion(double index_short, double index_long, double index_f, double index_c, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index_short` | `double` | none | index at the shorter wavelength | Finite and above 0. |
  | `index_long` | `double` | none | index at the longer wavelength | Finite and above 0. |
  | `index_f` | `double` | none | index at the F line | Finite and above 0. |
  | `index_c` | `double` | none | index at the C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The partial dispersion, a number without a unit.
- **Errors:** `invalid_input` (kind 1). Cause: An index is not valid, `index_f` equals `index_c`, or the result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_partial_dispersion_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_partial_dispersion(1.5195, 1.5150, 1.5224, 1.5143, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("partial_dispersion: %.10g\n", out);
```

Printed:

```text
partial_dispersion: 0.5555555556
```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.


### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** the C name is `rm_paraxial_axial_colour`.

  ```c
  int32_t rm_paraxial_axial_colour(double focal_length, double abbe, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `double` | length | focal length, in your length unit | Finite and not 0. |
  | `abbe` | `double` | none | Abbe number of the glass | Finite and not 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The focus shift, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is 0, or the result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_axial_colour_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_axial_colour(0.1, 64.2, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("axial_colour: %.10g\n", out);
```

Printed:

```text
axial_colour: 0.001557632399
```

- **Method:** The focal length divided by the Abbe number.


### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:** the C name is `rm_paraxial_achromat_powers`.

  ```c
  int32_t rm_paraxial_achromat_powers(double power, double abbe_1, double abbe_2, double *out_power_1, double *out_power_2, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `double` | 1/length | the wanted power of the pair, in 1 per your length unit | Finite and not 0. |
  | `abbe_1` | `double` | none | Abbe number of the first glass | Finite and not 0. |
  | `abbe_2` | `double` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out_power_1` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - `out_power_2` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: Two powers: one for each lens.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_achromat_powers_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out_power_1;
double out_power_2;
int32_t code = rm_paraxial_achromat_powers(10.0, 64.0, 36.0, &out_power_1, &out_power_2, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("achromat_powers: %.10g %.10g\n", out_power_1, out_power_2);
```

Printed:

```text
achromat_powers: 22.85714286 -12.85714286
```

- **Method:** The two powers add up to the total power, and their colour effects cancel.


### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** the C name is `rm_paraxial_secondary_spectrum`.

  ```c
  int32_t rm_paraxial_secondary_spectrum(double focal_length, double partial_1, double abbe_1, double partial_2, double abbe_2, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `double` | length | focal length of the pair, in your length unit | Finite and not 0. |
  | `partial_1` | `double` | none | partial dispersion of the first glass | Finite. |
  | `abbe_1` | `double` | none | Abbe number of the first glass | Finite and not 0. |
  | `partial_2` | `double` | none | partial dispersion of the second glass | Finite. |
  | `abbe_2` | `double` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The focus shift that stays, in your length unit.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, the two Abbe numbers are equal, or the result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_secondary_spectrum_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_secondary_spectrum(0.1, 0.5, 64.0, 0.45, 36.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("secondary_spectrum: %.10g\n", out);
```

Printed:

```text
secondary_spectrum: 0.0001785714286
```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.


### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** the C name is `rm_paraxial_cardinal_points`.

  ```c
  int32_t rm_paraxial_cardinal_points(const rm_paraxial_ray_matrix *m, double index_in, double index_out, rm_paraxial_cardinal_points_result *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the system matrix | All elements are finite. Must not be NULL. The function only reads it. |
  | `index_in` | `double` | none | index in front of the system | Finite and above 0. |
  | `index_out` | `double` | none | index behind the system | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_cardinal_points_result *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The power and the places of the focal, principal and nodal points.
  - Fields of `rm_paraxial_cardinal_points_result`:
    - `power` (`double`): Power (inverse length).
    - `front_focal_point` (`double`): Front focal point from the input plane (length).
    - `back_focal_point` (`double`): Back focal point from the output plane (length).
    - `front_principal_point` (`double`): Front principal point from the input plane (length).
    - `back_principal_point` (`double`): Back principal point from the output plane (length).
    - `front_nodal_point` (`double`): Front nodal point from the input plane (length).
    - `back_nodal_point` (`double`): Back nodal point from the output plane (length).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or the system has no power (an afocal system has no finite points). Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_cardinal_points_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m;
rm_paraxial_thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1.0, &m, NULL);
rm_paraxial_cardinal_points_result out;
int32_t code = rm_paraxial_cardinal_points(&m, 1.0, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("cardinal_points: %.10g %.10g %.10g %.10g %.10g %.10g %.10g\n", out.power, out.front_focal_point, out.back_focal_point, out.front_principal_point, out.back_principal_point, out.front_nodal_point, out.back_nodal_point);
```

Printed:

```text
cardinal_points: 0.01999966667 -49.99916665 49.99916665 0.001666694445 -0.001666694445 0.001666694445 -0.001666694445
```

- **Method:** The points are read from the elements of the matrix and the two indices.


### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** the C name is `rm_paraxial_system_image`.

  ```c
  int32_t rm_paraxial_system_image(const rm_paraxial_ray_matrix *m, double object_distance, rm_paraxial_image *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `const rm_paraxial_ray_matrix *` | none | the system matrix, from the object plane to the image plane | All elements are finite. Must not be NULL. The function only reads it. |
  | `object_distance` | `double` | length | distance from the front of the system to the object, in your length unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_image *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: An image: its distance and its magnification.
  - Fields of `rm_paraxial_image`:
    - `distance` (`double`): Image distance (length), negative for a virtual image.
    - `magnification` (`double`): Transverse magnification (dimensionless).
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, or the image is at infinity. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_system_image_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix m = {1.0, 0.5, -2.0, 0.0};
rm_paraxial_image out;
int32_t code = rm_paraxial_system_image(&m, 0.3, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("system_image: %.10g %.10g\n", out.distance, out.magnification);
```

Printed:

```text
system_image: 1.333333333 -1.666666667
```

- **Method:** The image is where the ray height after the system is 0 for any start slope.


### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** the C name is `rm_paraxial_matrix_from_cardinal`.

  ```c
  int32_t rm_paraxial_matrix_from_cardinal(double power, double front_principal_point, double back_principal_point, double index_in, double index_out, rm_paraxial_ray_matrix *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `double` | 1/length | the power of the system, in 1 per your length unit | Finite and not 0. |
  | `front_principal_point` | `double` | length | place of the front principal point, in your length unit | Finite. |
  | `back_principal_point` | `double` | length | place of the back principal point, in the same unit | Finite. |
  | `index_in` | `double` | none | index in front | Finite and above 0. |
  | `index_out` | `double` | none | index behind | Finite and above 0. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_ray_matrix *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: A ray matrix.
  - Fields of `rm_paraxial_ray_matrix`:
    - `a` (`double`): Height per height.
    - `b` (`double`): Height per slope (length).
    - `c` (`double`): Slope per height (inverse length).
    - `d` (`double`): Slope per slope.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, the power is 0, or a result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_matrix_from_cardinal_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray_matrix out;
int32_t code = rm_paraxial_matrix_from_cardinal(10.0, 0.001, -0.001, 1.0, 1.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("matrix_from_cardinal: %.10g %.10g %.10g %.10g\n", out.a, out.b, out.c, out.d);
```

Printed:

```text
matrix_from_cardinal: 0.99 0.00199 -10 0.99
```

- **Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.


### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** the C name is `rm_paraxial_surface_seidel`.

  ```c
  int32_t rm_paraxial_surface_seidel(double curvature, double index_before, double index_after, const rm_paraxial_ray *marginal, const rm_paraxial_ray *chief, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `double` | 1/length | curvature of the surface, in 1 per your length unit | Finite. |
  | `index_before` | `double` | none | index before the surface, above 0 | see the meaning |
  | `index_after` | `double` | none | index after the surface, above 0 | see the meaning |
  | `marginal` | `const rm_paraxial_ray *` | none | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. Must not be NULL. The function only reads it. |
  | `chief` | `const rm_paraxial_ray *` | none | the chief ray (a ray through the centre of the opening), as height and slope | Finite. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_seidel_sums *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The five Seidel sums for the surface.
  - Fields of `rm_paraxial_seidel_sums`:
    - `spherical` (`double`): Spherical aberration.
    - `coma` (`double`): Coma.
    - `astigmatism` (`double`): Astigmatism.
    - `petzval` (`double`): Petzval curvature of field.
    - `distortion` (`double`): Distortion.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, an index is not above 0, or a sum is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_surface_seidel_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_ray marginal = {0.01, 0.0};
rm_paraxial_ray chief = {0.0, 0.05};
rm_paraxial_seidel_sums out;
int32_t code = rm_paraxial_surface_seidel(0.02, 1.0, 1.5, &marginal, &chief, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("surface_seidel: %.10g %.10g %.10g %.10g %.10g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
```

Printed:

```text
surface_seidel: 1.777777778e-14 4.444444444e-12 1.111111111e-09 1.666666667e-09 6.944444444e-07
```

- **Method:** The third-order formulas of Seidel for a spherical surface.


### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:** the C name is `rm_paraxial_system_seidel`.

  ```c
  int32_t rm_paraxial_system_seidel(const double *curvatures, size_t curvatures_len, const double *indices, size_t indices_len, const double *gaps, size_t gaps_len, const rm_paraxial_ray *marginal, const rm_paraxial_ray *chief, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvatures` | `const double *` | 1/length | a list with the curvature of each surface, in 1 per your length unit | Finite. Must not be NULL. The function only reads it Even a list of 0 values needs a pointer that is not NULL. |
  | `curvatures_len` | `size_t` | none | number of values in `curvatures` | 0 or more. The list must hold this many values. |
  | `indices` | `const double *` | none | a list with the index after each surface | Above 0. Must not be NULL. The function only reads it Even a list of 0 values needs a pointer that is not NULL. |
  | `indices_len` | `size_t` | none | number of values in `indices` | 0 or more. The list must hold this many values. |
  | `gaps` | `const double *` | length | a list with the distance from each surface to the next one, in your length unit | Finite. Must not be NULL. The function only reads it Even a list of 0 values needs a pointer that is not NULL. |
  | `gaps_len` | `size_t` | none | number of values in `gaps` | 0 or more. The list must hold this many values. |
  | `marginal` | `const rm_paraxial_ray *` | none | the marginal ray at the first surface | see the meaning. Must not be NULL. The function only reads it. |
  | `chief` | `const rm_paraxial_ray *` | none | the chief ray at the first surface | see the meaning. Must not be NULL. The function only reads it. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_seidel_sums *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The five Seidel sums for the whole system.
  - Fields of `rm_paraxial_seidel_sums`:
    - `spherical` (`double`): Spherical aberration.
    - `coma` (`double`): Coma.
    - `astigmatism` (`double`): Astigmatism.
    - `petzval` (`double`): Petzval curvature of field.
    - `distortion` (`double`): Distortion.
- **Errors:** `invalid_input` (kind 1). Cause: The lists have lengths that do not fit, an input is not valid, or a sum is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_system_seidel_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double curvatures[2] = {0.02, -0.02};
double indices[3] = {1.0, 1.5, 1.0};
double gaps[1] = {0.005};
rm_paraxial_ray marginal = {0.01, 0.0};
rm_paraxial_ray chief = {0.0, 0.05};
rm_paraxial_seidel_sums out;
int32_t code = rm_paraxial_system_seidel(curvatures, 2, indices, 3, gaps, 1, &marginal, &chief, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("system_seidel: %.10g %.10g %.10g %.10g %.10g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
```

Printed:

```text
system_seidel: 2.666405936e-13 -2.666107439e-11 4.999009344e-09 3.333333333e-09 1.759074083e-10
```

- **Method:** The rays are traced surface by surface, and the sums of all surfaces are added.


### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** the C name is `rm_paraxial_stop_shift_seidel`.

  ```c
  int32_t rm_paraxial_stop_shift_seidel(const rm_paraxial_seidel_sums *sums, double e, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | `const rm_paraxial_seidel_sums *` | none | the five Seidel sums for the first stop place | Finite. Must not be NULL. The function only reads it. |
  | `e` | `double` | none | the stop shift, a number without a unit | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_seidel_sums *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The five Seidel sums for the new stop place.
  - Fields of `rm_paraxial_seidel_sums`:
    - `spherical` (`double`): Spherical aberration.
    - `coma` (`double`): Coma.
    - `astigmatism` (`double`): Astigmatism.
    - `petzval` (`double`): Petzval curvature of field.
    - `distortion` (`double`): Distortion.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, or a result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_stop_shift_seidel_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_seidel_sums sums = {1e-6, 2e-6, 3e-6, 4e-6, 5e-6};
rm_paraxial_seidel_sums out;
int32_t code = rm_paraxial_stop_shift_seidel(&sums, 0.1, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("stop_shift_seidel: %.10g %.10g %.10g %.10g %.10g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
```

Printed:

```text
stop_shift_seidel: 1e-06 2.1e-06 3.41e-06 4e-06 6.361e-06
```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.


### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** the C name is `rm_paraxial_thin_lens_seidel`.

  ```c
  int32_t rm_paraxial_thin_lens_seidel(double power, double lens_index, double shape, double position, double height, double lagrange, rm_paraxial_seidel_sums *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `double` | 1/length | power of the lens, in 1 per your length unit | Finite and not 0. |
  | `lens_index` | `double` | none | index of the glass | Finite and above 1. |
  | `shape` | `double` | none | the shape factor of the lens | Finite. |
  | `position` | `double` | none | the object position factor | Finite. |
  | `height` | `double` | length | marginal ray height at the lens, in your length unit | Finite. |
  | `lagrange` | `double` | none | the Lagrange invariant of the system | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `rm_paraxial_seidel_sums *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The five Seidel sums for the lens.
  - Fields of `rm_paraxial_seidel_sums`:
    - `spherical` (`double`): Spherical aberration.
    - `coma` (`double`): Coma.
    - `astigmatism` (`double`): Astigmatism.
    - `petzval` (`double`): Petzval curvature of field.
    - `distortion` (`double`): Distortion.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not valid, or a sum is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_thin_lens_seidel_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
rm_paraxial_seidel_sums out;
int32_t code = rm_paraxial_thin_lens_seidel(10.0, 1.5, 0.0, 0.0, 0.01, 0.001, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("thin_lens_seidel: %.10g %.10g %.10g %.10g %.10g\n", out.spherical, out.coma, out.astigmatism, out.petzval, out.distortion);
```

Printed:

```text
thin_lens_seidel: 2.25e-05 0 1e-05 6.666666667e-06 0
```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.


### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** the C name is `rm_paraxial_best_form_shape`.

  ```c
  int32_t rm_paraxial_best_form_shape(double lens_index, double position, double *out, rm_paraxial_error_detail *detail);
  ```

- **Inputs:** the last argument `detail` (`rm_paraxial_error_detail *`) is always there. It may be `NULL`. The caller owns it.

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lens_index` | `double` | none | index of the glass | Finite and above 1. |
  | `position` | `double` | none | the object position factor | Finite. |

- **Result:** the function returns an `int32_t` status code. 0 means success.
  - `out` is a `double *`. The function writes it only when it succeeds. It must not be NULL.
  - Meaning: The shape factor of the best lens.
- **Errors:** `invalid_input` (kind 1). Cause: An input is not finite, `lens_index` is not above 1, or the result is not finite. Correct the argument that the status code names. `code >> 8` is its position plus one. `null_pointer` (kind 3). Cause: a required pointer is `NULL`. Pass the address of a variable. The other kinds are in [Errors](#errors).
- **Single precision:** `rm_paraxial_best_form_shape_f32` takes `float` for each `double` and uses the `_f32` form of each struct. Its status codes and limits are the same.
- **Example:**

```c
double out;
int32_t code = rm_paraxial_best_form_shape(1.5, 0.0, &out, NULL);
if (code != 0) {
    printf("error %d\n", (int)code);
    return 1;
}
printf("best_form_shape: %.10g\n", out);
```

Printed:

```text
best_form_shape: -0
```

- **Method:** The shape that sets the spherical sum to its smallest value.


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

## Error details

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

The error detail is a struct `rm_paraxial_error_detail`. Pass a pointer to it as the last argument. It is 208 bytes. It needs no set-up. On success every field is zero. Pass `NULL` when you do not need it. Use one detail struct for each call in progress. It must not overlap another argument.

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

The `set` bits are `RM_PARAXIAL_DETAIL_EXPECTED` (1), `RM_PARAXIAL_DETAIL_FOUND` (2), `RM_PARAXIAL_DETAIL_INDEX` (4), `RM_PARAXIAL_DETAIL_EXPECTED_VALUE` (8) and `RM_PARAXIAL_DETAIL_FOUND_VALUE` (16). A number without a set bit is zero. Only the length limit of `system_matrix` gives `expected` (64) and `found` (the length that you gave). `field` is the name of the argument in the core library. `reason` explains the fault. Both are UTF-8 text, cut at a character boundary, and end with a zero byte.

Rules about pointers and threads:

- The library writes a result only on success. On error the result keeps its old value.
- It checks every required pointer for `NULL` first, in argument order. A `NULL` pointer gives kind 3, also for an empty list.
- Other bad pointers cannot be found. Input pointers must be aligned and readable. Output pointers must be aligned and writable.
- An input struct or list may be the same memory as a result, because the library copies inputs first. Keep the two outputs of `mirror_spot_radii` apart to keep both.
- With `std`, a panic inside the library is caught and gives kind 4. A `no_std` library does not catch panics.
- The library has no stored error, no global state and no allocation. You may call it from many threads. Give each call its own detail struct.
- `rm_paraxial_error_kind_name` and `rm_paraxial_version` return static strings. Do not free or change them.

## Number types

Every function has a `double` form and a `float` form. The `float` form ends in `_f32` and uses structs that end in `_f32`. Use `double` unless memory or speed needs `float`. A `float` result has the rounding of single precision, about 7 digits.

| Struct (prefix `rm_paraxial_`) | Fields |
|---|---|
| `ray_matrix` | `a`: Height per height; `b`: Height per slope (length); `c`: Slope per height (inverse length); `d`: Slope per slope |
| `ray` | `height`: Height (length); `slope`: Slope in the medium (dimensionless) |
| `complex` | `re`: Real component; `im`: Imaginary component |
| `waist` | `radius`: Waist radius (length); `position`: Signed position relative to the reference plane (length) |
| `image` | `distance`: Image distance (length), negative for a virtual image; `magnification`: Transverse magnification (dimensionless) |
| `cardinal_points_result` | `power`: Power (inverse length); `front_focal_point`: Front focal point from the input plane (length); `back_focal_point`: Back focal point from the output plane (length); `front_principal_point`: Front principal point from the input plane (length); `back_principal_point`: Back principal point from the output plane (length); `front_nodal_point`: Front nodal point from the input plane (length); `back_nodal_point`: Back nodal point from the output plane (length) |
| `seidel_sums` | `spherical`: Spherical aberration; `coma`: Coma; `astigmatism`: Astigmatism; `petzval`: Petzval curvature of field; `distortion`: Distortion |

Other types: `uint32_t` for mode numbers, `int32_t` for the twist number `l` and for status codes, `size_t` for list lengths. `RM_PARAXIAL_MAX_ELEMENTS` is 64: `system_matrix` accepts at most 64 matrices.

## Accuracy

The library was compared with an independent high-precision calculation (60 digits) and with a second calculation in `float64`. A test also checks that each C result has the same bits as the Rust result. The comparison and its largest errors are in [the validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json). Calls with `float` have the rounding of single precision.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-paraxial/releases) at https://github.com/ricemath/ricemath-paraxial/releases. A release has one archive for each target.

The archive name is `ricemath-paraxial-capi-<version>-<target>.tar.gz`. On Windows, the name ends in `.zip`.

These targets are supported:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`
- `aarch64-pc-windows-msvc`

There are 10 archives in all. Use the normal archive unless you know the processor level of your machine.

| Archive | Name ends in | Use |
|---|---|---|
| Normal (recommended) | `-<target>` | Runs on every processor of its target. |
| x86-64-v3, Linux and Windows x86-64 | `-<target>-x86-64-v3` | Needs AVX2, BMI1, BMI2, F16C, FMA, LZCNT and MOVBE. |
| x86-64-v4, Linux and Windows x86-64 | `-<target>-x86-64-v4` | Also needs AVX-512 F, BW, CD, DQ and VL. |

The level archives are named `ricemath-paraxial-capi-<version>-<target>-<level>`. They are built with `-C target-cpu=<level> -C target-feature=-fma`, so no fused multiply-add changes a result bit. Each one gives the same bits as the normal archive on the reference replay. If the build machine had no AVX-512, the release text says `<target> <level>: built and not run` for the v4 archive.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end shows `x86-64-v3 (supported, searched)` for each level that the processor has.

A program stops on a processor below the level of its archive (illegal instruction). Use the normal archive there.

Each archive has `include/ricemath_paraxial.h`, the shared library and the static library in `lib/`, and the licence files.

The shared library names itself, not the build folder. A program finds it in the folder where it is installed or in the folder given by an rpath, so you can move the `lib/` folder.

Each release also has the file `SHA256SUMS.txt`. Put it in the folder of the archives. Then run this command:

```sh
sha256sum -c SHA256SUMS.txt
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **0.1.2 (2026-12-14):** this page has a section for every function, with an example that the checks run.
- **0.1.1 (2026-12-12):** the C library, static and shared and as a `no_std` static library, with a header that lists every function in `double` and `float`. It is in this repository and in no package registry.
- **0.1.0 (2026-12-08):** the Rust crate only. The C library was not in this release.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).


## Numbers with an uncertainty

The calls above take plain numbers. Each function also has an optional form that takes a number and its standard deviation, and gives a number, its standard deviation and a note. Include `ricemath_paraxial_uncertain.h` after `ricemath_paraxial.h`. The plain calls and the plain header do not change.

A measured input is `{ value, std_dev }`. Both parts have the unit of the plain argument, so a waist of 1 mm with a deviation of 0.01 mm is `{1e-3, 1e-5}` when lengths are in metres. A standard deviation of 0 means the input is exact. A negative, infinite or NaN standard deviation gives status 1 plus 256 times the input position, and the detail names `std_dev`. A call that gives no output at all gives status 2. After an error, every output stays as it was.

The double forms end in `_u`. The single-precision forms end in `_f32_u` and use `rm_measured_f32` and `rm_measured_out_f32`. The call below gives the same value as the plain call in the Quick start, and also the standard deviation.

```c
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
#include <stdio.h>

int main(void)
{
    rm_measured waist = {1e-3, 1e-5};
    rm_measured wavelength = {633e-9, 0.0};
    rm_measured index = {1.0, 0.0};
    rm_measured_out range;
    int32_t code = rm_paraxial_rayleigh_range_u(waist, wavelength, index, &range, NULL);
    if (code != 0) {
        return 1;
    }
    printf("Rayleigh range: %.10g +/- %.4g\n", range.value, range.std_dev);
    printf("note: %d (%s)\n", (int)range.note, rm_paraxial_note_text(range.note));
    return 0;
}
```

Printed:

```text
Rayleigh range: 4.96302157 +/- 0.09926
note: 0 (no report)
```

The single-precision call has the same shape:

```c
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
#include <stdio.h>

int main(void)
{
    rm_measured_f32 waist = {1e-3f, 1e-5f};
    rm_measured_f32 wavelength = {633e-9f, 0.0f};
    rm_measured_f32 index = {1.0f, 0.0f};
    rm_measured_out_f32 range;
    int32_t code = rm_paraxial_rayleigh_range_f32_u(waist, wavelength, index, &range, NULL);
    if (code != 0) {
        return 1;
    }
    printf("Rayleigh range: %.8g +/- %.4g\n", (double)range.value, (double)range.std_dev);
    return 0;
}
```

Printed:

```text
Rayleigh range: 4.9630222 +/- 0.09926
```

### The note

Status 0 does not mean that the result is complete. Read `note` after every call, also when the status is 0. A note of 0 means no report. Any other note is `kind + 256 * (input position + 1)`, with kind 1 for `near_limit` (an input is within 2 standard deviations of a limit or corner) and kind 2 for `unavailable` (this output has no value, for example when a jump leaves only some outputs). An unavailable output holds two NaN values. `rm_paraxial_note_text` gives text for a note.

```c
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
#include <stdio.h>

int main(void)
{
    rm_measured waist = {1e-3, 1e-5};
    rm_measured wavelength = {633e-9, 0.0};
    rm_measured index = {1.0, 0.6};
    rm_measured_out range;
    int32_t code = rm_paraxial_rayleigh_range_u(waist, wavelength, index, &range, NULL);
    printf("status %d, note %d (%s)\n", (int)code, (int)range.note, rm_paraxial_note_text(range.note));
    return 0;
}
```

Printed:

```text
status 0, note 769 (near_limit: input position 2)
```

### The lower-level form for linked inputs

The `_propagate` form (`_f32_propagate` for single precision) takes arrays: `values`, `std_dev` and `corr`, in the order of the plain arguments. `corr` is a row-major matrix of correlations, or NULL when the inputs are independent. Integer arguments follow `corr`. `out_grad` is NULL, or receives the full gradient, row-major, one row per output and one column per input, also for exact inputs.

```c
#include "ricemath_paraxial.h"
#include "ricemath_paraxial_uncertain.h"
#include <stdio.h>

int main(void)
{
    const double values[3] = {1e-3, 633e-9, 1.0};
    const double std_dev[3] = {1e-5, 0.0, 0.0};
    double gradient[3];
    rm_measured_out range;
    int32_t code = rm_paraxial_rayleigh_range_propagate(values, std_dev, NULL, &range, gradient, NULL);
    if (code != 0) {
        return 1;
    }
    printf("Rayleigh range: %.10g +/- %.4g\n", range.value, range.std_dev);
    printf("gradient: %.6g %.6g %.6g\n", gradient[0], gradient[1], gradient[2]);
    return 0;
}
```

Printed:

```text
Rayleigh range: 4.96302157 +/- 0.09926
gradient: 9926.04 -7.84048e+06 4.96302
```

## Build for a microcontroller
From the repository root, build the static and shared host libraries:

```sh
cargo build --release -p ricemath-paraxial-capi
```

For a no_std static library, with the Rust target installed:

```sh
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

## Technical notes

These notes are for people who work on the library.

The header `capi/include/ricemath_paraxial.h` is generated from the C boundary:

```sh
python3 -I tools/gen_capi.py
```

The gate checks it with `python3 -I tools/gen_capi.py --check`, and compiles it as
C and C++. Include the generated header rather than declaring functions yourself.

The gate checks the header with `python3 -I tools/gen_capi.py --check` and compiles it as C and C++. `python3 -I tools/gen_capi.py` makes the header from the C boundary. Do not edit it by hand.

The Rust [specifications](https://github.com/ricemath/ricemath-paraxial/tree/main/spec) give the domains and bounds. The C layer applies the same checks.

`system_seidel` takes three non-null array pointers, each with a length. Indices hold one more value than curvatures. Gaps hold one fewer. Each array byte length must fit `isize::MAX`. A longer length gives invalid input at its length argument before any array is read. An empty system gives zero sums.

The gate builds `capi/examples/example.c` against both host libraries and compares its output with the block below. It also runs `capi/tests/check_page_examples.py`. That script compiles and runs every example of this page and compares the printed result.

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

## Number types

The plain form uses `double`. The `_f32` form uses `float` for real inputs and
outputs, including fields of structures. A result beyond the float range is an error.
The `_ratio` form takes `rm_ratio { int64_t num; int64_t den; }` for each scalar real
input. A zero denominator is an error. Negative denominators are accepted.
For an exact formula, the output is a reduced `rm_ratio`; if either member does not
fit `int64_t`, the function returns an error and leaves the output unchanged.
Other formulas round each noninteger ratio once to `double` and return the existing
output type. Integer values in those rounded formulas must fit `double` exactly.

The `_i64` form takes `int64_t` for each scalar real input and returns the same type
as `_ratio`. It is necessary because C silently converts an `int64_t` passed to a
plain function to `double`, including values above 2^53. An `int32_t` widens to
`int64_t` without loss. The value 9007199254740993 is preserved by exact forms and
refused by rounded forms. Integer mode orders keep their existing types.
Structure inputs keep the existing double fields; no exactness is claimed for them.
All forms use the existing caller-owned detail and output-on-success rules.

```c
float single = 0.0f;
rm_ratio exact = {0, 1};
rm_ratio whole = {0, 1};
int32_t a = rm_paraxial_g_parameter_f32(1.0f, 0.5f, &single, NULL);
int32_t b = rm_paraxial_axial_colour_ratio(
    (rm_ratio){100, 1}, (rm_ratio){50, 1}, &exact, NULL);
int32_t c = rm_paraxial_axial_colour_i64(100, 50, &whole, NULL);
printf("%d %.1f\n", a, (double)single);
printf("%d %" PRId64 "/%" PRId64 "\n", b, exact.num, exact.den);
printf("%d %" PRId64 "/%" PRId64 "\n", c, whole.num, whole.den);
```

Printed:

```text
0 0.5
0 2/1
0 2/1
```

C has no plain batch binding for `rayleigh_range_batch`,
`divergence_half_angle_batch` or the internal `batch_kernel`.
`system_seidel` has no ratio or integer form: its existing C array layout contains
floating-point values and has no exact-number representation.
`system_matrix` and structure-only inputs (`compose`, `trace_ray`, `determinant`,
`matrix_power`, `transform_q`, `mode_overlap`, `round_trip_stability`, `round_trip_q`,
`round_trip_gouy`) have only the forms permitted by the shared list.
`elliptical_gauss_amplitude` has no ratio or integer form in that list.
The complete generated exclusion list and reasons are in
[the C coverage page](c-number-forms.md); the authoritative list is
[the number-form index](number-forms.tsv). No function whose form is `-` in that
index gets that C form.
