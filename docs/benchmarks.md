# Batch candidates

This step adds scalar batch entry points. It makes no speed claim.
The scalar function defines the result of each lane. No formula is copied into the kernel.
The next steps can measure vector kernels against these same results.
No SIMD kernel is present, so no SIMD feature or unsafe code is needed in this step.

## Selection and commit-message rationale

The two selected functions cover beam parameter sweeps with the same three scalar inputs.
Both use a fixed sequence of multiplication and division, with no search or transcendental call.
The small API keeps this first step within the writing and line limits.
Other fixed arithmetic functions qualify, but are deferred to keep this step to two functions.

| Public candidate | Decision and reason |
|---|---|
| `rayleigh_range` | Select: fixed arithmetic for many beam waists, wavelengths and indices. |
| `divergence_half_angle` | Select: fixed arithmetic for the same beam sweeps and complementary output. |
| `propagation` | Defer: mainly fills constants and copies distance; little arithmetic to speed up. |
| `thin_lens` | Defer: one division and matrix assembly; keep the first API focused on beams. |
| `curved_mirror` | Defer: one multiplication and matrix assembly; little arithmetic. |
| `curved_interface` | Defer: qualifies, but needs matrix outputs and a separate surface API. |
| `compose` | Defer: qualifies, but needs two matrix slices and matrix output. |
| `trace_ray` | Defer: qualifies, but needs matrix and ray slices and ray output. |
| `determinant` | Defer: qualifies, but needs matrix inputs and is less direct for beam sweeps. |
| `system_matrix` | Exclude: reduction across a variable number of matrices, not independent fixed lanes. |
| `grin_medium` | Exclude: its nonzero-gradient path calls sine and cosine. |
| `matrix_power` | Exclude: loop count and branches depend on the exponent. |
| `real_refract` | Defer: square-root arithmetic qualifies, but has several geometric rejection branches and ray output. |
| `real_transfer` | Defer: very little arithmetic and requires ray output. |
| `beam_radius` | Defer: stable hypot needs its own vector treatment to retain scalar bits. |
| `wavefront_curvature` | Defer: stable hypot needs its own vector treatment. |
| `gouy_phase` | Exclude: its main operation is atan2. |
| `waist_from_beam` | Defer: hypot and structured waist output need a separate kernel design. |
| `rayleigh_range_m2` | Defer: qualifies, but adds a fourth input; establish the ideal-beam API first. |
| `divergence_half_angle_m2` | Defer: qualifies, but adds a fourth input. |
| `gouy_phase_hermite_gauss` | Exclude: calls the atan2-based Gouy phase. |
| `gouy_phase_laguerre_gauss` | Exclude: calls the atan2-based Gouy phase. |
| `transform_q` | Defer: stable complex division selects branches and needs complex output. |
| `waist_after_system` | Defer: combines complex division, square roots and structured output. |
| `mode_overlap` | Defer: scaled hypot and overflow branches need their own kernel design. |
| `mode_matching_distances` | Defer: qualifies with square roots, but has five input slices and pair output. |
| `g_parameter` | Defer: just one product and subtraction; prefer complementary beam outputs. |
| `cavity_waist` | Defer: confocal and stability branches plus structured output. |
| `mirror_spot_radii` | Defer: confocal and stability branches plus pair output. |
| `gouy_phase_one_pass` | Exclude: its final phase uses atan2. |
| `round_trip_stability` | Defer: little arithmetic after matrix validation. |
| `round_trip_q` | Defer: hypot and complex output need their own kernel design. |
| `round_trip_gouy` | Exclude: its main phase operation is atan2. |
| `thick_lens_matrix` | Defer: qualifies, but needs five input slices and matrix output. |
| `thick_lens_focal_length` | Defer: qualifies, but needs five input slices. |
| `thin_lens_image` | Defer: range-dependent arithmetic branches and structured image output. |
| `abbe_number` | Defer: qualifies, but belongs to a separate dispersion sweep API. |
| `partial_dispersion` | Defer: qualifies, but needs four dispersion input slices. |
| `axial_colour` | Defer: qualifies, but its only arithmetic is one division. |
| `achromat_powers` | Defer: qualifies, but belongs to a separate dispersion API with pair output. |
| `secondary_spectrum` | Defer: qualifies, but needs five dispersion input slices. |
| `cardinal_points` | Defer: qualifies, but needs matrix inputs and seven output fields. |
| `system_image` | Defer: qualifies, but needs matrix inputs and image output. |
| `matrix_from_cardinal` | Defer: qualifies, but needs five input slices and matrix output. |
| `surface_seidel` | Defer: qualifies, but needs ray inputs and five output fields. |
| `system_seidel` | Exclude: variable-length dependent ray trace and sum with error exits. |
| `stop_shift_seidel` | Defer: polynomial qualifies, but needs five-field input and output. |
| `thin_lens_seidel` | Defer: polynomial qualifies, but needs six input slices and five output fields. |
| `best_form_shape` | Defer: qualifies, but is a separate lens-shape sweep rather than a beam sweep. |
