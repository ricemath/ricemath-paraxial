# Compute lens images and cardinal points

Compute thick lens effective focal length, thin lens image distance and magnification, and
cardinal points with the lensmaker relation and Gaussian lens equation, using one length unit.
Use `thick_lens_matrix` for the vertex matrix and `cardinal_points` for focal, principal and
nodal coordinates. Power has units of inverse length; magnification is dimensionless.

## Compute a thick lens focal length and a thin lens image

Run this block in a function returning `Result<(), ricemath_paraxial::Error>`.

```rust
use ricemath_paraxial::{Error, thin_lens_image};
use ricemath_paraxial::{cardinal_points, thick_lens_focal_length, thick_lens_matrix};
let (c1, c2, thickness) = (10.0_f64, -10.0, 0.005); // 1/m, 1/m, m
let (glass, medium) = (1.5, 1.0); // refractive indices
let matrix = thick_lens_matrix(c1, c2, thickness, glass, medium)?;
let focal = thick_lens_focal_length(c1, c2, thickness, glass, medium)?;
let points = cardinal_points(matrix, medium, medium)?;
println!(
    "effective focal length = {focal} m, power = {} 1/m",
    points.power
);
println!("back focal coordinate = {} m", points.back_focal_point);
assert!((points.back_focal_point - points.back_principal_point - focal).abs() < 1e-12);
// A separate thin lens: object distance is positive before the lens.
let image = thin_lens_image(0.1_f64, 0.2)?;
println!(
    "image distance = {} m, magnification = {}",
    image.distance, image.magnification
);
assert!((image.distance - 0.2).abs() < 1e-12);
assert!((image.magnification + 1.0).abs() < 1e-12);
assert!(matches!(
    thin_lens_image(0.1_f64, 0.1),
    Err(Error::NoValue { .. })
));
Ok(())
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `curvature_1`, `curvature_2` | 1/length | finite; 0 is flat | `InvalidInput` |
| `thickness` | length | finite, >= 0 | `InvalidInput` |
| `lens_index`, `medium_index` | none | finite, > 0 | `InvalidInput` |
| `focal_length` | length | finite, not 0 | `InvalidInput` |
| `object_distance` | length | finite; signed | `InvalidInput` |
| `m` | A, D none; B length; C 1/length | finite elements | `InvalidInput` |
| `index_in`, `index_out` | none | finite, > 0 | `InvalidInput` |

## Handle errors

`Error::InvalidInput { name, reason }` names the first bad argument. Correct that input.
`Error::NoValue { reason }` means the result is not finite, the lens has zero power when
requesting focal length, the system is afocal (`C = 0`) when requesting cardinal points,
or the object is in the focal plane when requesting an image. A zero-power matrix is allowed.

## Accuracy

Each number is the largest fraction used of the bound `16 eps scale` in the fixture rows of the
[validation report](../validation-report.json). It is not a uniform relative-error guarantee.
See [PLAN.md C8](../../PLAN.md#design-points) for the sensitivity scale.

| Function | f64 | f32 |
|---|---|---|
| `thick_lens_matrix` | 0.125 | 0.291 |
| `thick_lens_focal_length` | 0.111 | 0.111 |
| `thin_lens_image` | 0.927 | 0.479 |
| `cardinal_points` | 0.083 | 0.144 |

The [lens spec](../../spec/lens.yaml) and [cardinal spec](../../spec/cardinal.yaml) cite
M. Born and E. Wolf, *Principles of Optics*, with `read: none` and `locator: missing`.

## Pitfalls

- Pass curvature `1/R`, positive when the centre of curvature lies after the surface.
- The thick lens assumes the same surrounding medium on both sides.
- Effective focal length differs from the back focal coordinate measured from the rear vertex.
- Front cardinal coordinates refer to the input plane; back coordinates refer to the output plane.
  Both increase along light travel. Front and back focal lengths are `index_in / power` and
  `index_out / power`; they can differ when the surrounding indices differ.
- A real object's thin lens distance is positive before the lens. A virtual image has negative
  image distance; negative magnification means inversion.
- Use a system matrix for a thick lens or several elements, rather than treating it as a thin lens.

## Related

- [Trace rays through ABCD matrices](trace-rays-through-abcd-matrices.md)
- [Propagate a Gaussian beam through an optical system](gaussian-beam-through-optical-system.md)
- [Choose a function](index.md#which-function-do-i-need)
