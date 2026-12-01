# Compute two-mirror laser cavity modes

Compute the stability (g parameters, `0 < g1 g2 < 1`), mode waist, mirror spot sizes and one-pass
Gouy phase of a two-mirror laser resonator (optical cavity).
Curvature is `1/R`, positive for a concave mirror and 0 for a flat mirror.

## Compute waist and spot radii of a stable resonator

```rust
use ricemath_paraxial::{cavity_waist, g_parameter, gouy_phase_one_pass, mirror_spot_radii};
let (length, wavelength) = (0.5_f64, 1e-6); // m, m
let (c1, c2) = (1.0, 1.0); // 1/m (radius 1 m, concave)
let g1 = g_parameter(length, c1)?;
let g2 = g_parameter(length, c2)?;
println!("g1 = {g1}, g2 = {g2}");
let waist = cavity_waist(length, c1, c2, wavelength)?;
println!("waist = {} m at {} m", waist.radius, waist.position);
let (w1, w2) = mirror_spot_radii(length, c1, c2, wavelength)?;
println!("spot radii = {w1} m, {w2} m");
let phase = gouy_phase_one_pass(length, c1, c2)?;
println!("Gouy phase = {phase} rad");
assert!((waist.position - length / 2.0).abs() < 1e-12);
assert!((w1 - w2).abs() < 1e-12 && w1 > waist.radius);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `length` | length | finite, > 0 | `InvalidInput` |
| `curvature`, `curvature_1`, `curvature_2` | 1/length | finite | `InvalidInput` |
| `wavelength` | length | finite, > 0 | `InvalidInput` |
| `g1 g2` (from the inputs) | none | `0 < g1 g2 < 1`, or `g1 = g2 = 0` | `NoValue` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. Correct that input.
`Error::NoValue { reason }` means the cavity is not stable or a result is not finite.
`g_parameter` does not test stability: it describes one mirror.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json). It is not a uniform relative-error guarantee.

| Function | f64 | f32 |
|---|---|---|
| `g_parameter` | 0.125 | 0.353 |
| `cavity_waist` | 0.420 | 0.468 |
| `mirror_spot_radii` | 0.309 | 0.344 |
| `gouy_phase_one_pass` | 0.477 | 0.158 |

## Pitfalls

- Stability edges, such as flat-flat and concentric cavities, give `NoValue`.
- The symmetric confocal cavity (`g1 = g2 = 0` exactly) is accepted as a limit.
- The functions assume index 1. In another medium, pass vacuum wavelength divided by the index.
- The waist position is measured from mirror 1 toward mirror 2; negative is behind mirror 1.
- Pass curvature, not radius of curvature. Spot values are radii, not diameters.

## Related

- [Compute Gaussian beam radius and curvature](gaussian-beam-radius-and-curvature.md)
- [Propagate a Gaussian beam through an optical system](gaussian-beam-through-optical-system.md)
- Function: `curved_mirror` ([index](../../README.md#function-index)).
