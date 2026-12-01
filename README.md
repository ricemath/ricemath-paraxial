# ricemath-paraxial

Paraxial optics in Rust for `f32` and `f64`: ray transfer (ABCD) matrices of free propagation, thin
lenses, curved mirrors and refracting surfaces, their products and the trace of a ray; the Gaussian beam
(Rayleigh range, beam radius, wavefront curvature, Gouy phase, far-field angle, the waist from the beam at
a plane); the q law through a system; the stability, mode waist, mirror spot radii and Gouy phase of a
two-mirror resonator; thick and thin lenses; the cardinal points of a system; and the Seidel sums of a
spherical surface. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the matrix functions, the oracle fixtures of every planned
function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`). Nothing
is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree, one of them an exact ray trace for the spherical aberration), against numpy in float64, and by
properties. Each tolerance is measured for the stated method and is tight enough that the textbook forms
fail where they overflow or cancel (nearly flat cavity mirrors, a beam far from a short waist, a large
beam parameter, a distant object, a marginal ray through the centre of curvature).

```rust
use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};

// A ray at height 2 mm, parallel to the axis, through a lens of focal length 100 mm and 100 mm of air.
let m = system_matrix(&[thin_lens(0.1_f64).unwrap(), propagation(0.1).unwrap()]).unwrap();
let out = trace_ray(m, Ray::new(0.002, 0.0)).unwrap(); // height about 0 at the focus
```

## Conventions

Light travels in the direction of increasing `z`. A ray is its height and its slope in the medium (not
the reduced slope `n u`), so the matrix of a system from index `n1` to index `n2` has the determinant
`n1 / n2`. A curvature is `1 / R` (0 for a flat surface): positive when the centre of curvature lies
after a refracting surface, positive for a concave mirror; mirrors are unfolded. Lengths are in any one
unit of the caller, wavelengths are vacuum wavelengths in that unit, angles are in radians. The crate is
unit-neutral.

## Paraxial: where it stops

These are first-order (paraxial) relations, with the Seidel sums as third-order terms. They hold for
small angles and heights; the far-field half-angle `lambda / (pi n w0)` is only valid when it is small.
The results are not a substitute for an exact ray trace or for the judgement of an optical engineer.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Related crates

`ricemath-thinfilm` (thin-film stacks) and `ricemath-materials-optical` (refractive index models) are
planned sibling crates. The crates do not depend on each other.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
