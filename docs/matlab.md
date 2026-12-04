# MATLAB and Octave

## Status

The MATLAB/Octave functions are not published. The checkout supplies 35 optical functions and `version` in
`ricemath.paraxial`, backed by the C library through one statically linked MEX gateway. No File Exchange upload has been
made. The package tarball contains a binary for the host on which it was built; rebuild for another operating system,
architecture or MEX ABI.

## Build with Octave

Install Octave 8 or later, its development tools (`mkoctfile`), Rust and Python 3. From the repository root, use the
same native build commands as the gate:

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

`build_pkg(out_dir, mex_file)` returns the absolute tarball path. Choose an output directory outside the checkout. It
stages the source support files, generated namespace, supplied MEX binary, DESCRIPTION, INDEX from the generator's
`--list`, and both licences there. Temporary staging is removed on return. No build product is written into the source
tree. Octave's usual local package prefix is used above; the tests instead use temporary prefixes and package list
files. After installation, a new Octave session needs only `pkg load ricemath-paraxial`.

## Build with MATLAB

Build the C static library first. On a Linux host with a MATLAB C compiler set up through `mex -setup C`, run this
command from the repository root:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_paraxial_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_paraxial_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Adjust native library names and linker flags for other platforms. MATLAB and its licence are not available to the gate;
this command is not gate-tested. MATLAB `checkcode` is an owner step (D54). The Octave `pkg` builder requires Octave;
MATLAB users add the three binding directories directly.

## API

Use the same length unit for all distances, radii and vacuum wavelengths. Curvatures are inverse lengths, angles are
radians and indices are dimensionless. Light travels along increasing z; ray slopes are not reduced by refractive index.
Mirrors are unfolded. Cavity wavelengths are wavelength in the cavity medium. See [C conventions and error
codes](c-api.md) and the [specifications](../spec/) for domains, signs and validation bounds.

Inputs are full real `double` or `single` arrays. If any numeric input or struct field is `single`, the call uses the
`_f32` C export and returns single fields; otherwise it uses the double export. Inputs broadcast over singleton
dimensions. A structured input is a scalar struct whose fields hold numeric arrays; complex q is a struct with `re` and
`im`, not a MATLAB complex number. Results retain the broadcast shape. `system_matrix` instead accepts a scalar struct
of equal-length vectors `a,b,c,d`, in light-travel order, with at most 64 elements; empty vectors return identity.
`version()` returns a character string.

In the table, each C export is written in full for double; append `_f32` for single except for `rm_paraxial_version`.
Each MATLAB call accepts the arguments shown in their exact order. `scalar` means a numeric array with the broadcast
shape. Struct abbreviations: matrix = `a,b,c,d`; ray = `height,slope`; q = `re,im`; waist = `radius,position`; image =
`distance,magnification`; sums = `spherical,coma,astigmatism,petzval,distortion`. Cardinal fields are listed below.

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

`cardinal_points` front coordinates refer to the input plane and back coordinates to the output plane. Waist position is
relative to its reference plane, negative before it; cavity waist position is measured from mirror 1.
`mirror_spot_radii` returns one struct, ordered by mirror number, rather than two numeric outputs. The wrapper covers
the functions in the generator's `--list`; C exports outside that list have no MATLAB wrapper in this release.

All computational functions support these two output forms:

```matlab
result = ricemath.paraxial.thin_lens(0.1);
[result, err] = ricemath.paraxial.thin_lens(0);
```

With one output, a C failure throws `ricemath:paraxial:<kind_name>`, including `ricemath:paraxial:invalid_input` and
`ricemath:paraxial:no_value`. Other C kinds are `null_pointer`, `panic`, and `unknown_error`. With two outputs, success
gives `err = []`; a C failure gives `result = []` and a scalar error struct. There is no partial broadcast result.
Wrapper shape/type/argument checks still throw even when two outputs are requested. `version` has only one output.

The error struct contains `status`, `code`, `kind_name`, `message`, `set`, `position`, `field`, and `reason`. `position`
is the zero-based C argument position, or empty if absent. `code` and `status` are the encoded C status. `expected`,
`found`, `index` (`uint64`) and `expected_value`, `found_value` (`double`) appear only when their detail bits are set.
The system matrix length limit supplies `expected = 64` and the actual `found` length. Error details belong to each
call; no shared last-error state exists.

## Bits

The gateway calls the C library, which calls Rust without adding optical formulas. Successful numeric results preserve
the core's f64 or f32 bits, including signed zero. Struct field collection and broadcasting change shape, not the
precision of the selected C call. Mixed inputs select f32 if any input is single. All transcendental operations in the
core use `libm`. Fixture bounds and native bit comparisons are distinct checks; the replay validates both.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its final line must be `GATE GREEN`. The MATLAB steps check the generated
files with `python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT (`mh_style`, `mh_lint`, `mh_metric --ci`, or
`--brief` where required), lint the C gateway with the available GCC, clang-tidy and cppcheck, build the MEX, and replay
generated fixtures against native Rust results in both precisions. No fixture is edited.

MATLAB lint exceptions use only `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style --
<reason>` on the smallest necessary item. No exception is needed by the example or package builder.

The gate's Octave command adds `matlab/tests` and calls `run_tests()`, which runs every `test_*.m` file. `test_docs.m`
compares the script and its captured output with the blocks below, naming a differing output line, and checks the
exported function names. `test_pkg.m` builds and installs into temporary package prefixes and lists in an isolated
Octave process, loads the package, checks installed function paths and calls double and single functions, then unloads,
uninstalls and removes its temporary folders using `onCleanup`. The Octave tests must finish in under one minute. MATLAB
`checkcode` remains an owner check.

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
