# Plain calls and uncertainty scope

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

Not in this language: rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

Ada: all 47 functions with an uncertain form in the C header have a form with `U.Measured` inputs (see the section "Ada uncertain forms" below and `docs/ada.md`).

Fortran: `rayleigh_range`, `beam_radius`, `wavefront_curvature` and `gouy_phase` accept `measured` values under the same generic name (module `ricemath_paraxial_uncertain`, see `fortran/README.md`). The other functions are not yet done in Fortran.

COBOL: the `_propagate` form of the first half of the functions (task COBOL-1) and of the second half (task COBOL-2), 47 in all, has a `-U` entry (copybook `RMPU<NAME>` and a call of the C function; see `cobol/README.md`). COBOL cannot pass a struct by value, so the `_u` form is not called. The section "COBOL -U forms: functions still missing" lists the two halves; none is missing now.

Plain calls keep their existing signatures and result bits. This page describes which functions can accept uncertain real inputs in a future release.

## Function scope


F means finite. All floating inputs and record fields must be finite; positive and
nonzero limits add to that rule. Nonfinite arithmetic results are rejected. These
representability edges depend on f32/f64 and intermediate products: uncertainty
must stay inside the valid domain, including intermediates. A domain error is not
a numeric jump and has no opposite-side numeric slope. Integer arguments remain
exact even in mixed real/integer functions. Small records (including matrices,
rays and complex numbers) are in scope. No scalar API takes a callback or owns a
data table. Float operations and constructors are helpers, outside the pilot.


| Function | Decision and input limits | Seams | Source |
| --- | --- | --- | --- |
| `matrix::propagation` | In scope; distance F | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::thin_lens` | In scope; focal_length F, nonzero | f=0 excluded pole | [src/matrix.rs](../src/matrix.rs) |
| `matrix::curved_mirror` | In scope; curvature F | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::curved_interface` | In scope; curvature F; both indices >0 | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::compose` | In scope; all entries of both matrices F; done: `compose_u`, `compose_propagate` (8 inputs in field order) | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::grin_medium` | In scope; length F; gradient >=0 | G: gradient=0; abs(gradient*length)=1e-4 | [src/matrix.rs](../src/matrix.rs) |
| `matrix::matrix_power` | In scope; matrix entries F; n u32; done: `matrix_power_u`, `matrix_power_propagate` | integer n is exact; polynomial for each n, no real-input seam | [src/matrix.rs](../src/matrix.rs) |
| `matrix::system_matrix` | Out: slice input | array reduction | [src/matrix.rs](../src/matrix.rs) |
| `matrix::trace_ray` | In scope; matrix entries and ray height/slope F; done: `trace_ray_u`, `trace_ray_propagate` | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::real_refract` | In scope; curvature F; indices >0; ray F; b>0, disc>=0, cos_i>0, k>=0, dz>0 | R: grazing disc=0; TIR k=0; forward-incidence and dz=0 edges | [src/matrix.rs](../src/matrix.rs) |
| `matrix::real_transfer` | In scope; distance and ray F | none | [src/matrix.rs](../src/matrix.rs) |
| `matrix::determinant` | In scope; matrix entries F; done: `determinant_u`, `determinant_propagate` | none | [src/matrix.rs](../src/matrix.rs) |
| `gaussian::rayleigh_range` | In scope; waist_radius,wavelength,index >0 | none | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::beam_radius` | In scope; waist_radius,rayleigh_range >0; z F | none; z=0 is smooth | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::wavefront_curvature` | In scope; rayleigh_range >0; z F | none; z=0 is smooth | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::gouy_phase` | In scope; rayleigh_range >0; z F | none; atan2 stays in its right half-plane | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::divergence_half_angle` | In scope; waist_radius,wavelength,index >0 | none | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::waist_from_beam` | In scope; beam_radius,wavelength,index >0; curvature F | none; curvature=0 is smooth | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::rayleigh_range_m2` | In scope; waist_radius,wavelength,index >0; m2>=1 | m2=1 is a domain edge; no formula switch | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::divergence_half_angle_m2` | In scope; waist_radius,wavelength,index >0; m2>=1 | m2=1 is a domain edge; no formula switch | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::gouy_phase_hermite_gauss` | In scope; rayleigh_range >0; z F; m,n u32 exact | none for fixed integer orders | [src/gaussian.rs](../src/gaussian.rs) |
| `gaussian::gouy_phase_laguerre_gauss` | In scope; rayleigh_range >0; z F; p u32,l i32 exact | abs(l) is an integer operation, no real seam | [src/gaussian.rs](../src/gaussian.rs) |
| `beam::transform_q` | In scope; matrix F; q.re F,q.im>0; Cq+D nonzero; done: `transform_q_u`, `transform_q_propagate` | S: abs(dr)=abs(di) changes rounding only, no slope; dr=di=0 excluded pole, unavailable within 2 sigma | [src/beam.rs](../src/beam.rs) |
| `beam::waist_after_system` | In scope; matrix F; waist.radius,wavelength,index_in,index_out >0; waist.position F; output q.im>0 | S after forming q; zero output q.im is an excluded edge | [src/beam.rs](../src/beam.rs) |
| `beam::mode_overlap` | In scope; both complex parts F; both imaginary parts >0; done: `mode_overlap_u`, `mode_overlap_propagate` | O (rounding only; slope 0 at the clamp): finite difference vs half-scaled subtraction; max(abs(delta),im1,im2); upper clamp at 1 | [src/beam.rs](../src/beam.rs) |
| `beam::mode_matching_distances` | In scope; waists,focal_length,wavelength,index >0; f>=f0=pi*n*w1*w2/lambda | M: f=f0 one-sided square-root edge | [src/beam.rs](../src/beam.rs) |
| `cavity::g_parameter` | In scope; length>0; curvature F | none | [src/cavity.rs](../src/cavity.rs) |
| `cavity::cavity_waist` | In scope; length,wavelength>0; curvatures F; p=g1*g2>0 and q=1-p>0, or g1=g2=0 | C: confocal; p=0 and q=0 otherwise excluded | [src/cavity.rs](../src/cavity.rs) |
| `cavity::mirror_spot_radii` | In scope; length,wavelength>0; curvatures F; p>0,q>0 or g1=g2=0 | C: confocal; p=0 and q=0 otherwise excluded | [src/cavity.rs](../src/cavity.rs) |
| `cavity::gouy_phase_one_pass` | In scope; length>0; curvatures F; p>0,q>0 or g1=g2=0 | C: sign(g1) and confocal; p=0,q=0 otherwise excluded | [src/cavity.rs](../src/cavity.rs) |
| `cavity::round_trip_stability` | In scope; matrix F; abs(t=(a+d)/2)<1; b nonzero; done: `round_trip_stability_u`, `round_trip_stability_propagate` | t=+/-1 gives near_limit; b=0 excluded, unavailable within 2 sigma | [src/cavity.rs](../src/cavity.rs) |
| `cavity::round_trip_q` | In scope; matrix F; abs(t)<1; b nonzero; representable positive output im; done: `round_trip_q_u`, `round_trip_q_propagate` | Q: abs(b) corner; b=0 excluded, unavailable within 2 sigma; t=+/-1 gives near_limit | [src/cavity.rs](../src/cavity.rs) |
| `cavity::round_trip_gouy` | In scope; matrix F; abs(t)<1; b nonzero; done: `round_trip_gouy_u`, `round_trip_gouy_propagate` | Q: b sign jump; b=0 excluded, unavailable within 2 sigma; t=+/-1 gives near_limit | [src/cavity.rs](../src/cavity.rs) |
| `lens::thick_lens_matrix` | In scope; curvatures F; thickness>=0; both indices>0 | none; zero thickness allowed | [src/lens.rs](../src/lens.rs) |
| `lens::thick_lens_focal_length` | In scope; curvatures F; thickness>=0; indices>0; power P nonzero | P=0 excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::thin_lens_image` | In scope; f F nonzero; object distance s F; s!=f | L: abs(s)=abs(f), s=f excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::abbe_number` | In scope; indices>0; index_f!=index_c | equal F/C excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::partial_dispersion` | In scope; all indices>0; index_f!=index_c | equal F/C excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::axial_colour` | In scope; focal_length,abbe F nonzero | zero Abbe excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::achromat_powers` | In scope; power,abbe_1,abbe_2 F nonzero; Abbe numbers differ | equal Abbe excluded pole | [src/lens.rs](../src/lens.rs) |
| `lens::secondary_spectrum` | In scope; focal_length,Abbe numbers F nonzero; partials F; Abbe numbers differ | equal Abbe excluded pole | [src/lens.rs](../src/lens.rs) |
| `cardinal::cardinal_points` | In scope; matrix F; indices>0; matrix.c nonzero | c=0 excluded afocal pole | [src/cardinal.rs](../src/cardinal.rs) |
| `cardinal::system_image` | In scope; matrix and object distance F; c*s+d nonzero | c*s+d=0 excluded pole | [src/cardinal.rs](../src/cardinal.rs) |
| `cardinal::matrix_from_cardinal` | In scope; power,principal points F; indices>0; power nonzero | power=0 excluded; algebraically removable but API rejects it | [src/cardinal.rs](../src/cardinal.rs) |
| `seidel::surface_seidel` | In scope; curvature F; indices>0; marginal and chief rays F | none; zero incidence invariant A is not divided by | [src/seidel.rs](../src/seidel.rs) |
| `seidel::system_seidel` | Out: slice inputs | surface-array reduction | [src/seidel.rs](../src/seidel.rs) |
| `seidel::stop_shift_seidel` | In scope; all five sums and e F | none; polynomial | [src/seidel.rs](../src/seidel.rs) |
| `seidel::thin_lens_seidel` | In scope; power F nonzero; lens_index>1; shape,position,height,lagrange F | n=1 excluded pole; no interior seam | [src/seidel.rs](../src/seidel.rs) |
| `seidel::best_form_shape` | In scope; lens_index>1; position F | none; n=1 excluded domain edge | [src/seidel.rs](../src/seidel.rs) |
| `modes::hermite_gauss_amplitude` | Out: complex field or intensity of a mode | the phase spans many radians and the field has nodes, so a first-order rule says little | [src/modes.rs](../src/modes.rs) |
| `modes::hermite_gauss_intensity` | Out: complex field or intensity of a mode | the phase spans many radians and the field has nodes, so a first-order rule says little | [src/modes.rs](../src/modes.rs) |
| `modes::laguerre_gauss_amplitude` | Out: complex field or intensity of a mode | the phase spans many radians and the field has nodes, so a first-order rule says little | [src/modes.rs](../src/modes.rs) |
| `modes::laguerre_gauss_intensity` | Out: complex field or intensity of a mode | the phase spans many radians and the field has nodes, so a first-order rule says little | [src/modes.rs](../src/modes.rs) |
| `modes::elliptical_gauss_amplitude` | Out: complex field or intensity of a mode | the phase spans many radians and the field has nodes, so a first-order rule says little | [src/modes.rs](../src/modes.rs) |
| `batch::rayleigh_range_batch` | Out: batch and slice inputs | per-lane scalar API | [src/batch.rs](../src/batch.rs) |
| `batch::divergence_half_angle_batch` | Out: batch and slice inputs | per-lane scalar API | [src/batch.rs](../src/batch.rs) |
| `batch::batch_kernel` | Out: dispatch helper returning a string | SIMD selection helper | [src/batch.rs](../src/batch.rs) |
| `RayMatrix::new` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `RayMatrix::identity` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Ray::new` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Complex::new` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Waist::new` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::from_f64` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::to_f64` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::abs` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::min` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::max` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::sqrt` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::atan2` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::hypot` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::is_nan` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |
| `Float::is_finite` | Out: constructor or floating arithmetic helper | helper | types.rs / float.rs |

## Function descriptions

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

## Release notes

Plain API signatures and outputs are pinned before uncertainty support.

## Technical notes

The table was audited against src/ without changing library code. Each source
link identifies the module that defines the limits and branch predicates.
A seam with no numeric side is marked as a domain edge, rather than assigned a
fabricated slope. Polynomial and rational functions have no interior seams other
than their excluded poles. A caller near a pole needs a domain policy before
uncertainty propagation. No claim is made about a normal distribution there.

### Seam measurements

Generated by `tools/oracle/gen_uncertainty_scope.py` with mpmath at 50 decimal
digits. Values shown to 22 significant digits; all calculations use 50 digits.
Repeat with `python3 -I tools/oracle/gen_uncertainty_scope.py`.
The step is right branch minus left branch at the same input. Slopes are with
respect to the explicitly varied coordinate, not every partial derivative.
The illustrative output standard deviation is in the output's units. The rule
is **corner when abs(step) <= 0.01 * std_dev; jump otherwise**. Under this rule a
smooth branch join is also called a corner, even when both slopes agree.
These standard deviations are examples, not a promise about the caller's data.
Lengths below are metres, curvatures inverse metres, and phases radians.

| Seam and slice | Step | Left slope | Right slope | Typical output std_dev | Result |
| --- | --- | --- | --- | --- | --- |
| G: B at x=+1e-4, length=1, vary gradient | 8.333333331349206349482e-19 | -0.00003333333333333333333333 | -0.0000333333333000000000119 | 1e-6 | corner |
| G: B at x=-1e-4, gradient=1, vary length | 8.333333331349206349482e-23 | 0.9999999950000000041667 | 0.999999995 | 1e-6 | corner |
| G: gradient=0, length=1, B (smooth extension) | 0.0 | 0.0 | 0.0 | 1e-6 | corner |
| S: q=(i), A=1,B=0,C=1, vary D at D=1; re | 0.0 | -0.5 | -0.5 | 1e-6 | corner |
| S: same, im | 0.0 | 0.0 | 0.0 | 1e-6 | corner |
| L: f=1, vary s at s=-1; distance | 0.0 | -0.25 | -0.25 | 1e-6 | corner |
| L: same, magnification | 0.0 | 0.25 | 0.25 | 1e-6 | corner |
| O: delta=0,im1=im2=1; clamp at 1 | 0.0 | 0.0 | 0.0 | 1e-6 | corner |
| O: delta=1,im2=1; vary im1 at 1 (max scale switch) | -2.672764710092195646141e-51 | 0.16 | 0.16 | 1e-6 | corner |
| C: L=1,lambda=1e-6,g1=g2=t; waist radius | 0.0 | 0.00019947114020071633897 | 0.00019947114020071633897 | 1e-6 | corner |
| C: same; waist position | 0.0 | 0.0 | 0.0 | 1e-6 | corner |
| C: same; both mirror spots | 0.0 | 0.0 | 0.0 | 1e-6 | corner |
| C: same; Gouy phase | 0.0 | -1.0 | -1.0 | 1e-6 | corner |
| Q: formal b=0 limits, q.im; excluded plane | 0.0 | -1.154700538379251529018 | 1.154700538379251529018 | 1e-6 | corner |
| Q: formal b=0 phase limits; excluded plane | -4.188790204786390984617 | 0.0 | 0.0 | 1e-6 | jump |
| M: f=f0=3.141592653589793238463, equal waists | undefined (left error) | undefined | +inf | 1e-6 | domain edge |
| C: g2=4*g1 approach, waist radius vs confocal | -0.00004211745717087845503215 | path dependent | path dependent | 1e-6 | jump |
| C: g2=4*g1 approach, waist position vs confocal | 0.3 | path dependent | path dependent | 1e-3 | jump |
| C: g2=4*g1 approach, mirror 1 spot vs confocal | 0.0002336949772551090689318 | path dependent | path dependent | 1e-6 | jump |
| C: g2=4*g1 approach, mirror 2 spot vs confocal | -0.0001652473031463236090081 | path dependent | path dependent | 1e-6 | jump |

G: only B changes formula at abs(x)=1e-4; a=d=cos(x) and c=-gradient*sin(x)
are unchanged (step 0, equal slopes). At gradient=0 all four entries have smooth
extensions; for length=1, slopes (a,b,c,d) are (0,0,0,0). The tiny nonzero B
step is the truncation error of the quadratic sinc approximation, not an exact
identity. The two threshold rows demonstrate both signs and their different
parameterizations; changing length rescales B and its derivatives accordingly.

S: the two Smith division branches are algebraically the same rational complex
quotient. Thus the step is identically zero and every partial derivative agrees
where Cq+D is nonzero, for all sign combinations of dr and di. The numeric slice
shows both fields. waist_after_system composes this join with smooth operations
where output q.im>0: again zero step and equal chain-rule slopes.

L: at s=-f the branch forms agree with equal slopes for both fields; s=f is a
pole with no value or finite side slopes. The example is f=1.

O: normalization by max cancels algebraically; max ties, abs(delta)=0 and
half-scaling have step 0 and equal slopes of the original overlap relation
4*y1*y2/(delta^2+(y1+y2)^2). The difference-overflow switch occurs at the
floating-point range edge, not a finite mathematical regime change. There is
no 50-digit finite threshold independent of the float type. At identical beams
the exact overlap is already 1 and the gradient is zero: the upper clamp removes
roundoff only. The two rows show the clamp and a max tie. No physical jump occurs.

C: the symmetric confocal slice is continuous, but confocal is not a continuous
multivariate extension of waist radius, position or mirror spots. The second
stable slice g2=4*g1 has different limits, shown as jumps from the assigned
confocal value. A single pair of partial slopes at that point does not exist.
Gouy phase has limit pi/2 from both stable lobes; for g2=k*g1 its slope is
-sqrt(k). Symmetric slope -1 is shown. Stability edges p=0,q=0 elsewhere return
errors; they have no two-sided numeric values. Confocal is therefore a seam
that needs an explicit future uncertainty policy, even though its phase is
continuous on each stable path.

Q: the b=0 plane is excluded, so the b-sign branches have no common valid seam.
For a=d=1/2,c=-3/4, b approaching zero, q.im tends to zero with slopes
-2/sqrt(3) and +2/sqrt(3); q.re=0 has slopes 0,0. The Gouy phase limits are
5*pi/3 and pi/3, a formal right-minus-left step -4*pi/3, with slopes 0,0.
This is a jump for a typical phase std_dev=1e-6 rad, but b=0 itself is invalid.
No determinant-one condition is imposed by the API; this slice follows src/.

M: at f=f0, distances equal f0, with finite value and infinite right slopes;
there is no left value (NoValue). For waists=1e-3, n=1, lambda=1e-6, f0=pi.
R: disc=0 and k=0 are one-sided square-root edges (grazing intersection and
critical refraction). At a nondegenerate edge, derivatives can diverge; the other
side returns NoValue. b=0, cos_i=0 and dz=0 also reject non-forward geometry.
No two-sided slope or corner/jump classification is mathematically available.
The m2=1, thickness=0, n=1 and positivity boundaries in the table likewise have
no admitted opposite side. These limits must be checked before using derivatives.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.


<!-- user-page -->

## COBOL -U forms: functions still missing

The C header `capi/include/ricemath_paraxial_uncertain.h` has a `_u` and a `_propagate` form for 47 functions (the `_f32` form is counted with its f64 form). `cobol/` had none of them. The list of the missing functions, sorted by name, is split in two: the first half (rounded up) was done in task COBOL-1 (24 functions); the rest is done in task COBOL-2.

First half, done in `cobol/copybooks/RMPU*.cpy` (24): `abbe_number`, `achromat_powers`, `axial_colour`, `beam_radius`, `best_form_shape`, `cardinal_points`, `cavity_waist`, `compose`, `curved_interface`, `curved_mirror`, `determinant`, `divergence_half_angle`, `divergence_half_angle_m2`, `g_parameter`, `gouy_phase`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `gouy_phase_one_pass`, `grin_medium`, `matrix_from_cardinal`, `matrix_power`, `mirror_spot_radii`, `mode_matching_distances`, `mode_overlap`.

Second half, done in task COBOL-2 (23): `partial_dispersion`, `propagation`, `rayleigh_range`, `rayleigh_range_m2`, `real_refract`, `real_transfer`, `round_trip_gouy`, `round_trip_q`, `round_trip_stability`, `secondary_spectrum`, `stop_shift_seidel`, `surface_seidel`, `system_image`, `thick_lens_focal_length`, `thick_lens_matrix`, `thin_lens`, `thin_lens_image`, `thin_lens_seidel`, `trace_ray`, `transform_q`, `waist_after_system`, `waist_from_beam`, `wavefront_curvature`.

Still missing: none. Every function with a `_u` and a `_propagate` form in the C header has a -U entry in `cobol/`; no function is left out, so no reason for a missing form is needed.

## Ada uncertain forms

The C header `capi/include/ricemath_paraxial_uncertain.h` has a `_u` and a `_propagate` form for 47 functions (the `_f32` form is counted with its f64 form). Each of them has a second form with the same name in `ada/` that takes `U.Measured` values: `abbe_number`, `achromat_powers`, `axial_colour`, `beam_radius`, `best_form_shape`, `cardinal_points`, `cavity_waist`, `compose`, `curved_interface`, `curved_mirror`, `determinant`, `divergence_half_angle`, `divergence_half_angle_m2`, `g_parameter`, `gouy_phase`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `gouy_phase_one_pass`, `grin_medium`, `matrix_from_cardinal`, `matrix_power`, `mirror_spot_radii`, `mode_matching_distances`, `mode_overlap`, `partial_dispersion`, `propagation`, `rayleigh_range`, `rayleigh_range_m2`, `real_refract`, `real_transfer`, `round_trip_gouy`, `round_trip_q`, `round_trip_stability`, `secondary_spectrum`, `stop_shift_seidel`, `surface_seidel`, `system_image`, `thick_lens_focal_length`, `thick_lens_matrix`, `thin_lens`, `thin_lens_image`, `thin_lens_seidel`, `trace_ray`, `transform_q`, `waist_after_system`, `waist_from_beam`, `wavefront_curvature`.

No function is left out, so the list of reasons in `tools/ada_uncertain_coverage.py` is empty. The gate runs that tool on the full list and fails when one form is lost. Plain Ada calls do not change.
