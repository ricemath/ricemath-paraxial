# MATLAB and Octave

## Status

Not published; no File Exchange upload. The checkout supplies 35 optical functions and `version` in
`ricemath.paraxial` through one statically linked C MEX gateway. Rebuild the host binary package for another OS,
architecture or MEX ABI.

## Build with Octave

Install Octave 8+, `mkoctfile`, Rust and Python 3. From the repository root, run the gate’s build commands:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-paraxial-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_paraxial_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_paraxial_mex.mex
```

In Octave, with the repository root as the current directory:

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

`build_pkg(out_dir, mex_file)` returns an absolute tarball path. Choose an output directory outside the checkout.
It stages support files, the generated namespace, MEX binary, DESCRIPTION, INDEX from `--list`, and both licences;
staging is removed on return. It writes nothing into the tree. Installation above uses Octave’s local prefix; tests
use temporary prefixes and lists. Subsequent sessions need only `pkg load ricemath-paraxial`.

## Build with MATLAB

Build the C static library first, then configure MATLAB with `mex -setup C`. From the repository root on Linux:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_paraxial_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_paraxial_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust libraries/linker flags on other platforms. MATLAB and its licence are unavailable to the gate; this command
is untested there. `checkcode` is an owner step (D54). MATLAB users add the binding directories; `pkg` requires Octave.

## API

Use consistent length units; curvatures are inverse lengths, angles radians and indices dimensionless. Light travels
along increasing z with unreduced ray slopes and unfolded mirrors. Cavity wavelengths are in the cavity medium.
See [C conventions and errors](c-api.md) and [specifications](../spec/) for domains, signs and validation bounds.

Inputs are full real `double`/`single` arrays broadcasting over singleton dimensions. Any single input or struct field
selects the `_f32` export and single results; otherwise results are double. Scalar input structs contain numeric arrays;
q uses `re,im`, not MATLAB complex values. Results retain broadcast shape. `system_matrix` takes a scalar struct of
equal-length `a,b,c,d` vectors in light-travel order (maximum 64); empty vectors return identity. `version()` returns text.

C exports below are double; append `_f32` for single except for `rm_paraxial_version`. Arguments are in call order;
`scalar` means a numeric array with the broadcast shape. Input structs: matrix = `a,b,c,d`; ray = `height,slope`;
q = `re,im`; waist = `radius,position`; sums = `spherical,coma,astigmatism,petzval,distortion`.

| C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|
| `rm_paraxial_abbe_number` | `ricemath.paraxial.abbe_number()` | `index_d, index_f, index_c` | scalar |
| `rm_paraxial_axial_colour` | `ricemath.paraxial.axial_colour()` | `focal_length, abbe` | scalar |
| `rm_paraxial_beam_radius` | `ricemath.paraxial.beam_radius()` | `waist_radius, rayleigh_range, z` | scalar |
| `rm_paraxial_best_form_shape` | `ricemath.paraxial.best_form_shape()` | `lens_index, position` | scalar |
| `rm_paraxial_cardinal_points` | `ricemath.paraxial.cardinal_points()` | `m, index_in, index_out` | `power, front_focal_point, back_focal_point, front_principal_point, back_principal_point, front_nodal_point, back_nodal_point` |
| `rm_paraxial_cavity_waist` | `ricemath.paraxial.cavity_waist()` | `length, curvature_1, curvature_2, wavelength` | `radius, position` |
| `rm_paraxial_compose` | `ricemath.paraxial.compose()` | `second, first` | `a, b, c, d` |
| `rm_paraxial_curved_interface` | `ricemath.paraxial.curved_interface()` | `curvature, index_before, index_after` | `a, b, c, d` |
| `rm_paraxial_curved_mirror` | `ricemath.paraxial.curved_mirror()` | `curvature` | `a, b, c, d` |
| `rm_paraxial_determinant` | `ricemath.paraxial.determinant()` | `m` | scalar |
| `rm_paraxial_divergence_half_angle` | `ricemath.paraxial.divergence_half_angle()` | `waist_radius, wavelength, index` | scalar |
| `rm_paraxial_g_parameter` | `ricemath.paraxial.g_parameter()` | `length, curvature` | scalar |
| `rm_paraxial_gouy_phase` | `ricemath.paraxial.gouy_phase()` | `rayleigh_range, z` | scalar |
| `rm_paraxial_gouy_phase_one_pass` | `ricemath.paraxial.gouy_phase_one_pass()` | `length, curvature_1, curvature_2` | scalar |
| `rm_paraxial_grin_medium` | `ricemath.paraxial.grin_medium()` | `length, gradient` | `a, b, c, d` |
| `rm_paraxial_mirror_spot_radii` | `ricemath.paraxial.mirror_spot_radii()` | `length, curvature_1, curvature_2, wavelength` | `out_mirror_1, out_mirror_2` |
| `rm_paraxial_partial_dispersion` | `ricemath.paraxial.partial_dispersion()` | `index_short, index_long, index_f, index_c` | scalar |
| `rm_paraxial_propagation` | `ricemath.paraxial.propagation()` | `distance` | `a, b, c, d` |
| `rm_paraxial_rayleigh_range` | `ricemath.paraxial.rayleigh_range()` | `waist_radius, wavelength, index` | scalar |
| `rm_paraxial_real_refract` | `ricemath.paraxial.real_refract()` | `curvature, index_before, index_after, ray` | `height, slope` |
| `rm_paraxial_real_transfer` | `ricemath.paraxial.real_transfer()` | `distance, ray` | `height, slope` |
| `rm_paraxial_secondary_spectrum` | `ricemath.paraxial.secondary_spectrum()` | `focal_length, partial_1, abbe_1, partial_2, abbe_2` | scalar |
| `rm_paraxial_stop_shift_seidel` | `ricemath.paraxial.stop_shift_seidel()` | `sums, e` | `spherical, coma, astigmatism, petzval, distortion` |
| `rm_paraxial_surface_seidel` | `ricemath.paraxial.surface_seidel()` | `curvature, index_before, index_after, marginal, chief` | `spherical, coma, astigmatism, petzval, distortion` |
| `rm_paraxial_system_matrix` | `ricemath.paraxial.system_matrix()` | `elements: matrix vectors` | `a,b,c,d` |
| `rm_paraxial_thick_lens_focal_length` | `ricemath.paraxial.thick_lens_focal_length()` | `curvature_1, curvature_2, thickness, lens_index, medium_index` | scalar |
| `rm_paraxial_thick_lens_matrix` | `ricemath.paraxial.thick_lens_matrix()` | `curvature_1, curvature_2, thickness, lens_index, medium_index` | `a, b, c, d` |
| `rm_paraxial_thin_lens` | `ricemath.paraxial.thin_lens()` | `focal_length` | `a, b, c, d` |
| `rm_paraxial_thin_lens_image` | `ricemath.paraxial.thin_lens_image()` | `focal_length, object_distance` | `distance, magnification` |
| `rm_paraxial_thin_lens_seidel` | `ricemath.paraxial.thin_lens_seidel()` | `power, lens_index, shape, position, height, lagrange` | `spherical, coma, astigmatism, petzval, distortion` |
| `rm_paraxial_trace_ray` | `ricemath.paraxial.trace_ray()` | `m, ray` | `height, slope` |
| `rm_paraxial_transform_q` | `ricemath.paraxial.transform_q()` | `m, q` | `re, im` |
| `rm_paraxial_version` | `ricemath.paraxial.version()` | `none` | character string |
| `rm_paraxial_waist_after_system` | `ricemath.paraxial.waist_after_system()` | `m, waist, wavelength, index_in, index_out` | `radius, position` |
| `rm_paraxial_waist_from_beam` | `ricemath.paraxial.waist_from_beam()` | `beam_radius, curvature, wavelength, index` | `radius, position` |
| `rm_paraxial_wavefront_curvature` | `ricemath.paraxial.wavefront_curvature()` | `rayleigh_range, z` | scalar |

`cardinal_points` front/back coordinates refer to the input/output planes. Waist positions are relative to the
reference plane, negative before it; cavity waist position is from mirror 1. `mirror_spot_radii` returns one struct
ordered by mirror number. Only C functions in the generator’s `--list` have wrappers.

All computational functions support these two output forms:

```matlab
result = ricemath.paraxial.thin_lens(0.1);
[result, err] = ricemath.paraxial.thin_lens(0);
```

With one output, C failures throw `ricemath:paraxial:<kind_name>`: `invalid_input`, `no_value`, `null_pointer`, `panic`
or `unknown_error`. With two, success gives `err = []`; C failure gives `result = []` and a scalar error struct, with
no partial broadcast result. Wrapper shape/type/argument checks still throw. `version` has only one output.

The error struct contains `status`, `code`, `kind_name`, `message`, `set`, `position`, `field`, and `reason`. `position`
is the zero-based C argument position, or empty if absent. `code` and `status` are the encoded C status. `expected`,
`found`, `index` (`uint64`) and `expected_value`, `found_value` (`double`) appear only when their detail bits are set.
The system matrix length limit supplies `expected = 64` and the actual `found` length. Error details belong to each
call; no shared last-error state exists.

## Bits

Results preserve the Rust core’s f64/f32 bits, including signed zero, through the C gateway. Broadcasting and struct
collection preserve the selected precision; any single input selects f32. Core transcendental operations use `libm`.
Replay checks both fixture bounds and native bits.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its final line must be `GATE GREEN`. The MATLAB steps check the generated
files with `python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT (`mh_style`, `mh_lint`, `mh_metric --ci`, or
`--brief` where required), lint the C gateway with the available GCC, clang-tidy and cppcheck, build the MEX, and replay
generated fixtures against native Rust results in both precisions. No fixture is edited.

MATLAB lint exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>` on the smallest item. The example and package builder need none.

`run_tests()` runs every `matlab/tests/test_*.m`. `test_docs.m` checks example code, output (reporting differing lines),
and exported names. `test_pkg.m` builds, installs and loads with temporary prefixes and lists in an isolated process,
checks installed paths and double/single calls, then unloads, uninstalls and removes temporary files with `onCleanup`.

## Example

With the binding on the path, run `matlab/examples/example.m`. These calls cover matrices, Gaussian beams, the q law,
cavities, imaging and the two-output error form. Printed values use `%.12g`.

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
