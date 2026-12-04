# Changelog

## Unreleased

- Python ctypes source package, fixture replay, concurrent-call checks and a checked example in `docs/python.md` (not published, no wheel).

- WebAssembly module `wasm/` and private JavaScript wrapper, every function in f64 and f32, Node example and checked output in `docs/wasm.md` (not published).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_paraxial.h`, every function in f64 and f32, not published).

## 0.1.0

First release candidate; the owner publishes (`docs/release-checklist-0.1.md`). Functions by module (25):

- `matrix`: `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `compose`, `system_matrix`,
  `trace_ray`, `determinant`.
- `gaussian`: `rayleigh_range`, `beam_radius`, `wavefront_curvature`, `gouy_phase`,
  `divergence_half_angle`, `waist_from_beam`.
- `beam`: `transform_q`, `waist_after_system`.
- `cavity`: `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`.
- `lens`: `thick_lens_matrix`, `thick_lens_focal_length`, `thin_lens_image`.
- `cardinal`: `cardinal_points`.
- `seidel`: `surface_seidel`.
- Root re-exports of all 25 functions; validation report `docs/validation-report.json` with a gate step.

Seed (before the function rows):

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the types
  `RayMatrix`, `Ray`, `Complex`, `Waist`, `Image`, `CardinalPoints`, `SeidelSums`.
- `matrix`: free propagation, thin lens, curved mirror, curved refracting surface, the product of two
  matrices and of a slice, the trace of a ray, the determinant. Unit tests and the replay of every
  fixture row (f64 and f32).
- Stub modules and specs for the other 17 functions (since written); fixtures for all 25 functions with an mpmath
  oracle, an independent mpmath route (an exact ray trace for the spherical aberration) and numpy values;
  fixture, spec and lint checks in the gate.
