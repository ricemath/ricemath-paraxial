# Trace rays through ABCD matrices

Compute the output height and slope of a paraxial ray with ray transfer (ABCD) matrices.
Multiply the elements with `system_matrix` in the order light meets them, then call `trace_ray`.
Choose one length unit. The slope is `dy/dz`, equal to the paraxial angle in radians.

## Trace a ray through a lens to its focal plane

```rust
use ricemath_paraxial::{Ray, determinant, propagation, system_matrix, thin_lens, trace_ray};
let f = 0.1_f64; // focal length, m
let m = system_matrix(&[thin_lens(f)?, propagation(f)?])?;
let out = trace_ray(m, Ray::new(0.002, 0.0))?; // height m, slope rad
println!("height = {} m, slope = {} rad", out.height, out.slope);
println!("determinant = {}", determinant(m)?);
assert!(out.height.abs() < 1e-18);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `distance` (`propagation`) | length | finite; negative goes back | `InvalidInput` |
| `focal_length` (`thin_lens`) | length | finite, not 0 | `InvalidInput` |
| `curvature` (`curved_mirror`, `curved_interface`) | 1/length | finite; 0 is flat | `InvalidInput` |
| `index_before`, `index_after` | none | finite, > 0 | `InvalidInput` |
| matrix elements | A, D none; B length; C 1/length | finite | `InvalidInput` |
| ray height, slope | length, rad | finite | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the bad argument, for example `"elements"` for
`system_matrix`, or `"m"` or `"ray"` for `trace_ray`. Correct that input.
`Error::NoValue { reason }` means a result is not finite in the numeric type.
Propagate with `?`, or `match` with a wildcard arm: `Error` is non-exhaustive.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json) ([PLAN.md C8](../../PLAN.md#design-points)).
It is not a uniform relative-error guarantee.

| Function | f64 | f32 |
|---|---|---|
| `propagation` | 0.000 | 0.000 |
| `thin_lens` | 0.000 | 0.199 |
| `curved_mirror` | 0.000 | 0.000 |
| `curved_interface` | 0.000 | 0.116 |
| `system_matrix` | 0.188 | 0.197 |
| `trace_ray` | 0.291 | 0.158 |
| `determinant` | 0.167 | 0.125 |

## Pitfalls

- List elements in light-travel order, and include the free space between them.
- Use one length unit. Do not mix millimetre focal lengths with metre distances.
- The slope is `u`, not the reduced slope `n u`, and not degrees.
- Pass curvature `1/R`, not the radius or the focal length.
- In `f32`, a focal length such as `1e-40` has no finite `1/f`.
- An empty slice gives the identity matrix.

## Related

- Functions: `compose`, `curved_mirror`, `curved_interface` ([index](../../README.md#function-index)).
- [Propagate a Gaussian beam through an optical system](gaussian-beam-through-optical-system.md)
