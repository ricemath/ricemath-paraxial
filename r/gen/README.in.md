# paraxial for R

@LANGUAGES@

`ricemath.paraxial` is the R package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.

The package calls the C library of `ricemath-paraxial`.

[Source folder](https://github.com/ricemath/ricemath-paraxial/tree/main/r)

## Install

You need R, a C compiler and the Rust tool `cargo`.
Get the source, build the C library, then install the package:

```sh
git clone https://github.com/ricemath/ricemath-paraxial.git
cd ricemath-paraxial
cargo build --release -p ricemath-paraxial-capi
RICEMATH_CAPI_INCLUDE="$PWD/capi/include" RICEMATH_CAPI_LIBDIR="$PWD/target/release" R CMD INSTALL r
```

The C library is linked into the package at install time, so you can delete the folder `target/release` after the install.

## Example

A lens has a focal length of 0.1 metres. An object is 0.2 metres in front of it.

```r
library(ricemath.paraxial)
thin_lens_image(0.1, 0.2)
```

Output:

```
     distance magnification 
          0.2          -1.0 
```

The image is 0.2 metres behind the lens. It is upside down and has the same size.

## How to read an error

When an input is not valid, the function stops with an R error of class `paraxial_error`.
Your R session goes on. The error holds these parts:

- `status`: the status number of the C library.
- `kind`: the kind of the error, as text.
- `field`: the name of the input or value that is not valid.
- `reason`: why it is not valid.

```r
result <- tryCatch(thin_lens(0), paraxial_error = function(e) e)
result$field
```

An input of the wrong length or type gives a plain R error.

## Values in and out

Lengths use one length unit of your choice. Use the same unit for all lengths in one call.

- A ray matrix is a vector of 4 numbers: `c(a, b, c, d)`.
- A ray is `c(height, slope)`.
- A q parameter is `c(re, im)`.
- A waist is `c(radius, position)`.
- Seidel sums are `c(spherical, coma, astigmatism, petzval, distortion)`.
- `system_matrix` takes a list of ray matrices.

A result with more than one number is a named vector.

Each function also has a form with `_f32` at the end of its name. It computes in single precision.
The function `library_version` gives the version of the C library.
The function `determinant` of this package hides the R function of the same name. Use `base::determinant` for the R one.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

@REFERENCE@

## Release notes

### @VERSION@

First version of the R package.

@FOOTER@
