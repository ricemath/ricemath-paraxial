# Batch candidates

Select `rayleigh_range` and `divergence_half_angle`: fixed multiplication and division for complementary beam sweeps with the same three inputs. Scalar functions define each lane; no speed claim is made. Other candidates follow.

- `propagation`, `thin_lens`, `curved_mirror`, `real_transfer`, `determinant`, `g_parameter`, `round_trip_stability`, `axial_colour`: Little arithmetic.
- `system_matrix`, `matrix_power`, `system_seidel`: Variable-length loop or reduction.
- `grin_medium`, `gouy_phase`, `gouy_phase_hermite_gauss`, `gouy_phase_laguerre_gauss`, `gouy_phase_one_pass`, `round_trip_gouy`: Phase uses trigonometry.
- `beam_radius`, `wavefront_curvature`, `waist_from_beam`, `transform_q`, `waist_after_system`, `mode_overlap`, `round_trip_q`: Stable hypot or complex division needs a separate kernel design.
- `curved_interface`, `compose`, `trace_ray`, `real_refract`, `thick_lens_matrix`, `cardinal_points`, `system_image`, `matrix_from_cardinal`: Matrix or ray slices and structured output need a separate API.
- `cavity_waist`, `mirror_spot_radii`, `thin_lens_image`: Confocal, stability or range branches with structured output.
- `rayleigh_range_m2`, `divergence_half_angle_m2`, `mode_matching_distances`, `thick_lens_focal_length`, `surface_seidel`, `stop_shift_seidel`, `thin_lens_seidel`: More inputs or structured outputs; keep this step to two beam functions.
- `abbe_number`, `partial_dispersion`, `achromat_powers`, `secondary_spectrum`, `best_form_shape`: Separate dispersion or lens-shape sweeps.

## Measurements

Each value is nanoseconds per element, the best of five timings. The input is `f64`.
The column "scalar kernel" is the batch call without the feature `simd`.
The column "SIMD kernel" is the batch call with the feature `simd`.

- Processor family: 11th Gen Intel Core (Tiger Lake), x86-64 with AVX2. The SIMD kernel is `avx2`.
- Compiler: rustc 1.100.0 (0ef1bc386 2026-11-09).
- ARM64 (NEON) is not measured here.

| function | n | scalar loop | scalar kernel | SIMD kernel |
| --- | --- | --- | --- | --- |
| rayleigh_range | 64 | 8.36 | 10.33 | 9.61 |
| rayleigh_range | 1000 | 8.45 | 10.63 | 15.91 |
| rayleigh_range | 100000 | 22.80 | 13.69 | 6.15 |
| divergence_half_angle | 64 | 9.10 | 9.21 | 9.56 |
| divergence_half_angle | 1000 | 8.66 | 9.55 | 6.74 |
| divergence_half_angle | 100000 | 9.28 | 10.24 | 7.54 |

SIMD does not always give a gain. Both SIMD calls are slower at 64 elements.
The SIMD Rayleigh call is also slower at 1000 elements. At 100000 elements,
both SIMD calls are faster. Validation, dispatch and stores limit the gain.
System load can change these timings between runs. For example, the scalar
Rayleigh loop at 100000 elements took 22.80 ns per element in the first run
and 9.11 ns per element in the run with `simd`. Do not treat the table as a
fixed speed ratio.

Repeat the measurement:

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench batch
nice -n 10 cargo bench --offline --locked -j 2 --bench batch --features simd
```

The first command gives the columns "scalar loop" and "scalar kernel". The second gives the column "SIMD kernel".
