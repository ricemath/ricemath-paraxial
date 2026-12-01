# Compute Gaussian beam radius and curvature

Compute the `1/e^2` intensity radius (spot size) w(z) and wavefront curvature 1/R(z) of a
fundamental Gaussian laser beam. Use `rayleigh_range`, `beam_radius` and `wavefront_curvature`.
Choose one length unit. `z` is measured from the waist, positive along propagation.

## Compute spot size, curvature, Gouy phase and divergence

```rust
use ricemath_paraxial::{beam_radius, divergence_half_angle, gouy_phase, rayleigh_range};
use ricemath_paraxial::{waist_from_beam, wavefront_curvature};
let (w0, wavelength, index) = (0.001_f64, 1e-6, 1.0); // m, vacuum m, none
let z = 2.0; // m from the waist
let zr = rayleigh_range(w0, wavelength, index)?;
let w = beam_radius(w0, zr, z)?;
let curvature = wavefront_curvature(zr, z)?;
println!("zR = {zr} m, w = {w} m, 1/R = {curvature} 1/m");
println!("Gouy phase = {} rad", gouy_phase(zr, z)?);
let angle = divergence_half_angle(w0, wavelength, index)?;
println!("half-angle = {angle} rad");
let waist = waist_from_beam(w, curvature, wavelength, index)?;
println!("waist radius = {} m at {} m", waist.radius, waist.position);
assert!((waist.radius - w0).abs() < 1e-12 && (waist.position + z).abs() < 1e-9);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `waist_radius`, `beam_radius` | length | finite, > 0 | `InvalidInput` |
| `wavelength` (vacuum) | length | finite, > 0 | `InvalidInput` |
| `index` | none | finite, > 0 | `InvalidInput` |
| `rayleigh_range` | length | finite, > 0 | `InvalidInput` |
| `z` | length | finite | `InvalidInput` |
| `curvature` | 1/length | finite | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. Correct that input.
`Error::NoValue { reason }` means a result is not finite in the numeric type.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json). It is not a uniform relative-error guarantee.

| Function | f64 | f32 |
|---|---|---|
| `rayleigh_range` | 0.173 | 0.205 |
| `beam_radius` | 0.488 | 0.148 |
| `wavefront_curvature` | 0.500 | 0.551 |
| `gouy_phase` | 0.199 | 0.403 |
| `divergence_half_angle` | 0.222 | 0.200 |
| `waist_from_beam` | 0.750 | 0.503 |

## Pitfalls

- Radii are `1/e^2` intensity radii, not diameters.
- Give the vacuum wavelength and the index, not the wavelength in the medium.
- The curvature is `1/R`, not `R`: zero at the waist, positive after it.
- The divergence is a paraxial half-angle. It is only valid when it is small.
- A negative `Waist.position` places the waist before the plane.
- Write the wavelength in your length unit: 1000 nm is `1e-6` m.

## Related

- [Propagate a Gaussian beam through an optical system](gaussian-beam-through-optical-system.md)
- [Compute two-mirror laser cavity modes](two-mirror-laser-cavity-modes.md)
