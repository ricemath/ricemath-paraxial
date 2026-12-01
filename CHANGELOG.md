# Changelog

## Unreleased

- Repository seeded (gate, rules, licences, lint standard v1 from the first commit).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, and the types
  `RayMatrix`, `Ray`, `Complex`, `Waist`, `Image`, `CardinalPoints`, `SeidelSums`.
- `matrix`: free propagation, thin lens, curved mirror, curved refracting surface, the product of two
  matrices and of a slice, the trace of a ray, the determinant. Unit tests and the replay of every
  fixture row (f64 and f32).
- Stub modules and specs for the other 17 functions; fixtures for all 25 functions with an mpmath
  oracle, an independent mpmath route (an exact ray trace for the spherical aberration) and numpy values;
  fixture, spec and lint checks in the gate.
