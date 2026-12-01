# Propagate a Gaussian beam through an optical system

Compute the output waist of a Gaussian laser beam after lenses and free space with the ABCD law
(q law, complex beam parameter), `q' = (A q + B) / (C q + D)`.
Call `waist_after_system` for a waist, or `transform_q` for `q = z + i zR`.

## Compute the waist after a lens

```rust
use ricemath_paraxial::{Complex, Waist, rayleigh_range, thin_lens, transform_q};
use ricemath_paraxial::waist_after_system;
let (w0, wavelength) = (0.001_f64, 1e-6); // m, vacuum m
let lens = thin_lens(0.1)?; // focal length, m
let input = Waist::new(w0, 0.0); // waist at the lens
let out = waist_after_system(lens, input, wavelength, 1.0, 1.0)?;
println!("waist radius = {} m at {} m", out.radius, out.position);
let zr = rayleigh_range(w0, wavelength, 1.0)?;
let q = transform_q(lens, Complex::new(0.0, zr))?;
println!("q = {} + {}i m", q.re, q.im);
assert!(out.radius < w0 && out.position > 0.0);
assert!((q.re + out.position).abs() < 1e-12);
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `m` | A, D none; B length; C 1/length | finite elements | `InvalidInput` |
| `q` | length | finite, `q.im > 0` | `InvalidInput` |
| `waist` | length | radius finite and > 0; position finite | `InvalidInput` |
| `wavelength` (vacuum) | length | finite, > 0 | `InvalidInput` |
| `index_in`, `index_out` | none | finite, > 0 | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the bad argument. Correct that input.
`Error::NoValue { reason }` occurs when `C q + D = 0` or a result is not finite.
`waist_after_system` also returns it when the output `Im q` is not positive (for example,
a matrix with a negative determinant). `transform_q` does not reject that case: check `q.im`.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json). It is not a uniform relative-error guarantee.

| Function | f64 | f32 |
|---|---|---|
| `transform_q` | 0.409 | 0.218 |
| `waist_after_system` | 0.303 | 0.770 |

## Pitfalls

- The input position is relative to the input plane: negative when the waist lies before it.
- The output position is relative to the output plane.
- In `q`, `z` is plane minus waist position, so `z` is minus `Waist.position`.
- `index_in` and `index_out` must match the media of the matrix.
- Use the non-reduced matrices of this crate (slope `u`, not `n u`).
- Use one length unit for matrix, waist and wavelength.

## Related

- [Trace rays through ABCD matrices](trace-rays-through-abcd-matrices.md)
- [Compute Gaussian beam radius and curvature](gaussian-beam-radius-and-curvature.md)
- Functions: `system_matrix`, `rayleigh_range` ([index](../../README.md#function-index)).
