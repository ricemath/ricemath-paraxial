# Batch candidates

The scalar functions define every lane. This step makes no speed claim.
Select `rayleigh_range` and `divergence_half_angle`: fixed multiplication and division
for complementary beam sweeps with the same three inputs.
Other candidates are deferred or excluded below; no SIMD kernel is present yet.

- `propagation`, `thin_lens`, `curved_mirror`, `real_transfer`, `determinant`, `g_parameter`, `round_trip_stability`, `axial_colour`: Little arithmetic.
- `system_matrix`, `matrix_power`, `system_seidel`: Variable-length loop or reduction.
- `grin_medium`, `gouy_phase`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `gouy_phase_one_pass`, `round_trip_gouy`: Phase uses trigonometry.
- `beam_radius`, `wavefront_curvature`, `waist_from_beam`, `transform_q`, `waist_after_system`, `mode_overlap`, `round_trip_q`: Stable hypot or complex division needs a separate kernel design.
- `curved_interface`, `compose`, `trace_ray`, `real_refract`, `thick_lens_matrix`, `cardinal_points`, `system_image`, `matrix_from_cardinal`: Matrix or ray slices and structured output need a separate API.
- `cavity_waist`, `mirror_spot_radii`, `thin_lens_image`: Confocal, stability or range branches with structured output.
- `rayleigh_range_m2`, `divergence_half_angle_m2`, `mode_matching_distances`, `thick_lens_focal_length`, `surface_seidel`, `stop_shift_seidel`, `thin_lens_seidel`: More inputs or structured outputs; keep this step to two beam functions.
- `abbe_number`, `partial_dispersion`, `achromat_powers`, `secondary_spectrum`, `best_form_shape`: Separate dispersion or lens-shape sweeps.
