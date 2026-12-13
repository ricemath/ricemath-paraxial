# Math::RiceMath::Paraxial, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This page is for Perl. The Perl module is `Math::RiceMath::Paraxial`, version 0.1.1.

## Install

The module is in this repository. It is not on CPAN. You build the shared C library from a checkout, then you load the module.

- Perl 5.20 or newer.
- [FFI::Platypus](https://metacpan.org/pod/FFI::Platypus) 2.00 or newer. This is the only runtime dependency. Install it with `cpanm FFI::Platypus`.
- Rust and Cargo, to build the C library.
- The steps below are for Linux (`.so`) and macOS (`.dylib`).

```sh
git clone https://github.com/ricemath/ricemath-paraxial.git
cd ricemath-paraxial
cargo build --release -p ricemath-paraxial-capi
export RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so"
perl -I perl/lib perl/examples/example.pl
```

Use `.dylib` instead of `.so` on macOS. Set `RICEMATH_PARAXIAL_LIB` to an absolute path before the first call.
The module opens the library on the first function call. If the library is not there, the call throws
`Math::RiceMath::Paraxial::Error::LibraryNotFound`. Its message names the selected place and the default place.
A distribution tarball (made with `perl Makefile.PL`, `make dist`) holds the Perl module, not the native library.
Build the library and set `RICEMATH_PARAXIAL_LIB` when you use an installed copy.

Import the names that you need. The module exports nothing by default:

```perl
use Math::RiceMath::Paraxial qw(thin_lens thin_lens_image);
```

## Quick start

Save a program in a file and run it with `perl -I perl/lib program.pl`. This program finds the image of an object that is 0.3 metres in front of a lens with a focal length of 0.1 metres:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens_image);

my $image = thin_lens_image( 0.1, 0.3 );
printf "distance: %.17g\n", $image->{distance};
printf "magnification: %.17g\n", $image->{magnification};
```

```text
distance: 0.15000000000000002
magnification: -0.50000000000000011
```

The image forms 0.15 metres behind the lens. The magnification is minus 0.5: the image is half the size and upside down.

This program gives a lens a focal length of 0. That is not allowed, so the call throws an error. The program catches it with `eval`:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens);

my $matrix = eval { thin_lens(0) };
my $error  = $@;
if ( ref $error && $error->isa('Math::RiceMath::Paraxial::Error::InvalidInput') ) {
    printf "thin_lens error: %d %d %s %s\n", $error->status, $error->kind, $error->kind_name, $error->field;
}
```

```text
thin_lens error: 257 1 invalid_input focal_length
```

## Functions

Use consistent length units, vacuum wavelengths, inverse length for curvature and radians for angles.
Light travels along increasing z. Mirrors are unfolded. The q parameter is q = z + i zR, where zR is the Rayleigh range.
Arguments are positional. A `number` is a Perl numeric scalar.
Structured inputs and outputs are hash references. The module does not change an input, and each output is new.

| Record | Hash keys |
|---|---|
| Matrix | `a`, `b`, `c`, `d` |
| Ray | `height`, `slope` |
| Complex | `re`, `im` |
| Waist | `radius`, `position` |
| Image | `distance`, `magnification` |
| Cardinal points | `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` |
| Seidel sums | `spherical`, `coma`, `astigmatism`, `petzval`, `distortion` |

Words used in this page:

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

| Function | Single precision | Arguments in order | Result |
|---|---|---|---|
| [`propagation`](#propagation) | `propagation_f32` | `distance` | Matrix |
| [`thin_lens`](#thin_lens) | `thin_lens_f32` | `focal_length` | Matrix |
| [`curved_mirror`](#curved_mirror) | `curved_mirror_f32` | `curvature` | Matrix |
| [`curved_interface`](#curved_interface) | `curved_interface_f32` | `curvature`, `index_before`, `index_after` | Matrix |
| [`compose`](#compose) | `compose_f32` | `second`, `first` | Matrix |
| [`grin_medium`](#grin_medium) | `grin_medium_f32` | `length`, `gradient` | Matrix |
| [`system_matrix`](#system_matrix) | `system_matrix_f32` | `elements` | Matrix |
| [`trace_ray`](#trace_ray) | `trace_ray_f32` | `m`, `ray` | Ray |
| [`real_refract`](#real_refract) | `real_refract_f32` | `curvature`, `index_before`, `index_after`, `ray` | Ray |
| [`real_transfer`](#real_transfer) | `real_transfer_f32` | `distance`, `ray` | Ray |
| [`determinant`](#determinant) | `determinant_f32` | `m` | number |
| [`rayleigh_range`](#rayleigh_range) | `rayleigh_range_f32` | `waist_radius`, `wavelength`, `index` | number |
| [`beam_radius`](#beam_radius) | `beam_radius_f32` | `waist_radius`, `rayleigh_range`, `z` | number |
| [`wavefront_curvature`](#wavefront_curvature) | `wavefront_curvature_f32` | `rayleigh_range`, `z` | number |
| [`gouy_phase`](#gouy_phase) | `gouy_phase_f32` | `rayleigh_range`, `z` | number |
| [`divergence_half_angle`](#divergence_half_angle) | `divergence_half_angle_f32` | `waist_radius`, `wavelength`, `index` | number |
| [`waist_from_beam`](#waist_from_beam) | `waist_from_beam_f32` | `beam_radius`, `curvature`, `wavelength`, `index` | Waist |
| [`transform_q`](#transform_q) | `transform_q_f32` | `m`, `q` | Complex |
| [`waist_after_system`](#waist_after_system) | `waist_after_system_f32` | `m`, `waist`, `wavelength`, `index_in`, `index_out` | Waist |
| [`mode_overlap`](#mode_overlap) | `mode_overlap_f32` | `q1`, `q2` | number |
| [`mode_matching_distances`](#mode_matching_distances) | `mode_matching_distances_f32` | `waist_in`, `waist_out`, `focal_length`, `wavelength`, `index` | array reference of two numbers |
| [`g_parameter`](#g_parameter) | `g_parameter_f32` | `length`, `curvature` | number |
| [`cavity_waist`](#cavity_waist) | `cavity_waist_f32` | `length`, `curvature_1`, `curvature_2`, `wavelength` | Waist |
| [`mirror_spot_radii`](#mirror_spot_radii) | `mirror_spot_radii_f32` | `length`, `curvature_1`, `curvature_2`, `wavelength` | array reference of two numbers |
| [`gouy_phase_one_pass`](#gouy_phase_one_pass) | `gouy_phase_one_pass_f32` | `length`, `curvature_1`, `curvature_2` | number |
| [`round_trip_stability`](#round_trip_stability) | `round_trip_stability_f32` | `m` | number |
| [`round_trip_q`](#round_trip_q) | `round_trip_q_f32` | `m` | Complex |
| [`round_trip_gouy`](#round_trip_gouy) | `round_trip_gouy_f32` | `m` | number |
| [`thick_lens_matrix`](#thick_lens_matrix) | `thick_lens_matrix_f32` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | Matrix |
| [`thick_lens_focal_length`](#thick_lens_focal_length) | `thick_lens_focal_length_f32` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | number |
| [`thin_lens_image`](#thin_lens_image) | `thin_lens_image_f32` | `focal_length`, `object_distance` | Image |
| [`abbe_number`](#abbe_number) | `abbe_number_f32` | `index_d`, `index_f`, `index_c` | number |
| [`partial_dispersion`](#partial_dispersion) | `partial_dispersion_f32` | `index_short`, `index_long`, `index_f`, `index_c` | number |
| [`axial_colour`](#axial_colour) | `axial_colour_f32` | `focal_length`, `abbe` | number |
| [`secondary_spectrum`](#secondary_spectrum) | `secondary_spectrum_f32` | `focal_length`, `partial_1`, `abbe_1`, `partial_2`, `abbe_2` | number |
| [`cardinal_points`](#cardinal_points) | `cardinal_points_f32` | `m`, `index_in`, `index_out` | Cardinal points |
| [`system_image`](#system_image) | `system_image_f32` | `m`, `object_distance` | Image |
| [`matrix_from_cardinal`](#matrix_from_cardinal) | `matrix_from_cardinal_f32` | `power`, `front_principal_point`, `back_principal_point`, `index_in`, `index_out` | Matrix |
| [`surface_seidel`](#surface_seidel) | `surface_seidel_f32` | `curvature`, `index_before`, `index_after`, `marginal`, `chief` | Seidel sums |
| [`stop_shift_seidel`](#stop_shift_seidel) | `stop_shift_seidel_f32` | `sums`, `e` | Seidel sums |
| [`thin_lens_seidel`](#thin_lens_seidel) | `thin_lens_seidel_f32` | `power`, `lens_index`, `shape`, `position`, `height`, `lagrange` | Seidel sums |
| [`best_form_shape`](#best_form_shape) | `best_form_shape_f32` | `lens_index`, `position` | number |

Not in this language: `matrix_power`, `rayleigh_range_m2`, `divergence_half_angle_m2`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `achromat_powers`, `system_seidel`.
These core functions have no C export and no Perl binding, and their `_f32` twins have none either.

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `propagation(distance)`. It returns Matrix. The twin `propagation_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap | Any finite number. A negative number moves the ray backward. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `distance` is NaN (not a number) or infinite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(propagation);

my $r = propagation(0.5);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
1 0.5 0 1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `thin_lens(focal_length)`. It returns Matrix. The twin `thin_lens_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length | Any finite number except 0. A negative number is a diverging lens. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `focal_length` is 0, NaN or infinite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens);

my $r = thin_lens(0.1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
1 0 -10 1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `curved_mirror(curvature)`. It returns Matrix. The twin `curved_mirror_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 per length | one divided by the mirror radius | Any finite number. 0 is a flat mirror. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `curvature` is NaN or infinite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(curved_mirror);

my $r = curved_mirror(0.5);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
1 0 -1 1
```

**Method:** The slope changes by minus two times the curvature times the height.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `curved_interface(curvature, index_before, index_after)`. It returns Matrix. The twin `curved_interface_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 per length | one divided by the radius | Any finite number. 0 is flat. |
| `index_before` | number | none | refractive index in front of the surface, above 0 | see Errors |
| `index_after` | number | none | refractive index behind the surface, above 0 | see Errors |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `curvature` is not finite, or an index is not finite or is not above 0. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(curved_interface);

my $r = curved_interface(0.02, 1.0, 1.5);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
1 0 -0.0066666666666666671 0.66666666666666663
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `compose(second, first)`. It returns Matrix. The twin `compose_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers. `compose(second, first)` applies `first` before `second`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | Matrix | none | the matrix of the part that light meets second | see Errors |
| `first` | Matrix | none | the matrix of the part that light meets first | All elements are finite. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element is not finite, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(compose);

my $r = compose({ a => 1, b => 0, c => -10, d => 1 }, { a => 1, b => 0.05, c => 0, d => 1 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
1 0.050000000000000003 -10 0.5
```

**Method:** The two matrices are multiplied, with `second` on the left.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `grin_medium(length, gradient)`. It returns Matrix. The twin `grin_medium_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | length of the rod | Finite. |
| `gradient` | number | 1 per length | strength of the index change | Finite. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(grin_medium);

my $r = grin_medium(0.05, 10);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
0.87758256189037276 0.047942553860420303 -4.7942553860420301 0.87758256189037276
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `system_matrix(elements)`. It returns Matrix. The twin `system_matrix_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers. The array holds matrix hash references in light-travel order. An empty array gives the identity matrix. More than 64 matrices throw `InvalidInput` with the field `elements_len`, before the matrices are read.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | array reference of Matrix | none | a list of matrices in the order that the light meets them | Each element is finite. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element is not finite, or a product is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(system_matrix);

my $r = system_matrix([ { a => 1, b => 0, c => -10, d => 1 }, { a => 1, b => 0.05, c => 0, d => 1 } ]);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
0.5 0.050000000000000003 -10 1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `trace_ray(m, ray)`. It returns Ray. The twin `trace_ray_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the system matrix, with finite elements | see Errors |
| `ray` | Ray | length | the start height, and the start slope, in radians | Both are finite. |

**Result:** A hash reference (Ray). A ray with the new height and slope.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `height` | number | length | distance of the ray from the axis |
| `slope` | number | radians | angle of the ray to the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: the matrix or the ray is not finite, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(trace_ray);

my $r = trace_ray({ a => 1, b => 0, c => -10, d => 1 }, { height => 0.01, slope => 0 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(height slope);
```

```text
0.01 -0.10000000000000001
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `real_refract(curvature, index_before, index_after, ray)`. It returns Ray. The twin `real_refract_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 per length | one divided by the radius | Finite. |
| `index_before` | number | none | index before the surface, above 0 | see Errors |
| `index_after` | number | none | index after the surface, above 0 | see Errors |
| `ray` | Ray | none | the height and the tangent of the slope angle | Both are finite. |

**Result:** A hash reference (Ray). A ray after the surface.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `height` | number | length | distance of the ray from the axis |
| `slope` | number | radians | angle of the ray to the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(real_refract);

my $r = real_refract(0.02, 1, 1.5, { height => 0.01, slope => 0 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(height slope);
```

```text
0.010000000066666669 -6.666666770370373e-05
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `real_transfer(distance, ray)`. It returns Ray. The twin `real_transfer_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | number | length | length of the gap | Finite. |
| `ray` | Ray | none | the height and the tangent of the slope angle | Both are finite. |

**Result:** A hash reference (Ray). A ray at the end of the gap.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `height` | number | length | distance of the ray from the axis |
| `slope` | number | radians | angle of the ray to the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(real_transfer);

my $r = real_transfer(0.05, { height => 0.01, slope => 0.02 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(height slope);
```

```text
0.010999999999999999 0.02
```

**Method:** The height grows by the tangent of the slope times the distance.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `determinant(m)`. It returns a number. The twin `determinant_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | a matrix with finite elements | see Errors |

**Result:** A Perl number. One number.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element is not finite, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(determinant);

my $r = determinant({ a => 1, b => 0, c => -10, d => 1 });
printf "%.17g\n", $r;
```

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `rayleigh_range(waist_radius, wavelength, index)`. It returns a number. The twin `rayleigh_range_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist | Finite and above 0. |
| `wavelength` | number | none | vacuum wavelength, in the same unit | Finite and above 0. |
| `index` | number | none | refractive index of the medium | Finite and above 0. |

**Result:** A Perl number. The Rayleigh range, in your length unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is not above 0, or the result is too large for the number type. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(rayleigh_range);

my $r = rayleigh_range(0.001, 1e-06, 1);
printf "%.17g\n", $r;
```

```text
3.1415926535897936
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `beam_radius(waist_radius, rayleigh_range, z)`. It returns a number. The twin `beam_radius_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius at the waist | Finite and above 0. |
| `rayleigh_range` | number | none | the Rayleigh range, in the same unit | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit | Finite. Positive is after the waist. |

**Result:** A Perl number. The beam radius at `z`, in your length unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(beam_radius);

my $r = beam_radius(0.001, 3.14, 2);
printf "%.17g\n", $r;
```

```text
0.001185620500598317
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `wavefront_curvature(rayleigh_range, z)`. It returns a number. The twin `wavefront_curvature_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit | Finite. |

**Result:** A Perl number. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(wavefront_curvature);

my $r = wavefront_curvature(3.14, 2);
printf "%.17g\n", $r;
```

```text
0.14430430892666454
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `gouy_phase(rayleigh_range, z)`. It returns a number. The twin `gouy_phase_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | number | length | the Rayleigh range | Finite and above 0. |
| `z` | number | none | distance from the waist, in the same unit | Finite. |

**Result:** A Perl number. The phase, in radians.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `rayleigh_range` is not finite or not above 0, or `z` is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(gouy_phase);

my $r = gouy_phase(3.14, 2);
printf "%.17g\n", $r;
```

```text
0.5671412488145694
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `divergence_half_angle(waist_radius, wavelength, index)`. It returns a number. The twin `divergence_half_angle_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | number | length | radius of the waist | Finite and above 0. |
| `wavelength` | number | none | vacuum wavelength, in the same unit | Finite and above 0. |
| `index` | number | none | refractive index | Finite and above 0. |

**Result:** A Perl number. The half angle, in radians.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is not above 0. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(divergence_half_angle);

my $r = divergence_half_angle(0.001, 1e-06, 1);
printf "%.17g\n", $r;
```

```text
0.00031830988618379065
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `waist_from_beam(beam_radius, curvature, wavelength, index)`. It returns Waist. The twin `waist_from_beam_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | number | length | radius at the measured place | Finite and above 0. |
| `curvature` | number | 1 per length | wave front curvature there | Finite. |
| `wavelength` | number | none | vacuum wavelength, in the same unit | Finite and above 0. |
| `index` | number | none | refractive index | Finite and above 0. |

**Result:** A hash reference (Waist). A waist: its radius and its distance from the measured place.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `radius` | number | length | beam radius at the waist |
| `position` | number | length | place of the waist on the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is not above 0 where it must be, or the result is too large. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(waist_from_beam);

my $r = waist_from_beam(0.002, 5.0, 1e-06, 1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(radius position);
```

```text
3.182695794229539e-05 -0.19994935223740701
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `transform_q(m, q)`. It returns Complex. The twin `transform_q_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the system matrix | All elements are finite. |
| `q` | Complex | none | the q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. |

**Result:** A hash reference (Complex). The q parameter after the system.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `re` | number | length | real part |
| `im` | number | length | imaginary part |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element of `m` or a part of `q` is not finite, or the result has no finite value. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(transform_q);

my $r = transform_q({ a => 1, b => 0, c => -10, d => 1 }, { re => 0, im => 3.14 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(re im);
```

```text
-0.099898678771176141 0.0031814865850693036
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `waist_after_system(m, waist, wavelength, index_in, index_out)`. It returns Waist. The twin `waist_after_system_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the system matrix | All elements are finite. |
| `waist` | Waist | none | the waist before the system: its radius and its position | see Errors |
| `wavelength` | number | length | vacuum wavelength | Finite and above 0. |
| `index_in` | number | none | index before the system, above 0 | see Errors |
| `index_out` | number | none | index after the system, above 0 | see Errors |

**Result:** A hash reference (Waist). The new waist: its radius and its position.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `radius` | number | length | beam radius at the waist |
| `position` | number | length | place of the waist on the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is not above 0 where it must be, or the result has no finite value. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(waist_after_system);

my $r = waist_after_system({ a => 1, b => 0, c => -10, d => 1 }, { radius => 0.001, position => 0 }, 1e-06, 1, 1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(radius position);
```

```text
3.1814875094938615e-05 0.099898781372269346
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `mode_overlap(q1, q2)`. It returns a number. The twin `mode_overlap_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | Complex | none | the q parameter of the first beam | see Errors |
| `q2` | Complex | none | the q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

**Result:** A Perl number. A number from 0 to 1. A value of 1 means a perfect fit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `q1` or `q2` is not valid, or the result is too large. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(mode_overlap);

my $r = mode_overlap({ re => 0, im => 3 }, { re => 0.5, im => 3.5 });
printf "%.17g\n", $r;
```

```text
0.98823529411764699
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `mode_matching_distances(waist_in, waist_out, focal_length, wavelength, index)`. It returns array reference of two numbers. The twin `mode_matching_distances_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers. The result is `[distance_1, distance_2]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | number | length | radius of the first waist | Above 0. |
| `waist_out` | number | none | radius of the wanted waist, in the same unit | Above 0. |
| `focal_length` | number | none | focal length of the lens, in the same unit | Above 0. |
| `wavelength` | number | none | vacuum wavelength, in the same unit | Above 0. |
| `index` | number | none | refractive index | Above 0. |

**Result:** An array reference of two Perl numbers. Two distances: from the first waist to the lens, and from the lens to the new waist.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is not above 0, or the focal length is too short for this pair of waists. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(mode_matching_distances);

my $r = mode_matching_distances(0.0003, 0.0005, 1.0, 1e-06, 1);
printf "%.17g %.17g\n", @{$r};
```

```text
1.5292033676680226 2.4700093546333957
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `g_parameter(length, curvature)`. It returns a number. The twin `g_parameter_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors | Finite and above 0. |
| `curvature` | number | 1 per length | mirror curvature | Finite. |

**Result:** A Perl number. The g number.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: `length` is not finite or not above 0, or `curvature` is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(g_parameter);

my $r = g_parameter(0.5, 1);
printf "%.17g\n", $r;
```

```text
0.5
```

**Method:** One minus the length times the curvature.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `cavity_waist(length, curvature_1, curvature_2, wavelength)`. It returns Waist. The twin `cavity_waist_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors | Finite and above 0. |
| `curvature_1` | number | 1 per length | curvature of the first mirror | Finite. |
| `curvature_2` | number | 1 per length | curvature of the second mirror | Finite. |
| `wavelength` | number | none | wavelength in the cavity, in the same length unit | Finite and above 0. |

**Result:** A hash reference (Waist). A waist: its radius and its distance from the first mirror.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `radius` | number | length | beam radius at the waist |
| `position` | number | length | place of the waist on the axis |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or the cavity is not stable and has no steady beam. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(cavity_waist);

my $r = cavity_waist(0.5, 1, 1, 1e-06);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(radius position);
```

```text
0.00037125762464284553 0.25
```

**Method:** The waist comes from the g numbers of the two mirrors.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `mirror_spot_radii(length, curvature_1, curvature_2, wavelength)`. It returns array reference of two numbers. The twin `mirror_spot_radii_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers. The result is `[radius_1, radius_2]`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors | Finite and above 0. |
| `curvature_1` | number | 1 per length | curvature of the first mirror | Finite. |
| `curvature_2` | number | 1 per length | curvature of the second mirror | Finite. |
| `wavelength` | number | none | wavelength in the cavity, in the same length unit | Finite and above 0. |

**Result:** An array reference of two Perl numbers. Two radii: on the first mirror and on the second mirror.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or the cavity is not stable. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(mirror_spot_radii);

my $r = mirror_spot_radii(0.5, 1, 1, 1e-06);
printf "%.17g %.17g\n", @{$r};
```

```text
0.00042869137905249586 0.00042869137905249586
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `gouy_phase_one_pass(length, curvature_1, curvature_2)`. It returns a number. The twin `gouy_phase_one_pass_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | number | length | distance between the mirrors | Finite and above 0. |
| `curvature_1` | number | 1 per length | curvature of the first mirror | Finite. |
| `curvature_2` | number | 1 per length | curvature of the second mirror | Finite. |

**Result:** A Perl number. The phase, in radians.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or the cavity is not stable. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(gouy_phase_one_pass);

my $r = gouy_phase_one_pass(0.5, 1, 1);
printf "%.17g\n", $r;
```

```text
1.0471975511965976
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `round_trip_stability(m)`. It returns a number. The twin `round_trip_stability_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the matrix of one full round trip | All elements are finite. |

**Result:** A Perl number. A number. The cavity is stable when its size is below 1.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element of `m` is not finite, or the result is too large. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(round_trip_stability);

my $r = round_trip_stability({ a => 0.5, b => 1, c => -0.75, d => 0.5 });
printf "%.17g\n", $r;
```

```text
0.5
```

**Method:** Half of the sum of A and D of the round trip matrix.

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `round_trip_q(m)`. It returns Complex. The twin `round_trip_q_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the matrix of one full round trip | All elements are finite. |

**Result:** A hash reference (Complex). The q parameter of the repeating beam, a complex number.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `re` | number | length | real part |
| `im` | number | length | imaginary part |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element of `m` is not finite, or the cavity is not stable. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(round_trip_q);

my $r = round_trip_q({ a => 0.5, b => 1, c => -0.75, d => 0.5 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(re im);
```

```text
0 1.1547005383792517
```

**Method:** The q law is set equal to q, and the result is solved for q.

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `round_trip_gouy(m)`. It returns a number. The twin `round_trip_gouy_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the matrix of one full round trip | All elements are finite. |

**Result:** A Perl number. The phase, in radians.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an element of `m` is not finite, or the cavity is not stable. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(round_trip_gouy);

my $r = round_trip_gouy({ a => 0.5, b => 1, c => -0.75, d => 0.5 });
printf "%.17g\n", $r;
```

```text
1.0471975511965976
```

**Method:** The arc cosine of half of the sum of A and D.

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `thick_lens_matrix(curvature_1, curvature_2, thickness, lens_index, medium_index)`. It returns Matrix. The twin `thick_lens_matrix_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1 per length | curvature of the first face | Finite. |
| `curvature_2` | number | 1 per length | curvature of the second face | Finite. |
| `thickness` | number | length | thickness on the axis | Finite. |
| `lens_index` | number | none | index of the glass, above 0 | see Errors |
| `medium_index` | number | none | index around the lens, above 0 | see Errors |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or an element of the result is too large. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thick_lens_matrix);

my $r = thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
0.99996666666666667 0.0033333333333333335 -0.019999666666666666 0.99996666666666667
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `thick_lens_focal_length(curvature_1, curvature_2, thickness, lens_index, medium_index)`. It returns a number. The twin `thick_lens_focal_length_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | number | 1 per length | curvature of the first face | Finite. |
| `curvature_2` | number | 1 per length | curvature of the second face | Finite. |
| `thickness` | number | length | thickness on the axis | Finite. |
| `lens_index` | number | none | index of the glass, above 0 | see Errors |
| `medium_index` | number | none | index around the lens, above 0 | see Errors |

**Result:** A Perl number. The focal length, in your length unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thick_lens_focal_length);

my $r = thick_lens_focal_length(0.02, -0.02, 0.005, 1.5, 1);
printf "%.17g\n", $r;
```

```text
50.000833347222454
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `thin_lens_image(focal_length, object_distance)`. It returns Image. The twin `thin_lens_image_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length | Finite and not 0. |
| `object_distance` | number | none | distance from the object to the lens, in the same unit | Finite. |

**Result:** A hash reference (Image). An image: its distance behind the lens and its magnification.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `distance` | number | length | distance of the image from the lens |
| `magnification` | number | none | image size divided by object size; negative means upside down |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens_image);

my $r = thin_lens_image(0.1, 0.3);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(distance magnification);
```

```text
0.15000000000000002 -0.50000000000000011
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `abbe_number(index_d, index_f, index_c)`. It returns a number. The twin `abbe_number_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | number | none | index at the yellow d line | Finite and above 0. |
| `index_f` | number | none | index at the blue F line | Finite and above 0. |
| `index_c` | number | none | index at the red C line | Finite and above 0, and not equal to `index_f`. |

**Result:** A Perl number. The Abbe number. A high number means little colour spread.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an index is not valid, `index_f` equals `index_c`, or the result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(abbe_number);

my $r = abbe_number(1.5168, 1.5224, 1.5143);
printf "%.17g\n", $r;
```

```text
63.80246913580249
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `partial_dispersion(index_short, index_long, index_f, index_c)`. It returns a number. The twin `partial_dispersion_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | number | none | index at the shorter wavelength | Finite and above 0. |
| `index_long` | number | none | index at the longer wavelength | Finite and above 0. |
| `index_f` | number | none | index at the F line | Finite and above 0. |
| `index_c` | number | none | index at the C line | Finite and above 0, and not equal to `index_f`. |

**Result:** A Perl number. The partial dispersion, a number without a unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an index is not valid, `index_f` equals `index_c`, or the result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(partial_dispersion);

my $r = partial_dispersion(1.5168, 1.5224, 1.5224, 1.5143);
printf "%.17g\n", $r;
```

```text
-0.69135802469136443
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `axial_colour(focal_length, abbe)`. It returns a number. The twin `axial_colour_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length | Finite and not 0. |
| `abbe` | number | none | Abbe number of the glass | Finite and not 0. |

**Result:** A Perl number. The focus shift, in your length unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite or is 0, or the result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(axial_colour);

my $r = axial_colour(0.1, 64.2);
printf "%.17g\n", $r;
```

```text
0.001557632398753894
```

**Method:** The focal length divided by the Abbe number.

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `secondary_spectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2)`. It returns a number. The twin `secondary_spectrum_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | number | length | focal length of the pair | Finite and not 0. |
| `partial_1` | number | none | partial dispersion of the first glass | Finite. |
| `abbe_1` | number | none | Abbe number of the first glass | Finite and not 0. |
| `partial_2` | number | none | partial dispersion of the second glass | Finite. |
| `abbe_2` | number | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

**Result:** A Perl number. The focus shift that stays, in your length unit.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, the two Abbe numbers are equal, or the result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(secondary_spectrum);

my $r = secondary_spectrum(0.1, 0.3, 64.2, 0.28, 36.4);
printf "%.17g\n", $r;
```

```text
7.1942446043165317e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `cardinal_points(m, index_in, index_out)`. It returns Cardinal points. The twin `cardinal_points_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the system matrix | All elements are finite. |
| `index_in` | number | none | index in front of the system | Finite and above 0. |
| `index_out` | number | none | index behind the system | Finite and above 0. |

**Result:** A hash reference (Cardinal points). The power and the places of the focal, principal and nodal points.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `power` | number | 1 per length | power of the system |
| `front_focal_point` | number | length | front focal point |
| `back_focal_point` | number | length | back focal point |
| `front_principal_point` | number | length | front principal point |
| `back_principal_point` | number | length | back principal point |
| `front_nodal_point` | number | length | front nodal point |
| `back_nodal_point` | number | length | back nodal point |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or the system has no power (an afocal system has no finite points). To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(cardinal_points);

my $r = cardinal_points({ a => 1, b => 0.005, c => -10, d => 0.95 }, 1, 1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(power front_focal_point back_focal_point front_principal_point back_principal_point front_nodal_point back_nodal_point);
```

```text
10 -0.095000000000000001 0.10000000000000001 0.0050000000000000044 -0 0.0050000000000000044 -0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `system_image(m, object_distance)`. It returns Image. The twin `system_image_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Matrix | none | the system matrix, from the object plane to the image plane | All elements are finite. |
| `object_distance` | number | length | distance from the front of the system to the object | Finite. |

**Result:** A hash reference (Image). An image: its distance and its magnification.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `distance` | number | length | distance of the image from the lens |
| `magnification` | number | none | image size divided by object size; negative means upside down |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, or the image is at infinity. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(system_image);

my $r = system_image({ a => 1, b => 0, c => -10, d => 1 }, 0.3);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(distance magnification);
```

```text
0.14999999999999999 -0.5
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `matrix_from_cardinal(power, front_principal_point, back_principal_point, index_in, index_out)`. It returns Matrix. The twin `matrix_from_cardinal_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1 per length | the power of the system | Finite and not 0. |
| `front_principal_point` | number | length | place of the front principal point | Finite. |
| `back_principal_point` | number | none | place of the back principal point, in the same unit | Finite. |
| `index_in` | number | none | index in front | Finite and above 0. |
| `index_out` | number | none | index behind | Finite and above 0. |

**Result:** A hash reference (Matrix). A ray matrix.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `a` | number | none | height out per height in |
| `b` | number | length | height out per slope in |
| `c` | number | 1 per length | slope out per height in |
| `d` | number | none | slope out per slope in |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, the power is 0, or a result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(matrix_from_cardinal);

my $r = matrix_from_cardinal(10, 0.002, -0.003, 1, 1);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(a b c d);
```

```text
0.96999999999999997 0.0049399999999999999 -10 0.97999999999999998
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `surface_seidel(curvature, index_before, index_after, marginal, chief)`. It returns Seidel sums. The twin `surface_seidel_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | number | 1 per length | curvature of the surface | Finite. |
| `index_before` | number | none | index before the surface, above 0 | see Errors |
| `index_after` | number | none | index after the surface, above 0 | see Errors |
| `marginal` | Ray | none | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
| `chief` | Ray | none | the chief ray (a ray through the centre of the opening), as height and slope | Finite. |

**Result:** A hash reference (Seidel sums). The five Seidel sums for the surface.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `spherical` | number | same for all five | spherical aberration sum |
| `coma` | number | same for all five | coma sum |
| `astigmatism` | number | same for all five | astigmatism sum |
| `petzval` | number | same for all five | field curvature (Petzval) sum |
| `distortion` | number | same for all five | distortion sum |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, an index is not above 0, or a sum is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(surface_seidel);

my $r = surface_seidel(0.02, 1, 1.5, { height => 0.01, slope => 0 }, { height => 0.005, slope => 0.1 });
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(spherical coma astigmatism petzval distortion);
```

```text
1.7777777777777779e-14 8.8977777777777779e-12 4.4533377777777783e-09 6.6666666666666685e-09 5.5655622244444457e-06
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `stop_shift_seidel(sums, e)`. It returns Seidel sums. The twin `stop_shift_seidel_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | Seidel sums | none | the five Seidel sums for the first stop place | Finite. |
| `e` | number | none | the stop shift, a number without a unit | Finite. |

**Result:** A hash reference (Seidel sums). The five Seidel sums for the new stop place.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `spherical` | number | same for all five | spherical aberration sum |
| `coma` | number | same for all five | coma sum |
| `astigmatism` | number | same for all five | astigmatism sum |
| `petzval` | number | same for all five | field curvature (Petzval) sum |
| `distortion` | number | same for all five | distortion sum |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, or a result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(stop_shift_seidel);

my $r = stop_shift_seidel({ spherical => 0.0001, coma => 0.0002, astigmatism => 3e-05, petzval => 0.0001, distortion => 0 }, 0.5);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(spherical coma astigmatism petzval distortion);
```

```text
0.0001 0.00025000000000000001 0.00025500000000000002 0.0001 0.00025749999999999997
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `thin_lens_seidel(power, lens_index, shape, position, height, lagrange)`. It returns Seidel sums. The twin `thin_lens_seidel_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | number | 1 per length | power of the lens | Finite and not 0. |
| `lens_index` | number | none | index of the glass | Finite and above 1. |
| `shape` | number | none | the shape factor of the lens | Finite. |
| `position` | number | none | the object position factor | Finite. |
| `height` | number | length | marginal ray height at the lens | Finite. |
| `lagrange` | number | none | the Lagrange invariant of the system | Finite. |

**Result:** A hash reference (Seidel sums). The five Seidel sums for the lens.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `spherical` | number | same for all five | spherical aberration sum |
| `coma` | number | same for all five | coma sum |
| `astigmatism` | number | same for all five | astigmatism sum |
| `petzval` | number | same for all five | field curvature (Petzval) sum |
| `distortion` | number | same for all five | distortion sum |

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not valid, or a sum is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(thin_lens_seidel);

my $r = thin_lens_seidel(10, 1.5, 0, 0, 0.01, 0.001);
printf "%s\n", join q{ }, map { sprintf "%.17g", $r->{$_} } qw(spherical coma astigmatism petzval distortion);
```

```text
2.2499999999999998e-05 0 9.9999999999999991e-06 6.6666666666666658e-06 0
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `best_form_shape(lens_index, position)`. It returns a number. The twin `best_form_shape_f32` takes the same arguments, converts them to single precision (32 bit) and returns the same shape as Perl numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | number | none | index of the glass | Finite and above 1. |
| `position` | number | none | the object position factor | Finite. |

**Result:** A Perl number. The shape factor of the best lens.

**Errors:** The call throws `Math::RiceMath::Paraxial::Error::InvalidInput` for an input that is outside its limits. It throws `NoValue` when the result has no finite value. Cause: an input is not finite, `lens_index` is not above 1, or the result is not finite. To correct it, change the input to fit the limits in the table.

**Example:**

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Paraxial qw(best_form_shape);

my $r = best_form_shape(1.5, 0);
printf "%.17g\n", $r;
```

```text
-0
```

**Method:** The shape that sets the spherical sum to its smallest value.

## Errors

Catch errors with `eval`. Save `$@` at once. Check the class of the exception
with `->isa`, as the example does. Native failures throw subclasses of
`Math::RiceMath::Paraxial::Error`:

| Subclass | Meaning |
|---|---|
| `InvalidInput` | An input is outside its domain |
| `NoValue` | Inputs have no finite result |
| `NullPointer` | A required C pointer is null |
| `Panic` | The C boundary caught a panic |
| `UnknownError` | An unknown native error |
| `LibraryNotFound` | The selected shared library could not be loaded |

Native exceptions expose methods `status` (full C code), `kind` (low byte),
`kind_name`, `position` (zero-based C argument index, or undef), `field` (core
field name), and `reason`. Optional detail methods `expected`, `found`, `index`,
`expected_value` and `found_value` return undef when their detail bit is unset.
The C argument position and core field name may differ from Perl argument names
because Perl manages outputs and lengths. Each call owns its detail record;
a later call does not overwrite an earlier exception. Stringification joins
kind name, field and reason with colons. `LibraryNotFound` provides a `reason`
rather than a native status record. Wrong argument counts and invalid Perl
structures may also raise ordinary Perl errors.

Example: the second program in the quick start shows `status`, `kind`, `kind_name` and `field` of an `InvalidInput` error.

## Number types

- Unsuffixed functions compute in binary64 (double precision). They take and return Perl numbers.
- `_f32` functions convert each input to binary32 (single precision), compute in binary32 and return the result as a Perl number.
- Perl numbers are doubles. A binary32 result is exact in that double.
- There is no implicit type conversion inside a call: the suffix selects the number type.

## Accuracy

The core library was compared with a high-precision reference (mpmath at 60 digits) and with numpy in double precision.
The validation report covers 25 functions: 1,335 double-precision rows and 1,324 single-precision rows.
Each row has the bound |y - o| <= 16 eps scale, where eps is 2^-52 for double precision and 2^-23 for single precision.
The largest error used 0.927 of the bound in double precision and 0.770 in single precision.
These are results on the test rows. They are not a promise of the relative error for every input.
The Perl tests replay the native results and compare the result bits, the error codes and the detail fields.

## Release notes

Newest first. [Full CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md)

- **Unreleased:** a plain-language page for Perl, with a section for each function.
- **0.1.1 (2026-12-12):** the module `Math::RiceMath::Paraxial` 0.1.1 is in this repository. Build it from a checkout, as the Install section shows. It is not on CPAN. The C library that it loads has a header that lists every function in `f64` and `f32`.
- **0.1.0 (2026-12-08):** first release of the core library on crates.io, with 25 functions in `f32` and `f64`.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

These notes are for maintainers.

### Status

`perl/` contains Math::RiceMath::Paraxial 0.1.1, not published and not on CPAN.
It requires Perl 5.20 or newer.

### Why this route

FFI::Platypus 2.00 or newer is the only runtime dependency. It calls the shared
C library without a separate Perl extension. The Rust core computes the optics;
Perl converts inputs and copies results and per-call error details.
See the [C API](c-api.md) for the ABI and build modes.

### Old setup text

Install FFI::Platypus and, for tests, Test2::V0 in your Perl environment.
From the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-paraxial-capi
RICEMATH_PARAXIAL_LIB="$PWD/target/release/libricemath_paraxial_capi.so" perl perl/examples/example.pl
```

Use `.dylib` instead of `.so` on macOS. Set `RICEMATH_PARAXIAL_LIB` to an
absolute path before loading the module. The binding otherwise looks under
`target/release/`, but its default root depends on how Perl resolves the module
path; the explicit override above avoids that ambiguity. It opens the library
on the first function call. An unavailable library throws
`Math::RiceMath::Paraxial::Error::LibraryNotFound`, naming the selected and
default locations. Other scripts can use `perl -I perl/lib your-script.pl`.
The example adds that module path itself.

A distribution tarball contains the Perl binding, not the native library.
Build and supply the shared library separately when using an installed dist.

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
this document. `21-dist.t` copies `perl/` to a temporary directory outside the
repository and checks `perl Makefile.PL`, `make distcheck` and `make dist`,
including one resulting tarball and no new files in the repository. It skips
with a reason if `make` is missing. No CPAN upload is performed.

### Checked script

The checked script is [perl/examples/example.pl](https://github.com/ricemath/ricemath-paraxial/blob/main/perl/examples/example.pl).
It calls matrix, Gaussian beam, q law, cavity and lens functions, then catches an invalid input.
The test `perl/t/20-docs.t` compares it with this block and runs it.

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
