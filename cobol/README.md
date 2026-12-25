# ricemath-paraxial, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
Each function takes plain numbers and gives back a number or a clear error.

The COBOL programs call the C library of ricemath-paraxial. They add no formula, so each result has the same bits as the Rust result.
The copybooks in `cobol/copybooks/` give the structs, the status codes and the limits of the C header.

## Install

You need GnuCOBOL 3 or later (`cobc`) and the C library. Build the C library in the repository, then build your program:

```sh
cargo build --release -p ricemath-paraxial-capi
cobc -x -static -I cobol/copybooks -o myprogram myprogram.cob \
  -L target/release -l ricemath_paraxial_capi -Q "-Wl,-rpath,$PWD/target/release"
```

Use `-static` so that `CALL` finds the C names at link time. Start a COBOL source file with `>>SOURCE FORMAT IS FREE` to use the copybooks as they are.

## How to call the functions

Each function has the name `rm_paraxial_` and the name of this page. Each call returns a status in `RETURNING`; 0 is success.
The call writes its result to the last output item only when the status is 0.
A `double` is `COMP-2`. A `float` is `COMP-1`. A 32-bit integer is `BINARY-LONG`. A size is `BINARY-DOUBLE UNSIGNED`.
A number that the C function takes by value is passed `BY VALUE`, and it must be a `COMP-2` item: a literal such as `1.5` is passed as an integer and gives a wrong result.
A struct and an output go `BY REFERENCE`.

Copy a struct with `COPY RMPRAYMATRIX REPLACING LEADING ==XPFX== BY ==LENS==.` The fields are then `LENS-A`, `LENS-B`, `LENS-C` and `LENS-D`.
The struct copybooks are `RMPRAYMATRIX`, `RMPRAY`, `RMPCOMPLEX`, `RMPWAIST`, `RMPIMAGE`, `RMPCARDINALPOINTSRESULT` and `RMPSEIDELSUMS`. Add `F32` to the name for the `float` form and `T` for a table of 64 structs.
`RMPCONST` has the status kinds and `RMPDET` has the error detail.

**Single precision:** GnuCOBOL passes a `COMP-1` item `BY VALUE` as a `double`, so a C function that takes a `float` by value gets a wrong number. The functions with the ending `_f32` and a `float` argument are not called from COBOL; use the `double` function. The `_f32` functions that take only structs and integers (for example `compose_f32`, `trace_ray_f32`, `determinant_f32`, `transform_q_f32` and `matrix_power_f32`) work, with `COMP-1` structs.

## Errors

Every function returns a status. Pass a detail struct (`RMPDET`) to learn more; pass `BY VALUE` a zero `BINARY-DOUBLE UNSIGNED` item for no detail.
A status of 0 is success. Any other status is the kind plus 256 times (the position of the argument + 1). The kind is `MOD(status, 256)`:

- 1 `invalid_input`: an input is not allowed, for example NaN, or a negative length. The field of the detail names the input.
- 2 `no_value`: the inputs are allowed but the result is not a finite number.
- 3 `null_pointer`: a pointer that must not be null was null.
- 4 `panic`: an internal fault. This should not happen.
- 5 `unknown_error`: an error with no other kind.

`rm_paraxial_error_kind` gives the kind of a status. `rm_paraxial_error_kind_name` gives its name as a C string, and `rm_paraxial_version` gives the version. Both give a pointer: use `RETURNING` a `POINTER` item and `SET ADDRESS OF` an item in the `LINKAGE SECTION`.
The detail has the fields `field` and `reason` as C strings that end with a zero byte. The program `cobol/tests/errors.cob` shows each kind.

## Example

This program joins a lens of focal length 100 and a gap of 100 into one system, sends a ray of height 5 through it, and finds the Rayleigh range of a beam of waist 1 and wavelength 0.001064. All lengths are in millimetres.

```cobol
>>SOURCE FORMAT IS FREE
*> A thin lens of focal length 100 mm, then 100 mm of free space: the ray matrix of the system,
*> a ray through it, and the Rayleigh range of a 1 mm waist at 1.064 um.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMPDET REPLACING LEADING ==XPFX== BY ==DET==.
COPY RMPRAYMATRIX REPLACING LEADING ==XPFX== BY ==LENS==.
COPY RMPRAYMATRIX REPLACING LEADING ==XPFX== BY ==GAP==.
COPY RMPRAYMATRIX REPLACING LEADING ==XPFX== BY ==SYS==.
COPY RMPRAY REPLACING LEADING ==XPFX== BY ==RAY-IN==.
COPY RMPRAY REPLACING LEADING ==XPFX== BY ==RAY-OUT==.
01 WS-FOCAL COMP-2 VALUE 100.
01 WS-DISTANCE COMP-2 VALUE 100.
01 WS-WAIST COMP-2 VALUE 1.
01 WS-WAVELENGTH COMP-2 VALUE 0.001064.
01 WS-INDEX COMP-2 VALUE 1.
01 WS-RANGE COMP-2.
01 WS-STATUS BINARY-LONG.
01 WS-SHOW PIC -9(4).9(6).
01 WS-SHOW2 PIC -9(4).9(6).
PROCEDURE DIVISION.
MAIN-PARA.
    CALL "rm_paraxial_thin_lens" USING BY VALUE WS-FOCAL BY REFERENCE LENS DET RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    CALL "rm_paraxial_propagation" USING BY VALUE WS-DISTANCE BY REFERENCE GAP DET RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    *> The first matrix is the first element that the light meets: the lens. Then the gap.
    CALL "rm_paraxial_compose" USING BY REFERENCE GAP LENS SYS DET RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    MOVE SYS-A TO WS-SHOW
    DISPLAY "A = " WS-SHOW
    MOVE SYS-B TO WS-SHOW
    DISPLAY "B = " WS-SHOW
    MOVE SYS-C TO WS-SHOW
    DISPLAY "C = " WS-SHOW
    MOVE SYS-D TO WS-SHOW
    DISPLAY "D = " WS-SHOW
    MOVE 5 TO RAY-IN-HEIGHT
    MOVE 0 TO RAY-IN-SLOPE
    CALL "rm_paraxial_trace_ray" USING BY REFERENCE SYS RAY-IN RAY-OUT DET RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    MOVE RAY-OUT-HEIGHT TO WS-SHOW
    MOVE RAY-OUT-SLOPE TO WS-SHOW2
    DISPLAY "ray height = " WS-SHOW ", slope = " WS-SHOW2
    CALL "rm_paraxial_rayleigh_range" USING BY VALUE WS-WAIST WS-WAVELENGTH WS-INDEX
        BY REFERENCE WS-RANGE DET RETURNING WS-STATUS
    PERFORM CHECK-STATUS
    MOVE WS-RANGE TO WS-SHOW
    DISPLAY "Rayleigh range = " WS-SHOW
    MOVE 0 TO RETURN-CODE
    STOP RUN.

CHECK-STATUS.
    IF WS-STATUS NOT = 0
        DISPLAY "error: status " WS-STATUS " field " DET-FIELD " reason " DET-REASON
        MOVE 1 TO RETURN-CODE
        STOP RUN
    END-IF.
```

Its output is:

```
A =  0000.000000
B =  0100.000000
C = -0000.010000
D =  0001.000000
ray height =  0000.000000, slope = -0000.050000
Rayleigh range =  2952.624674
```

The ray leaves with height 0 and slope -0.05: it crosses the axis at the focus, 100 after the lens.

## What COBOL cannot call

These Rust functions are not in the C library, so a COBOL program cannot call them: the batch functions and the functions with an uncertainty (`_u` and `_propagate`). Use the Rust library or another language page for them. Exception: the `_propagate` form of the functions in the section "Numbers with an uncertainty" has a -U entry and is callable.

Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

The `double` functions below are all callable. The `_f32` functions with a `float` argument are not callable, as the section "How to call the functions" says.

## Functions

Each section shows the COBOL call, then what the function does, its inputs with their units, and its result.

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**COBOL call:** `CALL "rm_paraxial_propagation" USING BY VALUE distance (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**COBOL call:** `CALL "rm_paraxial_thin_lens" USING BY VALUE focal_length (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**COBOL call:** `CALL "rm_paraxial_curved_mirror" USING BY VALUE curvature (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**COBOL call:** `CALL "rm_paraxial_curved_interface" USING BY VALUE curvature (COMP-2) BY VALUE index_before (COMP-2) BY VALUE index_after (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**COBOL call:** `CALL "rm_paraxial_compose" USING BY REFERENCE second (RMPRAYMATRIX) BY REFERENCE first (RMPRAYMATRIX) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**COBOL call:** `CALL "rm_paraxial_trace_ray" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE ray (RMPRAY) BY REFERENCE out (RMPRAY) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr>. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**COBOL call:** `CALL "rm_paraxial_determinant" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**COBOL call:** `CALL "rm_paraxial_rayleigh_range" USING BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**COBOL call:** `CALL "rm_paraxial_beam_radius" USING BY VALUE waist_radius (COMP-2) BY VALUE rayleigh_range (COMP-2) BY VALUE z (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**COBOL call:** `CALL "rm_paraxial_wavefront_curvature" USING BY VALUE rayleigh_range (COMP-2) BY VALUE z (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**COBOL call:** `CALL "rm_paraxial_gouy_phase" USING BY VALUE rayleigh_range (COMP-2) BY VALUE z (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**COBOL call:** `CALL "rm_paraxial_divergence_half_angle" USING BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**COBOL call:** `CALL "rm_paraxial_waist_from_beam" USING BY VALUE beam_radius (COMP-2) BY VALUE curvature (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (RMPWAIST) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**COBOL call:** `CALL "rm_paraxial_transform_q" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE q (RMPCOMPLEX) BY REFERENCE out (RMPCOMPLEX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**COBOL call:** `CALL "rm_paraxial_waist_after_system" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE waist (RMPWAIST) BY VALUE wavelength (COMP-2) BY VALUE index_in (COMP-2) BY VALUE index_out (COMP-2) BY REFERENCE out (RMPWAIST) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**COBOL call:** `CALL "rm_paraxial_g_parameter" USING BY VALUE length (COMP-2) BY VALUE curvature (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**COBOL call:** `CALL "rm_paraxial_cavity_waist" USING BY VALUE length (COMP-2) BY VALUE curvature_1 (COMP-2) BY VALUE curvature_2 (COMP-2) BY VALUE wavelength (COMP-2) BY REFERENCE out (RMPWAIST) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**COBOL call:** `CALL "rm_paraxial_gouy_phase_one_pass" USING BY VALUE length (COMP-2) BY VALUE curvature_1 (COMP-2) BY VALUE curvature_2 (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**COBOL call:** `CALL "rm_paraxial_thick_lens_matrix" USING BY VALUE curvature_1 (COMP-2) BY VALUE curvature_2 (COMP-2) BY VALUE thickness (COMP-2) BY VALUE lens_index (COMP-2) BY VALUE medium_index (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**COBOL call:** `CALL "rm_paraxial_thick_lens_focal_length" USING BY VALUE curvature_1 (COMP-2) BY VALUE curvature_2 (COMP-2) BY VALUE thickness (COMP-2) BY VALUE lens_index (COMP-2) BY VALUE medium_index (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is <abbr title="A system with zero focusing power and no finite axial focal points.">[afocal](https://en.wikipedia.org/wiki/Afocal_system)</abbr>) so the focal length is infinite.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**COBOL call:** `CALL "rm_paraxial_thin_lens_image" USING BY VALUE focal_length (COMP-2) BY VALUE object_distance (COMP-2) BY REFERENCE out (RMPIMAGE) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**COBOL call:** `CALL "rm_paraxial_cardinal_points" USING BY REFERENCE m (RMPRAYMATRIX) BY VALUE index_in (COMP-2) BY VALUE index_out (COMP-2) BY REFERENCE out (RMPCARDINALPOINTSRESULT) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr>.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**COBOL call:** `CALL "rm_paraxial_surface_seidel" USING BY VALUE curvature (COMP-2) BY VALUE index_before (COMP-2) BY VALUE index_after (COMP-2) BY REFERENCE marginal (RMPRAY) BY REFERENCE chief (RMPRAY) BY REFERENCE out (RMPSEIDELSUMS) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**COBOL call:** `CALL "rm_paraxial_grin_medium" USING BY VALUE length (COMP-2) BY VALUE gradient (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**COBOL call:** `CALL "rm_paraxial_real_refract" USING BY VALUE curvature (COMP-2) BY VALUE index_before (COMP-2) BY VALUE index_after (COMP-2) BY REFERENCE ray (RMPRAY) BY REFERENCE out (RMPRAY) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**COBOL call:** `CALL "rm_paraxial_real_transfer" USING BY VALUE distance (COMP-2) BY REFERENCE ray (RMPRAY) BY REFERENCE out (RMPRAY) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**COBOL call:** `CALL "rm_paraxial_abbe_number" USING BY VALUE index_d (COMP-2) BY VALUE index_f (COMP-2) BY VALUE index_c (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**COBOL call:** `CALL "rm_paraxial_partial_dispersion" USING BY VALUE index_short (COMP-2) BY VALUE index_long (COMP-2) BY VALUE index_f (COMP-2) BY VALUE index_c (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**COBOL call:** `CALL "rm_paraxial_axial_colour" USING BY VALUE focal_length (COMP-2) BY VALUE abbe (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**COBOL call:** `CALL "rm_paraxial_secondary_spectrum" USING BY VALUE focal_length (COMP-2) BY VALUE partial_1 (COMP-2) BY VALUE abbe_1 (COMP-2) BY VALUE partial_2 (COMP-2) BY VALUE abbe_2 (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**COBOL call:** `CALL "rm_paraxial_stop_shift_seidel" USING BY REFERENCE sums (RMPSEIDELSUMS) BY VALUE e (COMP-2) BY REFERENCE out (RMPSEIDELSUMS) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**COBOL call:** `CALL "rm_paraxial_thin_lens_seidel" USING BY VALUE power (COMP-2) BY VALUE lens_index (COMP-2) BY VALUE shape (COMP-2) BY VALUE position (COMP-2) BY VALUE height (COMP-2) BY VALUE lagrange (COMP-2) BY REFERENCE out (RMPSEIDELSUMS) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**COBOL call:** `CALL "rm_paraxial_best_form_shape" USING BY VALUE lens_index (COMP-2) BY VALUE position (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**COBOL call:** `CALL "rm_paraxial_mode_overlap" USING BY REFERENCE q1 (RMPCOMPLEX) BY REFERENCE q2 (RMPCOMPLEX) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**COBOL call:** `CALL "rm_paraxial_system_image" USING BY REFERENCE m (RMPRAYMATRIX) BY VALUE object_distance (COMP-2) BY REFERENCE out (RMPIMAGE) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**COBOL call:** `CALL "rm_paraxial_matrix_from_cardinal" USING BY VALUE power (COMP-2) BY VALUE front_principal_point (COMP-2) BY VALUE back_principal_point (COMP-2) BY VALUE index_in (COMP-2) BY VALUE index_out (COMP-2) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**COBOL call:** `CALL "rm_paraxial_round_trip_stability" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**COBOL call:** `CALL "rm_paraxial_round_trip_q" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE out (RMPCOMPLEX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**COBOL call:** `CALL "rm_paraxial_round_trip_gouy" USING BY REFERENCE m (RMPRAYMATRIX) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**COBOL call:** `CALL "rm_paraxial_rayleigh_range_m2" USING BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY VALUE m2 (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**COBOL call:** `CALL "rm_paraxial_divergence_half_angle_m2" USING BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY VALUE m2 (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**COBOL call:** `CALL "rm_paraxial_gouy_phase_hermite_gauss" USING BY VALUE rayleigh_range (COMP-2) BY VALUE z (COMP-2) BY VALUE m (BINARY-LONG UNSIGNED) BY VALUE n (BINARY-LONG UNSIGNED) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**COBOL call:** `CALL "rm_paraxial_gouy_phase_laguerre_gauss" USING BY VALUE rayleigh_range (COMP-2) BY VALUE z (COMP-2) BY VALUE p (BINARY-LONG UNSIGNED) BY VALUE l (BINARY-LONG) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**COBOL call:** `CALL "rm_paraxial_matrix_power" USING BY REFERENCE m (RMPRAYMATRIX) BY VALUE n (BINARY-LONG UNSIGNED) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### hermite_gauss_amplitude

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**COBOL call:** `CALL "rm_paraxial_hermite_gauss_amplitude" USING BY VALUE l (BINARY-LONG UNSIGNED) BY VALUE m (BINARY-LONG UNSIGNED) BY VALUE x (COMP-2) BY VALUE y (COMP-2) BY VALUE z (COMP-2) BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (RMPCOMPLEX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### hermite_gauss_intensity

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**COBOL call:** `CALL "rm_paraxial_hermite_gauss_intensity" USING BY VALUE l (BINARY-LONG UNSIGNED) BY VALUE m (BINARY-LONG UNSIGNED) BY VALUE x (COMP-2) BY VALUE y (COMP-2) BY VALUE z (COMP-2) BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### laguerre_gauss_amplitude

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**COBOL call:** `CALL "rm_paraxial_laguerre_gauss_amplitude" USING BY VALUE p (BINARY-LONG UNSIGNED) BY VALUE l (BINARY-LONG) BY VALUE r (COMP-2) BY VALUE phi (COMP-2) BY VALUE z (COMP-2) BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (RMPCOMPLEX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### laguerre_gauss_intensity

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**COBOL call:** `CALL "rm_paraxial_laguerre_gauss_intensity" USING BY VALUE p (BINARY-LONG UNSIGNED) BY VALUE l (BINARY-LONG) BY VALUE r (COMP-2) BY VALUE phi (COMP-2) BY VALUE z (COMP-2) BY VALUE waist_radius (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### elliptical_gauss_amplitude

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**COBOL call:** `CALL "rm_paraxial_elliptical_gauss_amplitude" USING BY VALUE x (COMP-2) BY VALUE y (COMP-2) BY VALUE z (COMP-2) BY VALUE waist_x (COMP-2) BY VALUE waist_y (COMP-2) BY VALUE z0_x (COMP-2) BY VALUE z0_y (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out (RMPCOMPLEX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waist_x`, `waist_y`: waist radii, above 0. `z0_x`, `z0_y`: focus positions, finite. `wavelength`, `index`: above 0 and finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**COBOL call:** `CALL "rm_paraxial_mirror_spot_radii" USING BY VALUE length (COMP-2) BY VALUE curvature_1 (COMP-2) BY VALUE curvature_2 (COMP-2) BY VALUE wavelength (COMP-2) BY REFERENCE out_mirror_1 (COMP-2) BY REFERENCE out_mirror_2 (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**COBOL call:** `CALL "rm_paraxial_mode_matching_distances" USING BY VALUE waist_in (COMP-2) BY VALUE waist_out (COMP-2) BY VALUE focal_length (COMP-2) BY VALUE wavelength (COMP-2) BY VALUE index (COMP-2) BY REFERENCE out_distance_in (COMP-2) BY REFERENCE out_distance_out (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**COBOL call:** `CALL "rm_paraxial_achromat_powers" USING BY VALUE power (COMP-2) BY VALUE abbe_1 (COMP-2) BY VALUE abbe_2 (COMP-2) BY REFERENCE out_power_1 (COMP-2) BY REFERENCE out_power_2 (COMP-2) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**COBOL call:** `CALL "rm_paraxial_system_seidel" USING BY REFERENCE curvatures (COMP-2 table) BY VALUE curvatures_len (BINARY-DOUBLE UNSIGNED) BY REFERENCE indices (COMP-2 table) BY VALUE indices_len (BINARY-DOUBLE UNSIGNED) BY REFERENCE gaps (COMP-2 table) BY VALUE gaps_len (BINARY-DOUBLE UNSIGNED) BY REFERENCE marginal (RMPRAY) BY REFERENCE chief (RMPRAY) BY REFERENCE out (RMPSEIDELSUMS) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**COBOL call:** `CALL "rm_paraxial_system_matrix" USING BY REFERENCE elements (table of RMPRAYMATRIXT) BY VALUE elements_len (BINARY-DOUBLE UNSIGNED) BY REFERENCE out (RMPRAYMATRIX) BY REFERENCE detail (RMPDET) RETURNING status`

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

## Numbers with an uncertainty (-U entries)

A -U entry is a copybook `RMPU<NAME>` and a call of the C function `rm_paraxial_<name>_propagate`. COBOL cannot pass a struct by value, so the `_u` form is not called. Set `XPFX-VALUE` and `XPFX-STD-DEV` in the order of the plain call, and the integer arguments after them. Pass the address of `XPFX-VALUE(1)`, `XPFX-STD-DEV(1)`, a correlation matrix (row-major, or a null pointer for the identity), `XPFX-OUT(1)`, `XPFX-GRAD(1)` and a detail struct or a null pointer.

Notes: the plain call does not change. `XPFX-OUT-VALUE` has the same bits as the plain result. The variance uses the full gradient and the correlation matrix. A caller must read `XPFX-OUT-NOTE` after each call: 0 none, 1 near_limit, 2 unavailable; the note is kind + 256 * (zero-based input position + 1). A note is not an error.

Functions with a -U entry: `abbe_number`, `achromat_powers`, `axial_colour`, `beam_radius`, `best_form_shape`, `cardinal_points`, `cavity_waist`, `compose`, `curved_interface`, `curved_mirror`, `determinant`, `divergence_half_angle`, `divergence_half_angle_m2`, `g_parameter`, `gouy_phase`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `gouy_phase_one_pass`, `grin_medium`, `matrix_from_cardinal`, `matrix_power`, `mirror_spot_radii`, `mode_matching_distances`, `mode_overlap`, `partial_dispersion`, `propagation`, `rayleigh_range`, `rayleigh_range_m2`, `real_refract`, `real_transfer`, `round_trip_gouy`, `round_trip_q`, `round_trip_stability`, `secondary_spectrum`, `stop_shift_seidel`, `surface_seidel`, `system_image`, `thick_lens_focal_length`, `thick_lens_matrix`, `thin_lens`, `thin_lens_image`, `thin_lens_seidel`, `trace_ray`, `transform_q`, `waist_after_system`, `waist_from_beam`, `wavefront_curvature`.

```cobol
       COPY RMPUGPARAMETER REPLACING LEADING ==XPFX== BY ==GP==.
```

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

- **Unreleased:** the COBOL binding with copybooks, tests, an example and this page.

## Technical notes

Run `cobol/check.sh` after `cargo build --release -p ricemath-paraxial-capi`. It builds and runs `tests/replay.cob` (every function against the stored test values, and one call of each function that has no stored values), `tests/uncertain.cob` (the -U entries), `tests/errors.cob` and `examples/example.cob`. A missing `cobc` is an error. `cobol/tools/gen_dispatch.py` writes the copybooks and `tests/replay_dispatch.cob` from the header.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
