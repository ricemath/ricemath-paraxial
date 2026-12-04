# Perl binding

## Status

`perl/` contains Math::RiceMath::Paraxial 0.1.0, not published and not on CPAN.
It requires Perl 5.20 or newer.

## Why this route

FFI::Platypus 2.00 or newer is the only runtime dependency. It calls the shared
C library without a separate Perl extension. The Rust core computes the optics;
Perl converts inputs and copies results and per-call error details.
See the [C API](c-api.md) for the ABI and build modes.

## Setup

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

## API

Import names with `use Math::RiceMath::Paraxial qw(thin_lens)`; no functions
are exported by default. Arguments are positional. Each row lists both names
with the same arguments and result shape. Unsuffixed calls compute in binary64;
`_f32` calls convert inputs to binary32 and return those results as Perl numbers.

Use consistent length units, vacuum wavelengths, inverse length for curvature
and radians for angles. Light travels along increasing z, mirrors are unfolded,
and q = z + i zR. The [specifications](../spec/) define domains and signs.
`number` means a Perl numeric scalar. Structured inputs and outputs are hash
references with these keys. Inputs are not modified; output hashes are fresh.
Paired outputs return an array reference, including in list context.

| Record | Hash keys |
|---|---|
| Matrix | `a`, `b`, `c`, `d` |
| Ray | `height`, `slope` |
| Complex | `re`, `im` |
| Waist | `radius`, `position` |
| Image | `distance`, `magnification` |
| Cardinal points | `power`, `front_focal_point`, `back_focal_point`, `front_principal_point`, `back_principal_point`, `front_nodal_point`, `back_nodal_point` |
| Seidel sums | `spherical`, `coma`, `astigmatism`, `petzval`, `distortion` |

| Exported functions | Arguments in order | Result |
|---|---|---|
| `propagation`, `propagation_f32` | `distance` | Matrix |
| `thin_lens`, `thin_lens_f32` | `focal_length` | Matrix |
| `curved_mirror`, `curved_mirror_f32` | `curvature` | Matrix |
| `curved_interface`, `curved_interface_f32` | `curvature`, `index_before`, `index_after` | Matrix |
| `compose`, `compose_f32` | `second`, `first` | Matrix |
| `trace_ray`, `trace_ray_f32` | `m`, `ray` | Ray |
| `determinant`, `determinant_f32` | `m` | number |
| `rayleigh_range`, `rayleigh_range_f32` | `waist_radius`, `wavelength`, `index` | number |
| `beam_radius`, `beam_radius_f32` | `waist_radius`, `rayleigh_range`, `z` | number |
| `wavefront_curvature`, `wavefront_curvature_f32` | `rayleigh_range`, `z` | number |
| `gouy_phase`, `gouy_phase_f32` | `rayleigh_range`, `z` | number |
| `divergence_half_angle`, `divergence_half_angle_f32` | `waist_radius`, `wavelength`, `index` | number |
| `waist_from_beam`, `waist_from_beam_f32` | `beam_radius`, `curvature`, `wavelength`, `index` | Waist |
| `transform_q`, `transform_q_f32` | `m`, `q` | Complex |
| `waist_after_system`, `waist_after_system_f32` | `m`, `waist`, `wavelength`, `index_in`, `index_out` | Waist |
| `g_parameter`, `g_parameter_f32` | `length`, `curvature` | number |
| `cavity_waist`, `cavity_waist_f32` | `length`, `curvature_1`, `curvature_2`, `wavelength` | Waist |
| `gouy_phase_one_pass`, `gouy_phase_one_pass_f32` | `length`, `curvature_1`, `curvature_2` | number |
| `thick_lens_matrix`, `thick_lens_matrix_f32` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | Matrix |
| `thick_lens_focal_length`, `thick_lens_focal_length_f32` | `curvature_1`, `curvature_2`, `thickness`, `lens_index`, `medium_index` | number |
| `thin_lens_image`, `thin_lens_image_f32` | `focal_length`, `object_distance` | Image |
| `cardinal_points`, `cardinal_points_f32` | `m`, `index_in`, `index_out` | Cardinal points |
| `surface_seidel`, `surface_seidel_f32` | `curvature`, `index_before`, `index_after`, `marginal`, `chief` | Seidel sums |
| `grin_medium`, `grin_medium_f32` | `length`, `gradient` | Matrix |
| `real_refract`, `real_refract_f32` | `curvature`, `index_before`, `index_after`, `ray` | Ray |
| `real_transfer`, `real_transfer_f32` | `distance`, `ray` | Ray |
| `abbe_number`, `abbe_number_f32` | `index_d`, `index_f`, `index_c` | number |
| `partial_dispersion`, `partial_dispersion_f32` | `index_short`, `index_long`, `index_f`, `index_c` | number |
| `axial_colour`, `axial_colour_f32` | `focal_length`, `abbe` | number |
| `secondary_spectrum`, `secondary_spectrum_f32` | `focal_length`, `partial_1`, `abbe_1`, `partial_2`, `abbe_2` | number |
| `stop_shift_seidel`, `stop_shift_seidel_f32` | `sums`, `e` | Seidel sums |
| `thin_lens_seidel`, `thin_lens_seidel_f32` | `power`, `lens_index`, `shape`, `position`, `height`, `lagrange` | Seidel sums |
| `best_form_shape`, `best_form_shape_f32` | `lens_index`, `position` | number |
| `mode_overlap`, `mode_overlap_f32` | `q1`, `q2` | number |
| `system_image`, `system_image_f32` | `m`, `object_distance` | Image |
| `matrix_from_cardinal`, `matrix_from_cardinal_f32` | `power`, `front_principal_point`, `back_principal_point`, `index_in`, `index_out` | Matrix |
| `round_trip_stability`, `round_trip_stability_f32` | `m` | number |
| `round_trip_q`, `round_trip_q_f32` | `m` | Complex |
| `round_trip_gouy`, `round_trip_gouy_f32` | `m` | number |
| `mirror_spot_radii`, `mirror_spot_radii_f32` | `length`, `curvature_1`, `curvature_2`, `wavelength` | array reference of two numbers |
| `mode_matching_distances`, `mode_matching_distances_f32` | `waist_in`, `waist_out`, `focal_length`, `wavelength`, `index` | array reference of two numbers |
| `system_matrix`, `system_matrix_f32` | `elements` | Matrix |

`compose(second, first)` applies `first` before `second`. `system_matrix(elements)`
accepts an array reference of matrix hashes in light-travel order. An empty
array yields the identity; more than 64 matrices throws `InvalidInput` with
field `elements_len`, expected 64 and found equal to the array length, before
inspecting the matrices. The wrapper supplies the C slice length itself.
`mirror_spot_radii` returns `[radius_1, radius_2]`; `mode_matching_distances`
returns `[distance_1, distance_2]`.

The core functions `rayleigh_range_m2`, `divergence_half_angle_m2`,
`gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `achromat_powers`,
`matrix_power` and `system_seidel` have no C exports and no Perl bindings,
including their `_f32` twins.

## Errors

Catch errors with `eval`, save `$@` immediately, and check the exception's class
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

## Lint and tests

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

## Example

The checked script is [perl/examples/example.pl](../perl/examples/example.pl).
It calls matrix, Gaussian beam, q law, cavity and lens functions, then catches
an invalid input.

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
