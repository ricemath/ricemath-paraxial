# ricemath-paraxial

Paraxial optics in Rust for `f32` and `f64`: ray transfer (ABCD) matrices of free propagation, thin
lenses, curved mirrors and refracting surfaces, their products and the trace of a ray; the Gaussian beam
(Rayleigh range, beam radius, wavefront curvature, Gouy phase, far-field angle, the waist from the beam at
a plane); the q law through a system; the stability, mode waist, mirror spot radii and Gouy phase of a
two-mirror resonator; thick and thin lenses; the cardinal points of a system; and the Seidel sums of a
spherical surface. `no_std`, no allocation, no unsafe code, results bit-identical on every platform (all
transcendental math through `libm`).

## Status: 0.1.0 ready for the owner's publish

All 25 functions are written and checked against the oracle fixtures. Nothing is on crates.io; the crate
has `publish = false` until the owner publishes (`docs/release-checklist-0.1.md`).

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

The bound is `|y - o| <= k eps scale` with `k = 16` (`eps = 2^-52` for f64, `2^-23` for f32; `scale` as in
`PLAN.md` C8). The error columns give the largest measured error over the fixture rows of
`docs/validation-report.json` as a fraction of that bound (below 1 passes). Ranges are from `spec/*.yaml`;
outside them a function returns `InvalidInput` or `NoValue`.

| Function | Gives | Stated range | f64: worst error / bound | f32: worst error / bound |
|---|---|---|---|---|
| `matrix::propagation` | matrix of free propagation | distance finite | 0.000 (16 eps scale) | 0.000 (16 eps scale) |
| `matrix::thin_lens` | matrix of a thin lens | focal length finite, not 0 | 0.000 (16 eps scale) | 0.199 (16 eps scale) |
| `matrix::curved_mirror` | matrix of an unfolded curved mirror | curvature finite | 0.000 (16 eps scale) | 0.000 (16 eps scale) |
| `matrix::curved_interface` | matrix of a refracting surface | curvature finite; indices finite, > 0 | 0.000 (16 eps scale) | 0.116 (16 eps scale) |
| `matrix::compose` | product of two matrices | elements finite | 0.239 (16 eps scale) | 0.152 (16 eps scale) |
| `matrix::system_matrix` | product of a slice of matrices | elements finite | 0.188 (16 eps scale) | 0.197 (16 eps scale) |
| `matrix::trace_ray` | ray (height, slope) after a matrix | elements, height, slope finite | 0.291 (16 eps scale) | 0.158 (16 eps scale) |
| `matrix::determinant` | determinant `a d - b c` | elements finite | 0.167 (16 eps scale) | 0.125 (16 eps scale) |
| `gaussian::rayleigh_range` | Rayleigh range | waist radius, wavelength, index finite, > 0 | 0.173 (16 eps scale) | 0.205 (16 eps scale) |
| `gaussian::beam_radius` | beam radius at `z` | waist radius, Rayleigh range finite, > 0; z finite | 0.488 (16 eps scale) | 0.148 (16 eps scale) |
| `gaussian::wavefront_curvature` | wavefront curvature `1/R` at `z` | Rayleigh range finite, > 0; z finite | 0.500 (16 eps scale) | 0.551 (16 eps scale) |
| `gaussian::gouy_phase` | Gouy phase at `z` | Rayleigh range finite, > 0; z finite | 0.199 (16 eps scale) | 0.403 (16 eps scale) |
| `gaussian::divergence_half_angle` | far-field half-angle | waist radius, wavelength, index finite, > 0 | 0.222 (16 eps scale) | 0.200 (16 eps scale) |
| `gaussian::waist_from_beam` | waist and its position from radius and curvature at a plane | radius, wavelength, index finite, > 0; curvature finite | 0.750 (16 eps scale) | 0.503 (16 eps scale) |
| `beam::transform_q` | q law `(A q + B)/(C q + D)` | elements finite; Im q > 0; NoValue for C q + D = 0 | 0.409 (16 eps scale) | 0.218 (16 eps scale) |
| `beam::waist_after_system` | waist after a system | waist radius, wavelength, indices finite, > 0; NoValue for Im q2 <= 0 | 0.303 (16 eps scale) | 0.770 (16 eps scale) |
| `cavity::g_parameter` | cavity g parameter `1 - L c` | length > 0, curvature finite | 0.125 (16 eps scale) | 0.353 (16 eps scale) |
| `cavity::cavity_waist` | mode waist and position of a two-mirror cavity | length, wavelength > 0; curvatures finite; stable cavity only (NoValue at the edges) | 0.420 (16 eps scale) | 0.468 (16 eps scale) |
| `cavity::mirror_spot_radii` | spot radii on the two mirrors | as `cavity_waist` | 0.309 (16 eps scale) | 0.344 (16 eps scale) |
| `cavity::gouy_phase_one_pass` | Gouy phase of one pass | length > 0; curvatures finite; stable cavity only | 0.477 (16 eps scale) | 0.158 (16 eps scale) |
| `lens::thick_lens_matrix` | vertex matrix of a thick lens | curvatures finite; thickness >= 0; indices > 0 | 0.125 (16 eps scale) | 0.291 (16 eps scale) |
| `lens::thick_lens_focal_length` | focal length of a thick lens | as `thick_lens_matrix`; NoValue for power 0 | 0.111 (16 eps scale) | 0.111 (16 eps scale) |
| `lens::thin_lens_image` | image distance and magnification | focal length finite, not 0; object distance finite; NoValue for s = f | 0.927 (16 eps scale) | 0.479 (16 eps scale) |
| `cardinal::cardinal_points` | power, focal, principal, nodal points | elements finite; indices > 0; NoValue for C = 0 | 0.083 (16 eps scale) | 0.144 (16 eps scale) |
| `seidel::surface_seidel` | five Seidel sums of one surface | curvature, rays finite; indices > 0 | 0.445 (16 eps scale) | 0.271 (16 eps scale) |

## Related crates

`ricemath-thinfilm` (thin-film stacks) and `ricemath-materials-optical` (refractive index models) are
planned sibling crates. The crates do not depend on each other.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
