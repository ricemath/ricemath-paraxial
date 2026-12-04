# Excel XLL (Windows desktop)

The XLL is a native add-in that calls the C library of `capi/` (see [c-api.md](c-api.md)). It adds the
same 35 functions as the other bindings, named `PARAXIAL.<ID>`, to Excel.

## Status

- 64-bit Excel for Windows only. A 32-bit Excel build does not load it.
- The add-in is **not signed** and **not published**. Owner decision D55 (2026-12-02): the XLL is never code-signed.
- Version 0.1.0 is built from a local checkout. There is no download.

## Which route

- The Office.js add-in, where it exists, runs in Excel on the web, on Mac and on Windows.
- The XLL runs in Windows desktop Excel only. It needs no web server and is faster on large sheets.
- Both routes use the same names `PARAXIAL.<ID>`. Load only one of them in a workbook.

## Functions

Units: choose one length unit for every length and wavelength. Curvature is 1/length. Refractive indices are
dimensionless. Angles are in radians. An ABCD matrix is a row of four numbers `[A, B, C, D]` (a 1x4 range) or
a 2x2 range. A ray is `[height, slope]`; a complex q is `[re, im]`.

| Excel name | Arguments | C function |
|---|---|---|
| `PARAXIAL.TRANSFORM_Q` | Transform q (length) through ABCD [A,B | `rm_paraxial_transform_q` |
| `PARAXIAL.WAIST_AFTER_SYSTEM` | Output waist [radius,position] (length) | `rm_paraxial_waist_after_system` |
| `PARAXIAL.CARDINAL_POINTS` | Power (1/length), focal, principal and nodal points (length) | `rm_paraxial_cardinal_points` |
| `PARAXIAL.G_PARAMETER` | Cavity g (dimensionless) | `rm_paraxial_g_parameter` |
| `PARAXIAL.PROPAGATION` | distance | `rm_paraxial_propagation` |
| `PARAXIAL.THIN_LENS` | focal_length | `rm_paraxial_thin_lens` |
| `PARAXIAL.CURVED_MIRROR` | curvature | `rm_paraxial_curved_mirror` |
| `PARAXIAL.CURVED_INTERFACE` | curvature, index_before, index_after | `rm_paraxial_curved_interface` |
| `PARAXIAL.COMPOSE` | second, first | `rm_paraxial_compose` |
| `PARAXIAL.TRACE_RAY` | m, ray | `rm_paraxial_trace_ray` |
| `PARAXIAL.DETERMINANT` | m | `rm_paraxial_determinant` |
| `PARAXIAL.RAYLEIGH_RANGE` | waist_radius, wavelength, index | `rm_paraxial_rayleigh_range` |
| `PARAXIAL.BEAM_RADIUS` | waist_radius, rayleigh_range, z | `rm_paraxial_beam_radius` |
| `PARAXIAL.WAVEFRONT_CURVATURE` | rayleigh_range, z | `rm_paraxial_wavefront_curvature` |
| `PARAXIAL.GOUY_PHASE` | rayleigh_range, z | `rm_paraxial_gouy_phase` |
| `PARAXIAL.DIVERGENCE_HALF_ANGLE` | waist_radius, wavelength, index | `rm_paraxial_divergence_half_angle` |
| `PARAXIAL.WAIST_FROM_BEAM` | beam_radius, curvature, wavelength, index | `rm_paraxial_waist_from_beam` |
| `PARAXIAL.CAVITY_WAIST` | length, curvature_1, curvature_2, wavelength | `rm_paraxial_cavity_waist` |
| `PARAXIAL.GOUY_PHASE_ONE_PASS` | length, curvature_1, curvature_2 | `rm_paraxial_gouy_phase_one_pass` |
| `PARAXIAL.THICK_LENS_MATRIX` | curvature_1, curvature_2, thickness, lens_index, medium_index | `rm_paraxial_thick_lens_matrix` |
| `PARAXIAL.THICK_LENS_FOCAL_LENGTH` | curvature_1, curvature_2, thickness, lens_index, medium_index | `rm_paraxial_thick_lens_focal_length` |
| `PARAXIAL.THIN_LENS_IMAGE` | focal_length, object_distance | `rm_paraxial_thin_lens_image` |
| `PARAXIAL.SURFACE_SEIDEL` | curvature, index_before, index_after, marginal, chief | `rm_paraxial_surface_seidel` |
| `PARAXIAL.MIRROR_SPOT_RADII` | length, curvature_1, curvature_2, wavelength | `rm_paraxial_mirror_spot_radii` |
| `PARAXIAL.SYSTEM_MATRIX` | elements | `rm_paraxial_system_matrix` |
| `PARAXIAL.ABBE_NUMBER` | index_d, index_f, index_c | `rm_paraxial_abbe_number` |
| `PARAXIAL.PARTIAL_DISPERSION` | index_short, index_long, index_f, index_c | `rm_paraxial_partial_dispersion` |
| `PARAXIAL.AXIAL_COLOUR` | focal_length, abbe | `rm_paraxial_axial_colour` |
| `PARAXIAL.SECONDARY_SPECTRUM` | focal_length, partial_1, abbe_1, partial_2, abbe_2 | `rm_paraxial_secondary_spectrum` |
| `PARAXIAL.GRIN_MEDIUM` | length, gradient | `rm_paraxial_grin_medium` |
| `PARAXIAL.REAL_REFRACT` | curvature, index_before, index_after, ray | `rm_paraxial_real_refract` |
| `PARAXIAL.REAL_TRANSFER` | distance, ray | `rm_paraxial_real_transfer` |
| `PARAXIAL.STOP_SHIFT_SEIDEL` | sums, e | `rm_paraxial_stop_shift_seidel` |
| `PARAXIAL.THIN_LENS_SEIDEL` | power, lens_index, shape, position, height, lagrange | `rm_paraxial_thin_lens_seidel` |
| `PARAXIAL.BEST_FORM_SHAPE` | lens_index, position | `rm_paraxial_best_form_shape` |

Enum numbers used by the add-in: value types `xltypeNum` 1, `xltypeStr` 2, `xltypeErr` 16, `xltypeMulti` 64;
error codes `xlerrValue` 15 and `xlerrNum` 36. The XLL registers each function with the Excel type string
of its shape (`Q` for a value or range, `B` for a double, `$` for thread-safe).

## Errors

- `#NUM!`: the C function reports a domain error (for example a negative waist radius or a singular matrix).
- `#VALUE!`: an argument is not a number, a range has the wrong shape, or Excel cannot coerce it.

## Build

Run `tools/gate.sh`. The XLL steps need mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust target
`x86_64-pc-windows-gnu` and, for the harness, wine. A step that finds a tool missing prints `SKIPPED`.
The output is `target/xll/ricemath_paraxial.xll`. The build has no signing step and no certificate placeholder.

## Install and unblock

These are owner steps. The factory does not install the add-in.

1. Copy `ricemath_paraxial.xll` to a trusted folder.
2. The add-in is never signed (D55). Right-click the file, choose Properties, tick **Unblock** on the General
   tab and press OK. Do this before Excel loads the file.
3. In Excel choose File > Options > Add-ins. Set Manage to Excel Add-ins, press Go, press Browse, select the
   file and press OK.
4. Windows SmartScreen or Excel may warn that the add-in is from an unsigned publisher. The warning is
   expected for an unsigned add-in. Continue only for a file that you built yourself.

## The declarations

`excel-xll/src/xll_abi.h` holds our own text of the Excel interface declarations, written from the public
reference. They carry the licence of this crate (MIT OR Apache-2.0). No Microsoft SDK file is in the tree or fetched. The size checks (`_Static_assert` on the size of
`XLOPER12` and the offset of its type field) pin the layout, so a wrong declaration fails the build.

## Lint and tests

- gcc flags: `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror` and the conversion, shadow, cast and null checks of `XLL_FLAGS` in `tools/gate.sh`.
- `clang-tidy` with `excel-xll/.clang-tidy` and `cppcheck --platform=win64`.
- The harness `target/xll/harness.exe` runs under wine. Its prefix is `target/xll/wine`.
- The DLL overrides are `WINEDLLOVERRIDES="mscoree,mshtml="`, so wine does not ask for Mono or Gecko.
- The exception syntax of the lint rule is a `NOLINT(<check>): <reason>` comment on the smallest line; each one is counted in `tools/lint/baseline.txt`.
- The harness replays every fixture row, checks bit parity with the C library, and checks this document: it
  names every registered Excel id and its example block equals the output of the exported UDFs.

## Example

The harness prints three UDF results of different modules (lens matrix, cavity, Gaussian beam) and one
`#NUM!` case, with 12 significant digits. It compares them with this block and prints the first differing line.

<!-- expected output of the XLL harness example -->
```text
=PARAXIAL.THIN_LENS(0.1) -> {1, 0, -10, 1}
=PARAXIAL.G_PARAMETER(0.5, 2) -> 0
=PARAXIAL.RAYLEIGH_RANGE(0.001, 1.064e-06, 1) -> 2.95262467443
=PARAXIAL.RAYLEIGH_RANGE(-0.001, 1.064e-06, 1) -> #NUM!
```
