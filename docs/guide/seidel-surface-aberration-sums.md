# Compute Seidel surface aberration sums

Compute the five Seidel sums of third-order aberration theory for one spherical refracting
surface: spherical aberration, coma, astigmatism, Petzval field curvature and distortion.
Call `surface_seidel` with paraxial marginal and chief rays at the incident surface.
All five sums have units of length and depend on the ray normalization.

## Compute aberration sums from marginal and chief rays

Run this block in a function returning `Result<(), ricemath_paraxial::Error>`.

```rust
use ricemath_paraxial::{Error, Ray, surface_seidel};
let marginal = Ray::new(0.002_f64, 0.0); // height m, slope dy/dz
let chief = Ray::new(0.0, 0.01); // height m, slope dy/dz
let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?; // 1/m, indices
println!("spherical = {} m, coma = {} m", sums.spherical, sums.coma);
println!(
    "astigmatism = {} m, Petzval = {} m",
    sums.astigmatism, sums.petzval
);
println!("distortion = {} m", sums.distortion);
// An interface with equal indices contributes no aberration.
let equal = surface_seidel(10.0, 1.0, 1.0, marginal, chief)?;
assert!(equal.spherical.abs() <= 0.0 && equal.coma.abs() <= 0.0);
assert!(equal.astigmatism.abs() <= 0.0 && equal.petzval.abs() <= 0.0);
assert!(equal.distortion.abs() <= 0.0);
assert!(matches!(
    surface_seidel(10.0, 0.0, 1.5, marginal, chief),
    Err(Error::InvalidInput { .. })
));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `curvature` | 1/length | finite; 0 is flat | `InvalidInput` |
| `index_before`, `index_after` | none | finite, > 0 | `InvalidInput` |
| `marginal`, `chief` height | length | finite | `InvalidInput` |
| `marginal`, `chief` slope | none (`dy/dz`) | finite | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. A bad ray field is
reported under `marginal` or `chief`. Correct that input.
`Error::NoValue { reason }` means a computed sum is not finite in the numeric type.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json). It is not a uniform relative-error guarantee.
See [PLAN.md C8](../../PLAN.md#design-points) for the sensitivity scale.

| Function | f64 | f32 |
|---|---|---|
| `surface_seidel` | 0.445 | 0.271 |

The [Seidel spec](../../spec/seidel.yaml) cites W. T. Welford, *Aberrations of Optical Systems*,
with `read: none` and `locator: missing`. The independent exact-ray check covers the spherical
sum; the other sums use stop-shift relations and the Petzval form, as recorded in the spec.

## Pitfalls

- Pass rays just before refraction. For another surface, trace both rays through the preceding
  interface and gap with `curved_interface`, `propagation` and `trace_ray`.
- Keep the same ray normalization when adding surface contributions.
- These sums are not spot radii or dimensionless aberration scores.
- A flat surface has zero Petzval contribution; it need not have all sums zero.
- Pass curvature, not radius. Positive curvature puts the centre after the surface.
- These are third-order terms built from paraxial rays. They do not replace exact ray tracing
  at large angles. The sign-check limits are recorded in [PLAN.md O3](../../PLAN.md#open-decisions-for-the-owner).

## Related

- [Trace rays through ABCD matrices](trace-rays-through-abcd-matrices.md)
- [Compute lens images and cardinal points](lens-images-and-cardinal-points.md)
- [Choose a function](index.md#which-function-do-i-need)
