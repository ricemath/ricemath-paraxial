# Math::RiceMath::Paraxial, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

`Math::RiceMath::Paraxial` is the Perl module of the library. It calls the Rust code through a shared C library.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

Install the module from CPAN with `cpanm`:

```sh
cpanm Math::RiceMath::Paraxial
```

The CPAN page is at <https://metacpan.org/pod/Math::RiceMath::Paraxial>.

The CPAN distribution holds the Perl code and not the native library. Get the native library in one of these ways:

- Download a prebuilt C library from <https://github.com/ricemath/ricemath-paraxial/releases>. Unpack it. Set `RICEMATH_PARAXIAL_LIB` to the full path of the library file.
- Install the C library in a system library folder. The module finds it without `RICEMATH_PARAXIAL_LIB`.
- Build the C library from a checkout. The steps are below.

The requirements are:

- **Perl:** version 5.20 or newer.
- **Perl module:** `FFI::Platypus`, version 2.00 or newer. It is the only run-time dependency. It lets Perl call the C library.
- **Platforms:** Linux (the library file ends in `.so`) and macOS (the file ends in `.dylib`).

To work from a source checkout, you build the native library with Cargo. Build the library from the repository root:

```sh
cargo build --release -p ricemath-paraxial-capi
```

Tell the module where the library is. Use an absolute path. Use `.dylib` instead of `.so` on macOS:

```sh
export RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so"
```

The module opens the library on the first function call. If it cannot load the library, it throws `Math::RiceMath::Paraxial::Error::LibraryNotFound`. The message names the places that it tried.

Run your scripts with `perl -I perl/lib your-script.pl`, or put `perl/lib` in `PERL5LIB`.

Import the functions that you need. The module exports nothing by default:

```perl
use Math::RiceMath::Paraxial qw(thin_lens thin_lens_image);
```

## Quick start

This program gets a result. A lens with a focal length of 0.1 metres and an object 0.2 metres in front of it make an image 0.2 metres behind the lens. The magnification is minus 1: the image is upside down and has the same size.

```perl
use Math::RiceMath::Paraxial qw(thin_lens_image);

my $image = thin_lens_image( 0.1, 0.2 );
printf "distance: %.17g\n", $image->{distance};
printf "magnification: %.17g\n", $image->{magnification};
```

Printed result:

```text
distance: 0.20000000000000001
magnification: -1
```

This program shows an error. A focal length of 0 is not allowed, so `thin_lens` throws an exception. The program catches it with `eval`.

```perl
use Math::RiceMath::Paraxial qw(thin_lens);

my $matrix = eval { thin_lens(0) };
my $error  = $@;
if ( ref $error && $error->isa('Math::RiceMath::Paraxial::Error::InvalidInput') ) {
    printf "kind: %s\n", $error->kind_name;
    printf "field: %s\n", $error->field;
    printf "reason: %s\n", $error->reason;
}
```

Printed result:

```text
kind: invalid_input
field: focal_length
reason: must not be 0
```

Run a program with `perl -I perl/lib program.pl`.

## Functions

Each function has a single precision twin with the suffix `_f32`.

Not in this language: `matrix_power`, `achromat_powers`, `system_seidel`

| Function | Group | Result |
|---|---|---|
| [`propagation`](#propagation) | Ray matrices | Matrix |
| [`thin_lens`](#thin_lens) | Ray matrices | Matrix |
| [`curved_mirror`](#curved_mirror) | Ray matrices | Matrix |
| [`curved_interface`](#curved_interface) | Ray matrices | Matrix |
| [`compose`](#compose) | Ray matrices | Matrix |
| [`grin_medium`](#grin_medium) | Ray matrices | Matrix |
| [`system_matrix`](#system_matrix) | Ray matrices | Matrix |
| [`trace_ray`](#trace_ray) | Ray matrices | Ray |
| [`real_refract`](#real_refract) | Ray matrices | Ray |
| [`real_transfer`](#real_transfer) | Ray matrices | Ray |
| [`determinant`](#determinant) | Ray matrices | number |
| [`rayleigh_range`](#rayleigh_range) | Gaussian beams | number |
| [`beam_radius`](#beam_radius) | Gaussian beams | number |
| [`wavefront_curvature`](#wavefront_curvature) | Gaussian beams | number |
| [`gouy_phase`](#gouy_phase) | Gaussian beams | number |
| [`divergence_half_angle`](#divergence_half_angle) | Gaussian beams | number |
| [`waist_from_beam`](#waist_from_beam) | Gaussian beams | Waist |
| [`transform_q`](#transform_q) | Beams through systems | Complex |
| [`waist_after_system`](#waist_after_system) | Beams through systems | Waist |
| [`mode_overlap`](#mode_overlap) | Beams through systems | number |
| [`mode_matching_distances`](#mode_matching_distances) | Beams through systems | array reference of two numbers |
| [`g_parameter`](#g_parameter) | Cavities | number |
| [`cavity_waist`](#cavity_waist) | Cavities | Waist |
| [`mirror_spot_radii`](#mirror_spot_radii) | Cavities | array reference of two numbers |
| [`gouy_phase_one_pass`](#gouy_phase_one_pass) | Cavities | number |
| [`round_trip_stability`](#round_trip_stability) | Cavities | number |
| [`round_trip_q`](#round_trip_q) | Cavities | Complex |
| [`round_trip_gouy`](#round_trip_gouy) | Cavities | number |
| [`thick_lens_matrix`](#thick_lens_matrix) | Lenses | Matrix |
| [`thick_lens_focal_length`](#thick_lens_focal_length) | Lenses | number |
| [`thin_lens_image`](#thin_lens_image) | Lenses | Image |
| [`abbe_number`](#abbe_number) | Lenses | number |
| [`partial_dispersion`](#partial_dispersion) | Lenses | number |
| [`axial_colour`](#axial_colour) | Lenses | number |
| [`secondary_spectrum`](#secondary_spectrum) | Lenses | number |
| [`cardinal_points`](#cardinal_points) | Focal, principal and nodal points | Cardinal points |
| [`system_image`](#system_image) | Focal, principal and nodal points | Image |
| [`matrix_from_cardinal`](#matrix_from_cardinal) | Focal, principal and nodal points | Matrix |
| [`surface_seidel`](#surface_seidel) | Seidel aberrations | Seidel sums |
| [`stop_shift_seidel`](#stop_shift_seidel) | Seidel aberrations | Seidel sums |
| [`thin_lens_seidel`](#thin_lens_seidel) | Seidel aberrations | Seidel sums |
| [`best_form_shape`](#best_form_shape) | Seidel aberrations | number |
| [`rayleigh_range_m2`](#rayleigh_range_m2) | Gaussian beams | number |
| [`divergence_half_angle_m2`](#divergence_half_angle_m2) | Gaussian beams | number |
| [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) | Transverse modes | number |
| [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) | Transverse modes | number |
| [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) | Transverse modes | Complex |
| [`hermite_gauss_intensity`](#hermite_gauss_intensity) | Transverse modes | number |
| [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) | Transverse modes | Complex |
| [`laguerre_gauss_intensity`](#laguerre_gauss_intensity) | Transverse modes | number |
| [`elliptical_gauss_amplitude`](#elliptical_gauss_amplitude) | Transverse modes | Complex |

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `propagation($distance)`. It is in `Math::RiceMath::Paraxial`. Single precision: `propagation_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap, in your length unit. | Any finite number. A negative number moves the ray backward. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when `distance` is NaN (not a number) or infinite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(propagation);

my $result = propagation(0.5);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0.5
c: 0
d: 1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `thin_lens($focal_length)`. It is in `Math::RiceMath::Paraxial`. Single precision: `thin_lens_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. | Any finite number except 0. A negative number is a diverging lens. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when `focal_length` is 0, NaN or infinite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(thin_lens);

my $result = thin_lens(0.1);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0
c: -10
d: 1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `curved_mirror($curvature)`. It is in `Math::RiceMath::Paraxial`. Single precision: `curved_mirror_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 / length | one divided by the mirror radius, in 1 per your length unit. | Any finite number. 0 is a flat mirror. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when `curvature` is NaN or infinite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(curved_mirror);

my $result = curved_mirror(0.5);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0
c: -1
d: 1
```

**Method:** The slope changes by minus two times the curvature times the height.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `curved_interface($curvature, $index_before, $index_after)`. It is in `Math::RiceMath::Paraxial`. Single precision: `curved_interface_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 / length | one divided by the radius, in 1 per your length unit. | Any finite number. 0 is flat. |
| `index_before` | number | none | refractive index in front of the surface, above 0. | none |
| `index_after` | number | none | refractive index behind the surface, above 0. | none |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when `curvature` is not finite, or an index is not finite or is not above 0. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(curved_interface);

my $result = curved_interface(0.02, 1, 1.5);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0
c: -0.0066666666666666671
d: 0.66666666666666663
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `compose($second, $first)`. It is in `Math::RiceMath::Paraxial`. Single precision: `compose_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | Matrix (hash reference) | none | the matrix of the part that light meets second. | none |
| `first` | Matrix (hash reference) | none | the matrix of the part that light meets first. | All elements are finite. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when an element is not finite, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(compose);

my $result = compose({ a => 1, b => 0, c => -10, d => 1 }, { a => 1, b => 0.2, c => 0, d => 1 });
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0.20000000000000001
c: -10
d: -1
```

**Method:** The two matrices are multiplied, with `second` on the left.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `grin_medium($length, $gradient)`. It is in `Math::RiceMath::Paraxial`. Single precision: `grin_medium_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | length of the rod, in your length unit. | Finite. |
| `gradient` | number | 1 / length | strength of the index change, in 1 per your length unit. | Finite. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(grin_medium);

my $result = grin_medium(0.05, 10);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 0.87758256189037276
b: 0.047942553860420303
c: -4.7942553860420301
d: 0.87758256189037276
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `system_matrix($elements)`. It is in `Math::RiceMath::Paraxial`. Single precision: `system_matrix_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | array reference of Matrix | none | a list of matrices in the order that the light meets them. | Each element is finite. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when an element is not finite, or a product is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(system_matrix);

my $result = system_matrix([ { a => 1, b => 0.2, c => 0, d => 1 }, { a => 1, b => 0, c => -10, d => 1 } ]);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 1
b: 0.20000000000000001
c: -10
d: -1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `trace_ray($m, $ray)`. It is in `Math::RiceMath::Paraxial`. Single precision: `trace_ray_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the system matrix, with finite elements. | none |
| `ray` | Ray (hash reference) | none | the start height, in your length unit, and the start slope, in radians. | Both are finite. |

**Result:** A hash reference of type Ray. Keys: `height`, `slope`. A ray with the new height and slope.

**Errors:**

- `InvalidInput`: it fails when the matrix or the ray is not finite, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(trace_ray);

my $result = trace_ray({ a => 1, b => 0, c => -10, d => 1 }, { height => 0.002, slope => 0.01 });
printf "height: %.17g\n", $result->{height};
printf "slope: %.17g\n", $result->{slope};
```

Printed result:

```text
height: 0.002
slope: -0.01
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `real_refract($curvature, $index_before, $index_after, $ray)`. It is in `Math::RiceMath::Paraxial`. Single precision: `real_refract_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 / length | one divided by the radius, in 1 per your length unit. | Finite. |
| `index_before` | number | none | index before the surface, above 0. | none |
| `index_after` | number | none | index after the surface, above 0. | none |
| `ray` | Ray (hash reference) | none | the height and the tangent of the slope angle. | Both are finite. |

**Result:** A hash reference of type Ray. Keys: `height`, `slope`. A ray after the surface.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(real_refract);

my $result = real_refract(0.02, 1, 1.5, { height => 0.002, slope => 0.01 });
printf "height: %.17g\n", $result->{height};
printf "slope: %.17g\n", $result->{slope};
```

Printed result:

```text
height: 0.0020000001338741809
slope: 0.0066531468181083315
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `real_transfer($distance, $ray)`. It is in `Math::RiceMath::Paraxial`. Single precision: `real_transfer_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap, in your length unit. | Finite. |
| `ray` | Ray (hash reference) | none | the height and the tangent of the slope angle. | Both are finite. |

**Result:** A hash reference of type Ray. Keys: `height`, `slope`. A ray at the end of the gap.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(real_transfer);

my $result = real_transfer(0.1, { height => 0.002, slope => 0.01 });
printf "height: %.17g\n", $result->{height};
printf "slope: %.17g\n", $result->{slope};
```

Printed result:

```text
height: 0.0030000000000000001
slope: 0.01
```

**Method:** The height grows by the tangent of the slope times the distance.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `determinant($m)`. It is in `Math::RiceMath::Paraxial`. Single precision: `determinant_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | a matrix with finite elements. | none |

**Result:** A number. One number.

**Errors:**

- `InvalidInput`: it fails when an element is not finite, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(determinant);

my $result = determinant({ a => 1, b => 0.01, c => -10, d => 0.9 });
printf "%.17g\n", $result;
```

Printed result:

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `rayleigh_range($waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `rayleigh_range_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index of the medium. | Finite and above 0. |

**Result:** A number. The Rayleigh range, in your length unit.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is not above 0, or the result is too large for the number type. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(rayleigh_range);

my $result = rayleigh_range(0.001, 1e-06, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
3.1415926535897936
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `beam_radius($waist_radius, $rayleigh_range, $z)`. It is in `Math::RiceMath::Paraxial`. Single precision: `beam_radius_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius at the waist, in your length unit. | Finite and above 0. |
| `rayleigh_range` | number | none | the Rayleigh range, in the same unit. | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit. | Finite. Positive is after the waist. |

**Result:** A number. The beam radius at `z`, in your length unit.

**Errors:**

- `InvalidInput`: it fails when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(beam_radius);

my $result = beam_radius(0.0005, 0.5, 1.0);
printf "%.17g\n", $result;
```

Printed result:

```text
0.0011180339887498949
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `wavefront_curvature($rayleigh_range, $z)`. It is in `Math::RiceMath::Paraxial`. Single precision: `wavefront_curvature_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit. | Finite. |

**Result:** A number. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:**

- `InvalidInput`: it fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(wavefront_curvature);

my $result = wavefront_curvature(0.5, 1.0);
printf "%.17g\n", $result;
```

Printed result:

```text
0.79999999999999993
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `gouy_phase($rayleigh_range, $z)`. It is in `Math::RiceMath::Paraxial`. Single precision: `gouy_phase_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit. | Finite. |

**Result:** A number. The phase, in radians.

**Errors:**

- `InvalidInput`: it fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(gouy_phase);

my $result = gouy_phase(0.5, 1.0);
printf "%.17g\n", $result;
```

Printed result:

```text
1.1071487177940904
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `divergence_half_angle($waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `divergence_half_angle_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |

**Result:** A number. The half angle, in radians.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is not above 0. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(divergence_half_angle);

my $result = divergence_half_angle(0.0005, 1e-06, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
0.00063661977236758129
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `waist_from_beam($beam_radius, $curvature, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `waist_from_beam_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | number | length | radius at the measured place, in your length unit. | Finite and above 0. |
| `curvature` | number | 1 / length | wave front curvature there, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |

**Result:** A hash reference of type Waist. Keys: `radius`, `position`. A waist: its radius and its distance from the measured place.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is not above 0 where it must be, or the result is too large. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(waist_from_beam);

my $result = waist_from_beam(0.001, 2.0, 1e-06, 1);
printf "radius: %.17g\n", $result->{radius};
printf "position: %.17g\n", $result->{position};
```

Printed result:

```text
radius: 0.00015717672547758981
position: -0.48764773848407111
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `transform_q($m, $q)`. It is in `Math::RiceMath::Paraxial`. Single precision: `transform_q_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the system matrix. | All elements are finite. |
| `q` | Complex (hash reference) | none | the q parameter of the beam before the system, a complex number with finite parts. | The imaginary part must describe a real beam. |

**Result:** A hash reference of type Complex. Keys: `re`, `im`. The q parameter after the system.

**Errors:**

- `InvalidInput`: it fails when an element of `m` or a part of `q` is not finite, or the result has no finite value. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(transform_q);

my $result = transform_q({ a => 1, b => 0, c => -10, d => 1 }, { re => 0, im => 3.14 });
printf "re: %.17g\n", $result->{re};
printf "im: %.17g\n", $result->{im};
```

Printed result:

```text
re: -0.099898678771176141
im: 0.0031814865850693036
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `waist_after_system($m, $waist, $wavelength, $index_in, $index_out)`. It is in `Math::RiceMath::Paraxial`. Single precision: `waist_after_system_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the system matrix. | All elements are finite. |
| `waist` | Waist (hash reference) | none | the waist before the system: its radius and its position. | none |
| `wavelength` | number | length | vacuum wavelength, in your length unit. | Finite and above 0. |
| `index_in` | number | none | index before the system, above 0. | none |
| `index_out` | number | none | index after the system, above 0. | none |

**Result:** A hash reference of type Waist. Keys: `radius`, `position`. The new waist: its radius and its position.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is not above 0 where it must be, or the result has no finite value. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(waist_after_system);

my $result = waist_after_system({ a => 1, b => 0.01, c => -10, d => 0.9 }, { radius => 0.001, position => 0 }, 1e-06, 1, 1);
printf "radius: %.17g\n", $result->{radius};
printf "position: %.17g\n", $result->{position};
```

Printed result:

```text
radius: 3.1817934781362888e-05
position: 0.099908885712362394
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `mode_overlap($q1, $q2)`. It is in `Math::RiceMath::Paraxial`. Single precision: `mode_overlap_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | Complex (hash reference) | none | the q parameter of the first beam. | none |
| `q2` | Complex (hash reference) | none | the q parameter of the second beam. | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

**Result:** A number. A number from 0 to 1. A value of 1 means a perfect fit.

**Errors:**

- `InvalidInput`: it fails when `q1` or `q2` is not valid, or the result is too large. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(mode_overlap);

my $result = mode_overlap({ re => 0, im => 0.5 }, { re => 0.1, im => 0.6 });
printf "%.17g\n", $result;
```

Printed result:

```text
0.98360655737704894
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `mode_matching_distances($waist_in, $waist_out, $focal_length, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `mode_matching_distances_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | number | length | radius of the first waist, in your length unit. | Above 0. |
| `waist_out` | number | none | radius of the wanted waist, in the same unit. | Above 0. |
| `focal_length` | number | none | focal length of the lens, in the same unit. | Above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Above 0. |
| `index` | number | none | refractive index. | Above 0. |

**Result:** An array reference of two numbers. Two distances: from the first waist to the lens, and from the lens to the new waist.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is not above 0, or the focal length is too short for this pair of waists. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(mode_matching_distances);

my $result = mode_matching_distances(0.0003, 0.0005, 1.0, 1e-06, 1);
printf "%.17g %.17g\n", $result->[0], $result->[1];
```

Printed result:

```text
1.5292033676680226 2.4700093546333957
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `g_parameter($length, $curvature)`. It is in `Math::RiceMath::Paraxial`. Single precision: `g_parameter_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature` | number | 1 / length | mirror curvature, in 1 per your length unit. | Finite. |

**Result:** A number. The g number.

**Errors:**

- `InvalidInput`: it fails when `length` is not finite or not above 0, or `curvature` is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(g_parameter);

my $result = g_parameter(0.5, 1.0);
printf "%.17g\n", $result;
```

Printed result:

```text
0.5
```

**Method:** One minus the length times the curvature.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `cavity_waist($length, $curvature_1, $curvature_2, $wavelength)`. It is in `Math::RiceMath::Paraxial`. Single precision: `cavity_waist_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1 / length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1 / length | curvature of the second mirror, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | wavelength in the cavity, in the same length unit. | Finite and above 0. |

**Result:** A hash reference of type Waist. Keys: `radius`, `position`. A waist: its radius and its distance from the first mirror.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or the cavity is not stable and has no steady beam. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(cavity_waist);

my $result = cavity_waist(0.5, 1.0, 1.0, 1e-06);
printf "radius: %.17g\n", $result->{radius};
printf "position: %.17g\n", $result->{position};
```

Printed result:

```text
radius: 0.00037125762464284553
position: 0.25
```

**Method:** The waist comes from the g numbers of the two mirrors.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `mirror_spot_radii($length, $curvature_1, $curvature_2, $wavelength)`. It is in `Math::RiceMath::Paraxial`. Single precision: `mirror_spot_radii_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1 / length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1 / length | curvature of the second mirror, in 1 per your length unit. | Finite. |
| `wavelength` | number | length | wavelength in the cavity, in the same length unit. | Finite and above 0. |

**Result:** An array reference of two numbers. Two radii: on the first mirror and on the second mirror.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or the cavity is not stable. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(mirror_spot_radii);

my $result = mirror_spot_radii(0.5, 1, 1, 1e-06);
printf "%.17g %.17g\n", $result->[0], $result->[1];
```

Printed result:

```text
0.00042869137905249586 0.00042869137905249586
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `gouy_phase_one_pass($length, $curvature_1, $curvature_2)`. It is in `Math::RiceMath::Paraxial`. Single precision: `gouy_phase_one_pass_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors, in your length unit. | Finite and above 0. |
| `curvature_1` | number | 1 / length | curvature of the first mirror, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1 / length | curvature of the second mirror, in 1 per your length unit. | Finite. |

**Result:** A number. The phase, in radians.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or the cavity is not stable. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(gouy_phase_one_pass);

my $result = gouy_phase_one_pass(0.5, 1.0, 1.0);
printf "%.17g\n", $result;
```

Printed result:

```text
1.0471975511965976
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `round_trip_stability($m)`. It is in `Math::RiceMath::Paraxial`. Single precision: `round_trip_stability_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the matrix of one full round trip. | All elements are finite. |

**Result:** A number. A number. The cavity is stable when its size is below 1.

**Errors:**

- `InvalidInput`: it fails when an element of `m` is not finite, or the result is too large. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(round_trip_stability);

my $result = round_trip_stability({ a => 0.5, b => 1, c => -0.5, d => 1 });
printf "%.17g\n", $result;
```

Printed result:

```text
0.75
```

**Method:** Half of the sum of A and D of the round trip matrix.

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `round_trip_q($m)`. It is in `Math::RiceMath::Paraxial`. Single precision: `round_trip_q_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the matrix of one full round trip. | All elements are finite. |

**Result:** A hash reference of type Complex. Keys: `re`, `im`. The q parameter of the repeating beam, a complex number.

**Errors:**

- `InvalidInput`: it fails when an element of `m` is not finite, or the cavity is not stable. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(round_trip_q);

my $result = round_trip_q({ a => 0.5, b => 1, c => -0.5, d => 1 });
printf "re: %.17g\n", $result->{re};
printf "im: %.17g\n", $result->{im};
```

Printed result:

```text
re: 0.49999999999999989
im: 1.3228756555322951
```

**Method:** The q law is set equal to q, and the result is solved for q.

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `round_trip_gouy($m)`. It is in `Math::RiceMath::Paraxial`. Single precision: `round_trip_gouy_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the matrix of one full round trip. | All elements are finite. |

**Result:** A number. The phase, in radians.

**Errors:**

- `InvalidInput`: it fails when an element of `m` is not finite, or the cavity is not stable. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(round_trip_gouy);

my $result = round_trip_gouy({ a => 0.5, b => 1, c => -0.5, d => 1 });
printf "%.17g\n", $result;
```

Printed result:

```text
0.72273424781341555
```

**Method:** The arc cosine of half of the sum of A and D.

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `thick_lens_matrix($curvature_1, $curvature_2, $thickness, $lens_index, $medium_index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `thick_lens_matrix_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1 / length | curvature of the first face, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1 / length | curvature of the second face, in 1 per your length unit. | Finite. |
| `thickness` | number | length | thickness on the axis, in your length unit. | Finite. |
| `lens_index` | number | none | index of the glass, above 0. | none |
| `medium_index` | number | none | index around the lens, above 0. | none |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or an element of the result is too large. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(thick_lens_matrix);

my $result = thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 0.99996666666666667
b: 0.0033333333333333335
c: -0.019999666666666666
d: 0.99996666666666667
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `thick_lens_focal_length($curvature_1, $curvature_2, $thickness, $lens_index, $medium_index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `thick_lens_focal_length_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1 / length | curvature of the first face, in 1 per your length unit. | Finite. |
| `curvature_2` | number | 1 / length | curvature of the second face, in 1 per your length unit. | Finite. |
| `thickness` | number | length | thickness on the axis, in your length unit. | Finite. |
| `lens_index` | number | none | index of the glass, above 0. | none |
| `medium_index` | number | none | index around the lens, above 0. | none |

**Result:** A number. The focal length, in your length unit.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(thick_lens_focal_length);

my $result = thick_lens_focal_length(0.02, -0.02, 0.005, 1.5, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
50.000833347222454
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `thin_lens_image($focal_length, $object_distance)`. It is in `Math::RiceMath::Paraxial`. Single precision: `thin_lens_image_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. | Finite and not 0. |
| `object_distance` | number | none | distance from the object to the lens, in the same unit. | Finite. |

**Result:** A hash reference of type Image. Keys: `distance`, `magnification`. An image: its distance behind the lens and its magnification.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(thin_lens_image);

my $result = thin_lens_image(0.1, 0.3);
printf "distance: %.17g\n", $result->{distance};
printf "magnification: %.17g\n", $result->{magnification};
```

Printed result:

```text
distance: 0.15000000000000002
magnification: -0.50000000000000011
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `abbe_number($index_d, $index_f, $index_c)`. It is in `Math::RiceMath::Paraxial`. Single precision: `abbe_number_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | number | none | index at the yellow d line. | Finite and above 0. |
| `index_f` | number | none | index at the blue F line. | Finite and above 0. |
| `index_c` | number | none | index at the red C line. | Finite and above 0, and not equal to `index_f`. |

**Result:** A number. The Abbe number. A high number means little colour spread.

**Errors:**

- `InvalidInput`: it fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(abbe_number);

my $result = abbe_number(1.5168, 1.5224, 1.5143);
printf "%.17g\n", $result;
```

Printed result:

```text
63.80246913580249
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `partial_dispersion($index_short, $index_long, $index_f, $index_c)`. It is in `Math::RiceMath::Paraxial`. Single precision: `partial_dispersion_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | number | none | index at the shorter wavelength. | Finite and above 0. |
| `index_long` | number | none | index at the longer wavelength. | Finite and above 0. |
| `index_f` | number | none | index at the F line. | Finite and above 0. |
| `index_c` | number | none | index at the C line. | Finite and above 0, and not equal to `index_f`. |

**Result:** A number. The partial dispersion, a number without a unit.

**Errors:**

- `InvalidInput`: it fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(partial_dispersion);

my $result = partial_dispersion(1.53, 1.5168, 1.5224, 1.5143);
printf "%.17g\n", $result;
```

Printed result:

```text
1.6296296296296429
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `axial_colour($focal_length, $abbe)`. It is in `Math::RiceMath::Paraxial`. Single precision: `axial_colour_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length, in your length unit. | Finite and not 0. |
| `abbe` | number | none | Abbe number of the glass. | Finite and not 0. |

**Result:** A number. The focus shift, in your length unit.

**Errors:**

- `InvalidInput`: it fails when an input is not finite or is 0, or the result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(axial_colour);

my $result = axial_colour(0.1, 64.17);
printf "%.17g\n", $result;
```

Printed result:

```text
0.0015583606046439148
```

**Method:** The focal length divided by the Abbe number.

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `secondary_spectrum($focal_length, $partial_1, $abbe_1, $partial_2, $abbe_2)`. It is in `Math::RiceMath::Paraxial`. Single precision: `secondary_spectrum_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length of the pair, in your length unit. | Finite and not 0. |
| `partial_1` | number | none | partial dispersion of the first glass. | Finite. |
| `abbe_1` | number | none | Abbe number of the first glass. | Finite and not 0. |
| `partial_2` | number | none | partial dispersion of the second glass. | Finite. |
| `abbe_2` | number | none | Abbe number of the second glass. | Finite, not 0 and not equal to `abbe_1`. |

**Result:** A number. The focus shift that stays, in your length unit.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, the two Abbe numbers are equal, or the result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(secondary_spectrum);

my $result = secondary_spectrum(0.1, 0.5349, 64.17, 0.5625, 36.37);
printf "%.17g\n", $result;
```

Printed result:

```text
-9.9280575539568191e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `cardinal_points($m, $index_in, $index_out)`. It is in `Math::RiceMath::Paraxial`. Single precision: `cardinal_points_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the system matrix. | All elements are finite. |
| `index_in` | number | none | index in front of the system. | Finite and above 0. |
| `index_out` | number | none | index behind the system. | Finite and above 0. |

**Result:** A hash reference of type Cardinal points. Keys: `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point`. The power and the places of the focal, principal and nodal points.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or the system has no power (an afocal system has no finite points). Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(cardinal_points);

my $result = cardinal_points({ a => 1, b => 0.01, c => -10, d => 0.9 }, 1, 1);
printf "power: %.17g\n", $result->{power};
printf "front_focal_point: %.17g\n", $result->{front_focal_point};
printf "back_focal_point: %.17g\n", $result->{back_focal_point};
printf "front_principal_point: %.17g\n", $result->{front_principal_point};
printf "back_principal_point: %.17g\n", $result->{back_principal_point};
printf "front_nodal_point: %.17g\n", $result->{front_nodal_point};
printf "back_nodal_point: %.17g\n", $result->{back_nodal_point};
```

Printed result:

```text
power: 10
front_focal_point: -0.089999999999999997
back_focal_point: 0.10000000000000001
front_principal_point: 0.0099999999999999985
back_principal_point: -0
front_nodal_point: 0.0099999999999999985
back_nodal_point: -0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `system_image($m, $object_distance)`. It is in `Math::RiceMath::Paraxial`. Single precision: `system_image_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix (hash reference) | none | the system matrix, from the object plane to the image plane. | All elements are finite. |
| `object_distance` | number | length | distance from the front of the system to the object, in your length unit. | Finite. |

**Result:** A hash reference of type Image. Keys: `distance`, `magnification`. An image: its distance and its magnification.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, or the image is at infinity. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(system_image);

my $result = system_image({ a => 1, b => 0, c => -10, d => 1 }, 0.3);
printf "distance: %.17g\n", $result->{distance};
printf "magnification: %.17g\n", $result->{magnification};
```

Printed result:

```text
distance: 0.14999999999999999
magnification: -0.5
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `matrix_from_cardinal($power, $front_principal_point, $back_principal_point, $index_in, $index_out)`. It is in `Math::RiceMath::Paraxial`. Single precision: `matrix_from_cardinal_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1 / length | the power of the system, in 1 per your length unit. | Finite and not 0. |
| `front_principal_point` | number | length | place of the front principal point, in your length unit. | Finite. |
| `back_principal_point` | number | none | place of the back principal point, in the same unit. | Finite. |
| `index_in` | number | none | index in front. | Finite and above 0. |
| `index_out` | number | none | index behind. | Finite and above 0. |

**Result:** A hash reference of type Matrix. Keys: `a`, `b`, `c`, `d`. A ray matrix.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, the power is 0, or a result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(matrix_from_cardinal);

my $result = matrix_from_cardinal(10, 0.001, -0.001, 1, 1);
printf "a: %.17g\n", $result->{a};
printf "b: %.17g\n", $result->{b};
printf "c: %.17g\n", $result->{c};
printf "d: %.17g\n", $result->{d};
```

Printed result:

```text
a: 0.98999999999999999
b: 0.0019900000000000031
c: -10
d: 0.98999999999999999
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `surface_seidel($curvature, $index_before, $index_after, $marginal, $chief)`. It is in `Math::RiceMath::Paraxial`. Single precision: `surface_seidel_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 / length | curvature of the surface, in 1 per your length unit. | Finite. |
| `index_before` | number | none | index before the surface, above 0. | none |
| `index_after` | number | none | index after the surface, above 0. | none |
| `marginal` | Ray (hash reference) | none | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. | Finite. |
| `chief` | Ray (hash reference) | none | the chief ray (a ray through the centre of the opening), as height and slope. | Finite. |

**Result:** A hash reference of type Seidel sums. Keys: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`. The five Seidel sums for the surface.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, an index is not above 0, or a sum is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(surface_seidel);

my $result = surface_seidel(0.02, 1, 1.5, { height => 0.002, slope => 0.01 }, { height => -0.002, slope => 0.05 });
printf "spherical: %.17g\n", $result->{spherical};
printf "coma: %.17g\n", $result->{coma};
printf "astigmatism: %.17g\n", $result->{astigmatism};
printf "petzval: %.17g\n", $result->{petzval};
printf "distortion: %.17g\n", $result->{distortion};
```

Printed result:

```text
spherical: 1.1218098062222222e-09
coma: 5.5822328604444445e-09
astigmatism: 2.7777724472888896e-08
petzval: 9.5999999999999992e-11
distortion: 1.3870231819377783e-07
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `stop_shift_seidel($sums, $e)`. It is in `Math::RiceMath::Paraxial`. Single precision: `stop_shift_seidel_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | Seidel sums (hash reference) | none | the five Seidel sums for the first stop place. | Finite. |
| `e` | number | none | the stop shift, a number without a unit. | Finite. |

**Result:** A hash reference of type Seidel sums. Keys: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`. The five Seidel sums for the new stop place.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, or a result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(stop_shift_seidel);

my $result = stop_shift_seidel({ spherical => 0.001, coma => 0.0005, astigmatism => 0.0002, petzval => 0.0003, distortion => 0.0001 }, 0.5);
printf "spherical: %.17g\n", $result->{spherical};
printf "coma: %.17g\n", $result->{coma};
printf "astigmatism: %.17g\n", $result->{astigmatism};
printf "petzval: %.17g\n", $result->{petzval};
printf "distortion: %.17g\n", $result->{distortion};
```

Printed result:

```text
spherical: 0.001
coma: 0.001
astigmatism: 0.00095
petzval: 0.00029999999999999997
distortion: 0.0010500000000000002
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `thin_lens_seidel($power, $lens_index, $shape, $position, $height, $lagrange)`. It is in `Math::RiceMath::Paraxial`. Single precision: `thin_lens_seidel_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1 / length | power of the lens, in 1 per your length unit. | Finite and not 0. |
| `lens_index` | number | none | index of the glass. | Finite and above 1. |
| `shape` | number | none | the shape factor of the lens. | Finite. |
| `position` | number | none | the object position factor. | Finite. |
| `height` | number | length | marginal ray height at the lens, in your length unit. | Finite. |
| `lagrange` | number | none | the Lagrange invariant of the system. | Finite. |

**Result:** A hash reference of type Seidel sums. Keys: `spherical`, `coma`, `astigmatism`, `petzval`, `distortion`. The five Seidel sums for the lens.

**Errors:**

- `InvalidInput`: it fails when an input is not valid, or a sum is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(thin_lens_seidel);

my $result = thin_lens_seidel(10, 1.5, 0.5, 0, 0.01, 0.001);
printf "spherical: %.17g\n", $result->{spherical};
printf "coma: %.17g\n", $result->{coma};
printf "astigmatism: %.17g\n", $result->{astigmatism};
printf "petzval: %.17g\n", $result->{petzval};
printf "distortion: %.17g\n", $result->{distortion};
```

Printed result:

```text
spherical: 2.8333333333333332e-05
coma: 8.3333333333333337e-06
astigmatism: 9.9999999999999991e-06
petzval: 6.6666666666666658e-06
distortion: 0
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `best_form_shape($lens_index, $position)`. It is in `Math::RiceMath::Paraxial`. Single precision: `best_form_shape_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | number | none | index of the glass. | Finite and above 1. |
| `position` | number | none | the object position factor. | Finite. |

**Result:** A number. The shape factor of the best lens.

**Errors:**

- `InvalidInput`: it fails when an input is not finite, `lens_index` is not above 1, or the result is not finite. Read `field` to see which input to correct.
- `NoValue`: the result has no finite value. Use smaller or other inputs.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(best_form_shape);

my $result = best_form_shape(1.5, 0);
printf "%.17g\n", $result;
```

Printed result:

```text
-0
```

**Method:** The shape that sets the spherical sum to its smallest value.

### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `rayleigh_range_m2($waist_radius, $wavelength, $index, $m2)`. It is in `Math::RiceMath::Paraxial`. Single precision: `rayleigh_range_m2_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |
| `m2` | number | none | the M squared value of the beam. | Finite and at least 1. |

**Result:** A number. The Rayleigh range, in your length unit.

**Errors:**

- `InvalidInput`: it fails when `waist_radius`, `wavelength` or `index` is not finite or not above 0, or `m2` is below 1. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(rayleigh_range_m2);

my $result = rayleigh_range_m2(0.001, 1e-06, 1, 2);
printf "%.17g\n", $result;
```

Printed result:

```text
1.5707963267948968
```

**Method:** The ideal Rayleigh range divided by `m2`.

### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `divergence_half_angle_m2($waist_radius, $wavelength, $index, $m2)`. It is in `Math::RiceMath::Paraxial`. Single precision: `divergence_half_angle_m2_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist, in your length unit. | Finite and above 0. |
| `wavelength` | number | length | vacuum wavelength, in the same unit. | Finite and above 0. |
| `index` | number | none | refractive index. | Finite and above 0. |
| `m2` | number | none | the M squared value of the beam. | Finite and at least 1. |

**Result:** A number. The half angle, in radians.

**Errors:**

- `InvalidInput`: it fails when `waist_radius`, `wavelength` or `index` is not finite or not above 0, or `m2` is below 1. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(divergence_half_angle_m2);

my $result = divergence_half_angle_m2(0.0005, 1e-06, 1, 2);
printf "%.17g\n", $result;
```

Printed result:

```text
0.0012732395447351626
```

**Method:** The ideal half angle multiplied by `m2`.

### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `gouy_phase_hermite_gauss($rayleigh_range, $z, $m, $n)`. It is in `Math::RiceMath::Paraxial`. Single precision: `gouy_phase_hermite_gauss_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | length | distance from the waist, in the same unit. | Finite. |
| `m` | number | count | the order of the mode in x. | A whole number from 0 up. |
| `n` | number | count | the order of the mode in y. | A whole number from 0 up. |

**Result:** A number. The Gouy phase, in radians.

**Errors:**

- `InvalidInput`: it fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(gouy_phase_hermite_gauss);

my $result = gouy_phase_hermite_gauss(0.5, 1.0, 2, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
4.4285948711763616
```

**Method:** The sum of the two orders plus 1, multiplied by the arc tangent of z divided by the Rayleigh range.

### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `gouy_phase_laguerre_gauss($rayleigh_range, $z, $p, $l)`. It is in `Math::RiceMath::Paraxial`. Single precision: `gouy_phase_laguerre_gauss_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range, in your length unit. | Finite and above 0. |
| `z` | number | length | distance from the waist, in the same unit. | Finite. |
| `p` | number | count | the radial order of the mode. | A whole number from 0 up. |
| `l` | number | count | the azimuthal order of the mode. | A whole number; it can be negative. |

**Result:** A number. The Gouy phase, in radians.

**Errors:**

- `InvalidInput`: it fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(gouy_phase_laguerre_gauss);

my $result = gouy_phase_laguerre_gauss(0.5, 1.0, 1, 2);
printf "%.17g\n", $result;
```

Printed result:

```text
5.535743588970452
```

**Method:** Twice `p` plus the absolute value of `l` plus 1, multiplied by the arc tangent of z divided by the Rayleigh range.

### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Call:** `hermite_gauss_amplitude($l, $m, $x, $y, $z, $waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `hermite_gauss_amplitude_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | Integer | none | the order of the mode along x (the azimuthal order for Laguerre-Gauss). | A whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). |
| `m` | Integer | none | the order of the mode along y. | A whole number from 0 to 10000. |
| `x` | Number | length | the position along x. | Finite. |
| `y` | Number | length | the position along y. | Finite. |
| `z` | Number | length | the position along the axis. | Finite. |
| `waist_radius` | Number | length | the radius of the waist. | Finite and greater than 0. |
| `wavelength` | Number | length | the wavelength in vacuum. | Finite and greater than 0. |
| `index` | Number | none | the refractive index of the medium. | Finite and greater than 0. |

**Result:** A hash reference of type Complex. Keys: `re`, `im`. The field; the total power is 1, so the unit is 1/length.

**Errors:**

- `InvalidInput`: it fails when an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(hermite_gauss_amplitude);

my $result = hermite_gauss_amplitude(0, 0, 0, 0, 0, 0.001, 9.9999999999999995e-07, 1);
printf "re: %.17g\n", $result->{re};
printf "im: %.17g\n", $result->{im};
```

Printed result:

```text
re: 797.88456080286528
im: 0
```

**Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Call:** `hermite_gauss_intensity($l, $m, $x, $y, $z, $waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `hermite_gauss_intensity_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `l` | Integer | none | the order of the mode along x (the azimuthal order for Laguerre-Gauss). | A whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). |
| `m` | Integer | none | the order of the mode along y. | A whole number from 0 to 10000. |
| `x` | Number | length | the position along x. | Finite. |
| `y` | Number | length | the position along y. | Finite. |
| `z` | Number | length | the position along the axis. | Finite. |
| `waist_radius` | Number | length | the radius of the waist. | Finite and greater than 0. |
| `wavelength` | Number | length | the wavelength in vacuum. | Finite and greater than 0. |
| `index` | Number | none | the refractive index of the medium. | Finite and greater than 0. |

**Result:** A number. The intensity, in 1/length squared.

**Errors:**

- `InvalidInput`: it fails when an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(hermite_gauss_intensity);

my $result = hermite_gauss_intensity(0, 0, 0, 0, 0, 0.001, 9.9999999999999995e-07, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
636619.77236758126
```

**Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Call:** `laguerre_gauss_amplitude($p, $l, $r, $phi, $z, $waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `laguerre_gauss_amplitude_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | Integer | none | the radial order of the mode. | A whole number from 0 to 10000. |
| `l` | Integer | none | the order of the mode along x (the azimuthal order for Laguerre-Gauss). | A whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). |
| `r` | Number | length | the distance from the axis. | Finite and not less than 0. |
| `phi` | Number | radian | the angle around the axis. | Finite. |
| `z` | Number | length | the position along the axis. | Finite. |
| `waist_radius` | Number | length | the radius of the waist. | Finite and greater than 0. |
| `wavelength` | Number | length | the wavelength in vacuum. | Finite and greater than 0. |
| `index` | Number | none | the refractive index of the medium. | Finite and greater than 0. |

**Result:** A hash reference of type Complex. Keys: `re`, `im`. The field; the total power is 1, so the unit is 1/length.

**Errors:**

- `InvalidInput`: it fails when an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(laguerre_gauss_amplitude);

my $result = laguerre_gauss_amplitude(0, 0, 0, 0, 0, 0.001, 9.9999999999999995e-07, 1);
printf "re: %.17g\n", $result->{re};
printf "im: %.17g\n", $result->{im};
```

Printed result:

```text
re: 797.88456080286539
im: 0
```

**Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Call:** `laguerre_gauss_intensity($p, $l, $r, $phi, $z, $waist_radius, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `laguerre_gauss_intensity_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | Integer | none | the radial order of the mode. | A whole number from 0 to 10000. |
| `l` | Integer | none | the order of the mode along x (the azimuthal order for Laguerre-Gauss). | A whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). |
| `r` | Number | length | the distance from the axis. | Finite and not less than 0. |
| `phi` | Number | radian | the angle around the axis. | Finite. |
| `z` | Number | length | the position along the axis. | Finite. |
| `waist_radius` | Number | length | the radius of the waist. | Finite and greater than 0. |
| `wavelength` | Number | length | the wavelength in vacuum. | Finite and greater than 0. |
| `index` | Number | none | the refractive index of the medium. | Finite and greater than 0. |

**Result:** A number. The intensity, in 1/length squared.

**Errors:**

- `InvalidInput`: it fails when an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(laguerre_gauss_intensity);

my $result = laguerre_gauss_intensity(0, 0, 0, 0, 0, 0.001, 9.9999999999999995e-07, 1);
printf "%.17g\n", $result;
```

Printed result:

```text
636619.77236758138
```

**Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Call:** `elliptical_gauss_amplitude($x, $y, $z, $waist_x, $waist_y, $z0_x, $z0_y, $wavelength, $index)`. It is in `Math::RiceMath::Paraxial`. Single precision: `elliptical_gauss_amplitude_f32` with the same arguments. It converts the inputs to binary32 and returns the result as a Perl number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Number | length | the position along x. | Finite. |
| `y` | Number | length | the position along y. | Finite. |
| `z` | Number | length | the position along the axis. | Finite. |
| `waist_x` | Number | length | the waist radius along x. | Finite and greater than 0. |
| `waist_y` | Number | length | the waist radius along y. | Finite and greater than 0. |
| `z0_x` | Number | length | the position of the waist along x. | Finite. |
| `z0_y` | Number | length | the position of the waist along y. | Finite. |
| `wavelength` | Number | length | the wavelength in vacuum. | Finite and greater than 0. |
| `index` | Number | none | the refractive index of the medium. | Finite and greater than 0. |

**Result:** A hash reference of type Complex. Keys: `re`, `im`. The field; the total power is 1, so the unit is 1/length.

**Errors:**

- `InvalidInput`: it fails when an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Read `field` to see which input to correct.

**Example:**

```perl
use Math::RiceMath::Paraxial qw(elliptical_gauss_amplitude);

my $result = elliptical_gauss_amplitude(0.001, 0.001, 1, 0.001, 0.002, 0, 0, 9.9999999999999995e-07, 1);
printf "re: %.17g\n", $result->{re};
printf "im: %.17g\n", $result->{im};
```

Printed result:

```text
re: 171.85132076718781
im: -19.851367815714212
```

**Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

## Errors

Catch errors with `eval`. Save `$@` at once, because a later call can change it. Check the class with `->isa`. A native failure throws an object of a subclass of `Math::RiceMath::Paraxial::Error`:

| Class | Meaning |
|---|---|
| `Math::RiceMath::Paraxial::Error::InvalidInput` | An input is outside its domain. |
| `Math::RiceMath::Paraxial::Error::NoValue` | The inputs have no finite result. |
| `Math::RiceMath::Paraxial::Error::NullPointer` | A required C pointer is null. |
| `Math::RiceMath::Paraxial::Error::Panic` | The C boundary caught a panic. |
| `Math::RiceMath::Paraxial::Error::UnknownError` | An unknown native error. |
| `Math::RiceMath::Paraxial::Error::LibraryNotFound` | The shared library could not be loaded. |

The exception object has these methods:

- `status`: the full C status code.
- `kind`: the low byte of the status code.
- `kind_name`: the name of the kind, for example `invalid_input`.
- `position`: the zero-based index of the C argument, or undef. It can differ from the Perl argument position, because Perl handles outputs and lengths.
- `field`: the name of the input field that is wrong.
- `reason`: a short text that tells what is wrong.
- `expected`, `found`, `index`, `expected_value`, `found_value`: more detail. Each one is undef when the call gives no such detail.

Each call has its own detail record. A later call does not change an exception that you hold. The text form of the object joins kind name, field and reason with colons. `LibraryNotFound` has a `reason` and no native status. A wrong number of arguments or a wrong Perl structure can also raise an ordinary Perl error.

`system_matrix` takes at most 64 matrices. For more, it throws `InvalidInput` with field `elements_len`. An empty array gives the identity matrix.

## Number types

- A number is a Perl number. Calls without a suffix compute in binary64 (double precision).
- A call with the suffix `_f32` converts the inputs to binary32 (single precision) and returns the result as a Perl number.

- A structure is a hash reference. The function does not change an input. The result is a new hash.
- A pair of numbers is an array reference, also in list context.
- Use one length unit for all lengths, the vacuum wavelength, inverse length for curvature and radians for angles. Light moves along increasing z. Mirrors are unfolded.

| Record | Hash keys |
|---|---|
| Matrix | `a`, `b`, `c`, `d` |
| Ray | `height`, `slope` |
| Complex | `re`, `im` |
| Waist | `radius`, `position` |
| Image | `distance`, `magnification` |
| Cardinal points | `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` |
| Seidel sums | `spherical`, `coma`, `astigmatism`, `petzval`, `distortion` |

`compose(second, first)` applies `first` before `second`. `system_matrix` takes the matrices in the order that the light meets them.

## Accuracy

The test suite compares every function with values from an independent calculation made with high-precision arithmetic. It also compares the Perl results, bit by bit, with the results of the Rust code for the same inputs. The Perl module adds no rounding of its own. The largest errors for each function are in the validation report: https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json

## Measured inputs

A measured input is a hash reference `{ value => ..., std_dev => ... }`: a number and the standard deviation of its error. Put it in place of a plain number, in the same argument order, in the function with the same name. Plain numbers in the same call are exact. This holds for every double-precision function that takes numbers or records, except `system_matrix` and the `_f32` functions, which take plain numbers only.

Side by side. The first call is plain and does not change. The second call has a measured focal length:

```perl
use Math::RiceMath::Paraxial qw(thin_lens);

my $plain    = thin_lens(0.1);
my $measured = thin_lens( { value => 0.1, std_dev => 0.001 } );

printf "plain c: %g\n", $plain->{c};
printf "measured c: %g +/- %g\n", $measured->{value}{c}, $measured->{std_dev}{c};
```

Printed result:

```text
plain c: -10
measured c: -10 +/- 0.1
```

Plain calls do not change: a call with only plain numbers returns the same result as before. A call with a measured input returns a hash reference with these keys:

- `value`: the result, in the same shape as the plain result.
- `std_dev`: the standard deviation of each part of the result, in the same shape.
- `gradient`: an array of rows, one row for each output, with the partial derivatives in argument order.
- `unavailable`: a hash from output name to the reason, for an output that a jump near a limit made unavailable. That output is `undef` in `value` and `std_dev`. If no output is left, the call throws an exception.
- `near_limit`: a list of texts for inputs that are within two standard deviations of a limit. The call also writes each text with `carp`.

The function treats the measured inputs as independent. If two inputs are correlated, use the gradient and your own correlation. The variance is the sum over all pairs of input `i` and input `j` of `gradient[i] * gradient[j] * correlation[i][j] * std_dev[i] * std_dev[j]`:

```perl
use Math::RiceMath::Paraxial qw(thin_lens_image);

my $r = thin_lens_image( { value => 0.1, std_dev => 0.001 }, { value => 0.2, std_dev => 0.001 } );
my @g = @{ $r->{gradient}[0] };    # the image distance, by focal length and object distance
my @s = ( 0.001, 0.001 );
my $independent = sqrt( ( $g[0] * $s[0] )**2 + ( $g[1] * $s[1] )**2 );
my $correlated  = abs( $g[0] * $s[0] + $g[1] * $s[1] );    # correlation 1
printf "independent: %.3g\n", $independent;
printf "correlation 1: %.3g\n", $correlated;
```

Printed result:

```text
independent: 0.00412
correlation 1: 0.003
```

A RiceMath Uncertain object is an error, because it loses the correlation between inputs. A negative, infinite or NaN `std_dev` is an error that names `std_dev`.

## Release notes

- **0.1.1 (2026-12-12):** the Perl module is in this repository. It is on CPAN now: install it with `cpanm Math::RiceMath::Paraxial`, or build it from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08):** first release of the library on crates.io. It has 25 functions, in `f32` and `f64`.

The full list of changes is in the [CHANGELOG](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

FFI::Platypus calls the shared C library without a separate Perl extension. The Rust core computes the optics. Perl converts the inputs and copies the results and the error details. See the [C API](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) for the ABI and the build modes.

The functions `achromat_powers`, `matrix_power` and `system_seidel` have no Perl binding. The same is true of their `_f32` twins.

### Lint and tests

Run the repository gate from its root:

```sh
nice -n 10 tools/gate.sh
```

The Perl gate steps compile all `.pm`, `.t`, `.pl` and `Makefile.PL` files with
`perl -c`, run `podchecker` on modules, run `perlcritic` at severity 3 with
`perl/.perlcriticrc`, and compare `perltidy -st` output using `perl/.perltidyrc`.
An allowed lint exception has the form
`## no critic (Policy::Name) -- reason`, scoped to the smallest needed region.
Optional lint tools are skipped with a reason when unavailable.

When FFI::Platypus and Test2::V0 are installed, the gate builds the C library
and native Rust fixture-result stream, then runs `prove -I perl/lib -r perl/t`
with `RICEMATH_PARAXIAL_LIB` and `RICEMATH_PARAXIAL_RESULTS` set to those files.
The replay tests compare native result bits, error codes and detail fields.
`20-docs.t` compares the script, every output line and all exported names with
this document. It also runs each example of this page and compares its printed result with the block after it. `21-dist.t` copies `perl/` to a temporary directory outside the
repository and checks `perl Makefile.PL`, `make distcheck` and `make dist`,
including one resulting tarball and no new files in the repository. It skips
with a reason if `make` is missing. No CPAN upload is performed.


### Checked script

The checked script is [perl/examples/example.pl](https://github.com/ricemath/ricemath-paraxial/blob/main/perl/examples/example.pl). It calls matrix, Gaussian beam, q law, cavity and lens functions, then catches an invalid input.

```perl
#!/usr/bin/env perl
# Copyright (c) 2026 Kevin J. Rice
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Paraxial qw(cavity_waist rayleigh_range thin_lens thin_lens_image transform_q);

my $matrix = thin_lens(0.1);
printf "thin_lens c: %.17g\n", $matrix->{c};

my $range = rayleigh_range( 0.001, 1e-6, 1 );
printf "rayleigh_range: %.17g\n", $range;

my $q = transform_q( $matrix, { re => 0, im => $range } );
printf "transform_q: %.17g %.17g\n", $q->{re}, $q->{im};

my $waist = cavity_waist( 1, 1, 1, 1e-6 );
printf "cavity_waist: %.17g %.17g\n", $waist->{radius}, $waist->{position};

my $image = thin_lens_image( 0.1, 0.3 );
printf "thin_lens_image: %.17g %.17g\n", $image->{distance}, $image->{magnification};

my $invalid = 'Math::RiceMath::Paraxial::Error::InvalidInput';
my $caught  = eval { thin_lens(0); 1 } ? undef : $EVAL_ERROR;
if ( !ref $caught || !$caught->isa($invalid) ) {
    croak 'thin_lens did not raise InvalidInput';
}
printf "thin_lens error: %d %d %s %s\n", $caught->status, $caught->kind, $caught->kind_name,
    $caught->field;

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
thin_lens c: -10
rayleigh_range: 3.1415926535897936
transform_q: -0.099898781372269346 0.0031798769728506445
cavity_waist: 0.00039894228040143265 0.5
thin_lens_image: 0.15000000000000002 -0.50000000000000011
thin_lens error: 257 1 invalid_input focal_length
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
