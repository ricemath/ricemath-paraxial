# ricemath-paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

This crate is written in Rust. It is for engineers and scientists who design lenses, laser beams and laser cavities.
It gives ABCD ray transfer matrices, Gaussian beams and the q law, two-mirror laser resonators, lensmaker relations, cardinal points and Seidel aberration sums.
It uses the first-order (small-angle) relations of the textbooks in [Sources](#sources). The Seidel sums add third-order terms.

- `no_std`: disable the default `std` feature for microcontrollers.
- No allocation.
- No unsafe code.
- `f32` and `f64` through the sealed `Float` trait.
- Transcendental operations use `libm` in both modes, so the result bits are the same on every platform.

## Install

```sh
cargo add ricemath-paraxial
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-paraxial = "0.1"
```

For `no_std`, use `ricemath-paraxial = { version = "0.1", default-features = false }`.

- Supported Rust: version 1.85 or later (edition 2024).
- Supported platforms: any platform that Rust supports. The crate has one dependency, `libm`, and makes no system calls. It also builds without `std`.
- Versions: 0.1.0 and 0.1.1 are on crates.io.

Import the functions and types from the crate root:

```rust
use ricemath_paraxial::{Ray, RayMatrix, propagation, thin_lens, trace_ray};
```

Some functions are in a module. Import them with the module name, for example `use ricemath_paraxial::matrix::grin_medium;`.
The modules are `beam`, `cardinal`, `cavity`, `gaussian`, `lens`, `matrix` and `seidel`.

## Quick start

This program gets a result. It traces a parallel ray through a thin lens to its focal plane.

```rust
use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
fn main() -> Result<(), ricemath_paraxial::Error> {
    // Use metres throughout; the ray starts 2 mm above the axis.
    let focal_length = 0.1_f64;
    let lens = thin_lens(focal_length)?;
    let space = propagation(focal_length)?;
    // Elements appear in the order encountered by light.
    let system = system_matrix(&[lens, space])?;
    let image_ray = trace_ray(system, Ray::new(0.002, 0.0))?;
    println!("{image_ray:?}");
    Ok(())
}
```

Printed result:

```text
Ray { height: 0.0, slope: -0.02 }
```

This program shows an error. A thin lens with a focal length of 0 is not valid, so the function returns `Err`.

```rust
use ricemath_paraxial::thin_lens;
fn main() {
    // A focal length of 0 is not valid.
    match thin_lens(0.0_f64) {
        Ok(matrix) => println!("{matrix:?}"),
        Err(error) => println!("error: {error}"),
    }
}
```

Printed result:

```text
error: invalid input focal_length: must not be 0
```

## Functions

The crate has 49 public functions. Each function returns `Result<value, Error>` and accepts `f32` or `f64` through the sealed `Float` trait.
The first table is the index of the 25 functions that the crate root re-exports. Each name links to its section.

Units: choose one length unit, written **L** below (for example metres). Use it for all lengths and wavelengths.
Curvature is inverse length, **1/L**. Refractive indices and magnifications have no dimension.
Angles are radians. Ray slope is `dy/dz`, a ratio equal to the paraxial angle.
In each ABCD matrix, A and D have no dimension, B has units L and C has units 1/L.
Beam radii are `1/e²` intensity radii. Wavelengths are vacuum wavelengths, except for the cavity rule in [Errors](#errors).

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`propagation`](#propagation) | ABCD matrix | distance (L) | Free propagation; signed distance. |
| [`thin_lens`](#thin_lens) | ABCD matrix | focal length (L) | Focal length must be nonzero. |
| [`curved_mirror`](#curved_mirror) | ABCD matrix | curvature (1/L) | Unfolded mirror; positive curvature is concave. |
| [`curved_interface`](#curved_interface) | ABCD matrix | curvature (1/L), indices before/after | Zero curvature gives a flat interface. |
| [`compose`](#compose) | ABCD matrix | second matrix, first matrix | Returns second × first. |
| [`system_matrix`](#system_matrix) | ABCD matrix | slice of matrices | Elements in light-travel order; empty slice gives identity. |
| [`trace_ray`](#trace_ray) | height (L), slope (ratio) | matrix, ray height (L) and slope (ratio) | Slopes are in the medium, not reduced slopes. |
| [`determinant`](#determinant) | determinant (dimensionless) | matrix | A physical system from n1 to n2 has determinant n1/n2. |
| [`rayleigh_range`](#rayleigh_range) | Rayleigh range (L) | waist radius (L), wavelength (L), index | Gaussian beam relation π n w0²/λ0. |
| [`beam_radius`](#beam_radius) | beam radius (L) | waist radius (L), Rayleigh range (L), z (L) | z is measured from the waist. |
| [`wavefront_curvature`](#wavefront_curvature) | wavefront curvature (1/L) | Rayleigh range (L), z (L) | Returns 1/R, zero at the waist. |
| [`gouy_phase`](#gouy_phase) | Gouy phase (rad) | Rayleigh range (L), z (L) | Signed phase atan(z/zR). |
| [`divergence_half_angle`](#divergence_half_angle) | far-field half-angle (rad) | waist radius (L), wavelength (L), index | Paraxial relation λ0/(π n w0). |
| [`waist_from_beam`](#waist_from_beam) | waist radius and position (L) | beam radius (L), curvature (1/L), wavelength (L), index | Position relative to the supplied plane. |
| [`transform_q`](#transform_q) | complex q (L) | matrix, complex q (L) | q' = (A q + B)/(C q + D); Im q must be positive. |
| [`waist_after_system`](#waist_after_system) | waist radius and position (L) | matrix, waist (L), wavelength (L), input/output indices | Input and output positions refer to their respective planes. |
| [`g_parameter`](#g_parameter) | g (dimensionless) | cavity length (L), mirror curvature (1/L) | g = 1 − L c; does not itself test cavity stability. |
| [`cavity_waist`](#cavity_waist) | waist radius and position (L) | length (L), two curvatures (1/L), wavelength (L) | Fundamental mode; position from mirror 1 toward mirror 2. |
| [`mirror_spot_radii`](#mirror_spot_radii) | two spot radii (L) | length (L), two curvatures (1/L), wavelength (L) | Tuple ordered mirror 1, mirror 2. |
| [`gouy_phase_one_pass`](#gouy_phase_one_pass) | one-pass Gouy phase (rad) | length (L), two curvatures (1/L) | Stable two-mirror cavity only. |
| [`thick_lens_matrix`](#thick_lens_matrix) | ABCD matrix | two curvatures (1/L), thickness (L), lens/medium indices | Vertex-to-vertex matrix; same medium on both sides. |
| [`thick_lens_focal_length`](#thick_lens_focal_length) | effective focal length (L) | two curvatures (1/L), thickness (L), lens/medium indices | Thick lensmaker relation. |
| [`thin_lens_image`](#thin_lens_image) | image distance (L), magnification (dimensionless) | focal length (L), object distance (L) | Image distance negative for a virtual image. |
| [`cardinal_points`](#cardinal_points) | power (1/L), focal/principal/nodal coordinates (L) | matrix, input/output indices | Front points from input plane, back points from output plane. |
| [`surface_seidel`](#surface_seidel) | five Seidel sums (L) | curvature (1/L), indices before/after, marginal/chief rays (L, ratio) | One spherical refracting surface; sums depend on ray normalization. |

These functions are in modules. Each section gives the module path.

| Function | Module | What it does |
|---|---|---|
| [`grin_medium`](#grin_medium) | `matrix` | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`matrix_power`](#matrix_power) | `matrix` | Repeats the same system many times. |
| [`real_refract`](#real_refract) | `matrix` | Bends one ray at a curved surface with the exact law of refraction. |
| [`real_transfer`](#real_transfer) | `matrix` | Moves one ray straight through free space with no small-angle rule. |
| [`rayleigh_range_m2`](#rayleigh_range_m2) | `gaussian` | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`divergence_half_angle_m2`](#divergence_half_angle_m2) | `gaussian` | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) | `gaussian` | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) | `gaussian` | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`mode_overlap`](#mode_overlap) | `beam` | Tells you how well two beams fit each other. |
| [`mode_matching_distances`](#mode_matching_distances) | `beam` | Tells you where to put a lens so that one beam waist is turned into another. |
| [`round_trip_stability`](#round_trip_stability) | `cavity` | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`round_trip_q`](#round_trip_q) | `cavity` | Finds the beam that repeats itself after one round trip. |
| [`round_trip_gouy`](#round_trip_gouy) | `cavity` | Tells you the Gouy phase of one full round trip. |
| [`abbe_number`](#abbe_number) | `lens` | Tells you how much the colour of the light changes the index of a glass. |
| [`partial_dispersion`](#partial_dispersion) | `lens` | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`axial_colour`](#axial_colour) | `lens` | Tells you how far the focus of a single lens moves between colours. |
| [`achromat_powers`](#achromat_powers) | `lens` | Splits the power of a lens pair so that two colours focus at the same point. |
| [`secondary_spectrum`](#secondary_spectrum) | `lens` | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`system_image`](#system_image) | `cardinal` | Tells you where a whole system makes the image of an object. |
| [`matrix_from_cardinal`](#matrix_from_cardinal) | `cardinal` | Builds the matrix of a system from its power and principal points. |
| [`system_seidel`](#system_seidel) | `seidel` | Tells you the five main image errors of a whole system of surfaces. |
| [`stop_shift_seidel`](#stop_shift_seidel) | `seidel` | Tells you how the five image errors change when you move the aperture stop. |
| [`thin_lens_seidel`](#thin_lens_seidel) | `seidel` | Tells you the five main image errors of one thin lens. |
| [`best_form_shape`](#best_form_shape) | `seidel` | Tells you the lens shape that gives the least spherical error. |

### Guides

Use the [guide index and question-to-function map](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/index.md) to find a function.

- [Trace rays through ABCD matrices](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/trace-rays-through-abcd-matrices.md): propagation, lenses, mirrors and refracting surfaces.
- [Compute Gaussian beam radius and curvature](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/gaussian-beam-radius-and-curvature.md): Rayleigh range, Gouy phase, divergence and waist recovery.
- [Propagate a Gaussian beam through an optical system](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/gaussian-beam-through-optical-system.md): complex q parameter and output waist.
- [Compute two-mirror laser cavity modes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/two-mirror-laser-cavity-modes.md): stability, waist, mirror spots and one-pass Gouy phase.
- [Compute lens images and cardinal points](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/lens-images-and-cardinal-points.md): thick lens matrices and focal lengths, thin lens images and system reference points.
- [Compute Seidel surface aberration sums](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/seidel-surface-aberration-sums.md): spherical aberration, coma, astigmatism, Petzval curvature and distortion.

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::propagation`.

  ```rust
  pub fn propagation<T: Float>(distance: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | `T` | L | Length of the gap | Any finite number. A negative number moves the ray backward. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - Fields of `RayMatrix` (first use is here; `T` is `f32` or `f64`):
    - `a`: The element `A` (the height per height).
    - `b`: The element `B` (the height per slope, a length).
    - `c`: The element `C` (the slope per height, 1 per length).
    - `d`: The element `D` (the slope per slope).
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `distance` is NaN (not a number) or infinite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::propagation;
  let m = propagation(0.5_f64)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: 0.5, c: 0.0, d: 1.0 }
  ```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::thin_lens`.

  ```rust
  pub fn thin_lens<T: Float>(focal_length: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `T` | L | Focal length | Any finite number except 0. A negative number is a diverging lens. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `focal_length` is 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: NaN or infinite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::thin_lens;
  let m = thin_lens(0.1_f64)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: 0.0, c: -10.0, d: 1.0 }
  ```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::curved_mirror`.

  ```rust
  pub fn curved_mirror<T: Float>(curvature: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `T` | 1/L | One divided by the mirror radius | Any finite number. 0 is a flat mirror. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `curvature` is NaN or infinite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::curved_mirror;
  let m = curved_mirror(0.5_f64)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: 0.0, c: -1.0, d: 1.0 }
  ```

- **Method:** The slope changes by minus two times the curvature times the height.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::curved_interface`.

  ```rust
  pub fn curved_interface<T: Float>(curvature: T, index_before: T, index_after: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `T` | 1/L | One divided by the radius | Any finite number. 0 is flat. |
  | `index_before` | `T` | none | Refractive index in front of the surface, above 0 | See the meaning. |
  | `index_after` | `T` | none | Refractive index behind the surface, above 0 | See the meaning. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `curvature` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: an index is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::curved_interface;
  let m = curved_interface(10.0_f64, 1.0, 1.5)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: 0.0, c: -3.3333333333333335, d: 0.6666666666666666 }
  ```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::compose`.

  ```rust
  pub fn compose<T: Float>(second: RayMatrix<T>, first: RayMatrix<T>) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `second` | `RayMatrix<T>` | none | The matrix of the part that light meets second | None stated. |
  | `first` | `RayMatrix<T>` | none | The matrix of the part that light meets first | All elements are finite. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{compose, propagation, thin_lens};
  let lens = thin_lens(0.1_f64)?;
  let gap = propagation(0.05)?;
  let m = compose(gap, lens)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 0.5, b: 0.05, c: -10.0, d: 1.0 }
  ```

- **Method:** The two matrices are multiplied, with `second` on the left.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::matrix::grin_medium`.

  ```rust
  pub fn grin_medium<T: Float>(length: T, gradient: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `T` | L | Length of the rod | Finite. |
  | `gradient` | `T` | 1/L | Strength of the index change | Finite. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::matrix::grin_medium;
  let m = grin_medium(0.01_f64, 20.0)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 0.9800665778412416, b: 0.009933466539753062, c: -3.9733866159012243, d: 0.9800665778412416 }
  ```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `matrix_power`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::matrix::matrix_power`.

  ```rust
  pub fn matrix_power<T: Float>(m: RayMatrix<T>, n: u32) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The matrix of one pass, with finite elements | See the meaning. |
  | `n` | `u32` | none | The number of passes, a whole number of 0 or more | See the meaning. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element of `m` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a product is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::propagation;
  use ricemath_paraxial::matrix::matrix_power;
  let one_pass = propagation(0.1_f64)?;
  let m = matrix_power(one_pass, 3)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: 0.30000000000000004, c: 0.0, d: 1.0 }
  ```

- **Method:** The matrix is multiplied by itself `n` times.

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::system_matrix`.

  ```rust
  pub fn system_matrix<T: Float>(elements: &[RayMatrix<T>]) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elements` | `&[RayMatrix<T>]` | none | A list of matrices in the order that the light meets them | Each element is finite. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a product is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{propagation, system_matrix, thin_lens};
  let lens = thin_lens(0.1_f64)?;
  let gap = propagation(0.05)?;
  let m = system_matrix(&[lens, gap])?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 0.5, b: 0.05, c: -10.0, d: 1.0 }
  ```

- **Method:** The matrices are multiplied in order, with the first part on the right.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::trace_ray`.

  ```rust
  pub fn trace_ray<T: Float>(m: RayMatrix<T>, ray: Ray<T>) -> Result<Ray<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The system matrix, with finite elements | See the meaning. |
  | `ray` | `Ray<T>` | rad | The start height, and the start slope | Both are finite. |

- **Result:** `Result<Ray<T>, Error>`. A ray with the new height and slope. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - Fields of `Ray` (first use is here; `T` is `f32` or `f64`):
    - `height`: The height `y` (a length).
    - `slope`: The slope `u = dy/dz` (a ratio; the paraxial angle in radians).
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: the matrix. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: the ray is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{Ray, thin_lens, trace_ray};
  let lens = thin_lens(0.1_f64)?;
  let after = trace_ray(lens, Ray::new(0.002, 0.01))?;
  println!("{after:?}");
  ```

  Printed result:

  ```text
  Ray { height: 0.002, slope: -0.01 }
  ```

- **Method:** The matrix is multiplied by the height and slope of the ray.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::matrix::real_refract`.

  ```rust
  pub fn real_refract<T: Float>(curvature: T, index_before: T, index_after: T, ray: Ray<T>) -> Result<Ray<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `T` | 1/L | One divided by the radius | Finite. |
  | `index_before` | `T` | none | Index before the surface, above 0 | See the meaning. |
  | `index_after` | `T` | none | Index after the surface, above 0 | See the meaning. |
  | `ray` | `Ray<T>` | none | The height and the tangent of the slope angle | Both are finite. |

- **Result:** `Result<Ray<T>, Error>`. A ray after the surface. Unit: none, or see the fields.
  - `Ray`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: an index is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the ray does not leave the surface (total internal reflection). Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::Ray;
  use ricemath_paraxial::matrix::real_refract;
  let ray = Ray::new(0.01_f64, 0.1);
  let after = real_refract(10.0, 1.0, 1.5, ray)?;
  println!("{after:?}");
  ```

  Printed result:

  ```text
  Ray { height: 0.010034230366708056, slope: 0.032398935537926124 }
  ```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::matrix::real_transfer`.

  ```rust
  pub fn real_transfer<T: Float>(distance: T, ray: Ray<T>) -> Result<Ray<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `distance` | `T` | L | Length of the gap | Finite. |
  | `ray` | `Ray<T>` | none | The height and the tangent of the slope angle | Both are finite. |

- **Result:** `Result<Ray<T>, Error>`. A ray at the end of the gap. Unit: none, or see the fields.
  - `Ray`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::Ray;
  use ricemath_paraxial::matrix::real_transfer;
  let ray = Ray::new(0.01_f64, 0.1);
  let after = real_transfer(0.1, ray)?;
  println!("{after:?}");
  ```

  Printed result:

  ```text
  Ray { height: 0.020000000000000004, slope: 0.1 }
  ```

- **Method:** The height grows by the tangent of the slope times the distance.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::determinant`.

  ```rust
  pub fn determinant<T: Float>(m: RayMatrix<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | A matrix with finite elements | See the meaning. |

- **Result:** `Result<T, Error>`. One number. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{determinant, thin_lens};
  let lens = thin_lens(0.1_f64)?;
  let d = determinant(lens)?;
  println!("{d:?}");
  ```

  Printed result:

  ```text
  1.0
  ```

- **Method:** The product of the two diagonal elements minus the product of the other two.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::rayleigh_range`.

  ```rust
  pub fn rayleigh_range<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `T` | L | Radius of the waist | Finite and above 0. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index` | `T` | none | Refractive index of the medium | Finite and above 0. |

- **Result:** `Result<T, Error>`. The Rayleigh range, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large for the number type. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::rayleigh_range;
  let z_r = rayleigh_range(0.5e-3_f64, 633e-9, 1.0)?;
  println!("{z_r:?}");
  ```

  Printed result:

  ```text
  1.2407553924130306
  ```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::beam_radius`.

  ```rust
  pub fn beam_radius<T: Float>(waist_radius: T, rayleigh_range: T, z: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `T` | L | Radius at the waist | Finite and above 0. |
  | `rayleigh_range` | `T` | L | The Rayleigh range | Finite and above 0. |
  | `z` | `T` | L | Distance from the waist | Finite. Positive is after the waist. |

- **Result:** `Result<T, Error>`. The beam radius at `z`, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `waist_radius`. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `z` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::beam_radius;
  let w = beam_radius(0.5e-3_f64, 1.24, 2.0)?;
  println!("{w:?}");
  ```

  Printed result:

  ```text
  0.0009488752309730793
  ```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::wavefront_curvature`.

  ```rust
  pub fn wavefront_curvature<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `T` | L | The Rayleigh range | Finite and above 0. |
  | `z` | `T` | L | Distance from the waist | Finite. |

- **Result:** `Result<T, Error>`. The curvature, in 1 per your length unit. It is 0 at the waist. Unit: 1/L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `z` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::wavefront_curvature;
  let c = wavefront_curvature(1.24_f64, 2.0)?;
  println!("{c:?}");
  ```

  Printed result:

  ```text
  0.36116729268997394
  ```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gouy_phase`.

  ```rust
  pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `T` | L | The Rayleigh range | Finite and above 0. |
  | `z` | `T` | L | Distance from the waist | Finite. |

- **Result:** `Result<T, Error>`. The phase, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `z` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gouy_phase;
  let phase = gouy_phase(1.24_f64, 2.0)?;
  println!("{phase:?}");
  ```

  Printed result:

  ```text
  1.01580059945631
  ```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::divergence_half_angle`.

  ```rust
  pub fn divergence_half_angle<T: Float>(waist_radius: T, wavelength: T, index: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `T` | L | Radius of the waist | Finite and above 0. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index` | `T` | none | Refractive index | Finite and above 0. |

- **Result:** `Result<T, Error>`. The half angle, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::divergence_half_angle;
  let theta = divergence_half_angle(0.5e-3_f64, 633e-9, 1.0)?;
  println!("{theta:?}");
  ```

  Printed result:

  ```text
  0.000402980315908679
  ```

- **Method:** The wavelength divided by pi, the index and the waist radius.

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::waist_from_beam`.

  ```rust
  pub fn waist_from_beam<T: Float>(beam_radius: T, curvature: T, wavelength: T, index: T) -> Result<Waist<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `beam_radius` | `T` | L | Radius at the measured place | Finite and above 0. |
  | `curvature` | `T` | 1/L | Wave front curvature there | Finite. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index` | `T` | none | Refractive index | Finite and above 0. |

- **Result:** `Result<Waist<T>, Error>`. A waist: its radius and its distance from the measured place. Unit: none, or see the fields.
  - Fields of `Waist` (first use is here; `T` is `f32` or `f64`):
    - `radius`: The waist radius `w0` (the `1/e^2` intensity radius, a length).
    - `position`: The coordinate of the waist relative to the reference plane, along the direction of propagation: negative when the waist lies before the plane.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0 where it must be. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::waist_from_beam;
  let waist = waist_from_beam(1.0e-3_f64, 0.5, 633e-9, 1.0)?;
  println!("{waist:?}");
  ```

  Printed result:

  ```text
  Waist { radius: 0.00037377247368739484, position: -1.7205882758272117 }
  ```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gaussian::rayleigh_range_m2`.

  ```rust
  pub fn rayleigh_range_m2<T: Float>(waist_radius: T, wavelength: T, index: T, m2: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `T` | L | Radius of the waist | Finite and above 0. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index` | `T` | none | Refractive index | Finite and above 0. |
  | `m2` | `T` | none | The M squared value | Finite and at least 1. |

- **Result:** `Result<T, Error>`. The Rayleigh range, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `m2` is below 1. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gaussian::rayleigh_range_m2;
  let z_r = rayleigh_range_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
  println!("{z_r:?}");
  ```

  Printed result:

  ```text
  0.9544272249331004
  ```

- **Method:** The ideal Rayleigh range divided by `m2`.

### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gaussian::divergence_half_angle_m2`.

  ```rust
  pub fn divergence_half_angle_m2<T: Float>(waist_radius: T, wavelength: T, index: T, m2: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_radius` | `T` | L | Radius of the waist | Finite and above 0. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index` | `T` | none | Refractive index | Finite and above 0. |
  | `m2` | `T` | none | The M squared value | Finite and at least 1. |

- **Result:** `Result<T, Error>`. The half angle, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `m2` is below 1. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gaussian::divergence_half_angle_m2;
  let theta = divergence_half_angle_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
  println!("{theta:?}");
  ```

  Printed result:

  ```text
  0.0005238744106812827
  ```

- **Method:** The ideal half angle times `m2`.

### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gaussian::gouy_phase_hermite_gauss`.

  ```rust
  pub fn gouy_phase_hermite_gauss<T: Float>(rayleigh_range: T, z: T, m: u32, n: u32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `T` | L | The Rayleigh range | Finite and above 0. |
  | `z` | `T` | L | Distance from the waist | Finite. |
  | `m` | `u32` | none | Mode number across, a whole number of 0 or more | See the meaning. |
  | `n` | `u32` | none | Mode number up and down, a whole number of 0 or more | See the meaning. |

- **Result:** `Result<T, Error>`. The phase, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `z` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss;
  let phase = gouy_phase_hermite_gauss(1.24_f64, 2.0, 1, 0)?;
  println!("{phase:?}");
  ```

  Printed result:

  ```text
  2.03160119891262
  ```

- **Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss`.

  ```rust
  pub fn gouy_phase_laguerre_gauss<T: Float>(rayleigh_range: T, z: T, p: u32, l: i32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `rayleigh_range` | `T` | L | The Rayleigh range | Finite and above 0. |
  | `z` | `T` | L | Distance from the waist | Finite. |
  | `p` | `u32` | none | Ring number, a whole number of 0 or more | See the meaning. |
  | `l` | `i32` | none | Twist number, any whole number | None stated. |

- **Result:** `Result<T, Error>`. The phase, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `z` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss;
  let phase = gouy_phase_laguerre_gauss(1.24_f64, 2.0, 0, 1)?;
  println!("{phase:?}");
  ```

  Printed result:

  ```text
  2.03160119891262
  ```

- **Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::transform_q`.

  ```rust
  pub fn transform_q<T: Float>(m: RayMatrix<T>, q: Complex<T>) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The system matrix | All elements are finite. |
  | `q` | `Complex<T>` | none | The q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. |

- **Result:** `Result<Complex<T>, Error>`. The q parameter after the system. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - Fields of `Complex` (first use is here; `T` is `f32` or `f64`):
    - `re`: The real part.
    - `im`: The imaginary part.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element of `m`. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: a part of `q` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result has no finite value. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{Complex, thin_lens, transform_q};
  let lens = thin_lens(0.1_f64)?;
  let q = Complex::new(-0.5, 1.24);
  let q_after = transform_q(lens, q)?;
  println!("{q_after:?}");
  ```

  Printed result:

  ```text
  Complex { re: -0.0968381112984823, im: 0.006534569983136593 }
  ```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::waist_after_system`.

  ```rust
  pub fn waist_after_system<T: Float>(m: RayMatrix<T>, waist: Waist<T>, wavelength: T, index_in: T, index_out: T) -> Result<Waist<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The system matrix | All elements are finite. |
  | `waist` | `Waist<T>` | none | The waist before the system: its radius and its position | None stated. |
  | `wavelength` | `T` | L | Vacuum wavelength | Finite and above 0. |
  | `index_in` | `T` | none | Index before the system, above 0 | See the meaning. |
  | `index_out` | `T` | none | Index after the system, above 0 | See the meaning. |

- **Result:** `Result<Waist<T>, Error>`. The new waist: its radius and its position. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - `Waist`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0 where it must be. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result has no finite value. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{Waist, propagation, system_matrix, thin_lens, waist_after_system};
  let gap = propagation(0.5_f64)?;
  let lens = thin_lens(0.2)?;
  let m = system_matrix(&[gap, lens])?;
  let waist = waist_after_system(m, Waist::new(0.5e-3, 0.0), 633e-9, 1.0, 1.0)?;
  println!("{waist:?}");
  ```

  Printed result:

  ```text
  Waist { radius: 7.833868729251943e-5, position: 0.20736433991205816 }
  ```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::beam::mode_overlap`.

  ```rust
  pub fn mode_overlap<T: Float>(q1: Complex<T>, q2: Complex<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q1` | `Complex<T>` | none | The q parameter of the first beam | None stated. |
  | `q2` | `Complex<T>` | none | The q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

- **Result:** `Result<T, Error>`. A number from 0 to 1. A value of 1 means a perfect fit. Unit: none, or see the fields.
  - `Complex`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `q1`. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `q2` is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::Complex;
  use ricemath_paraxial::beam::mode_overlap;
  let q1 = Complex::new(0.0_f64, 1.24);
  let q2 = Complex::new(0.3, 1.0);
  let overlap = mode_overlap(q1, q2)?;
  println!("{overlap:?}");
  ```

  Printed result:

  ```text
  0.9711018873835069
  ```

- **Method:** The overlap integral of two Gaussian beams in closed form.

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::beam::mode_matching_distances`.

  ```rust
  pub fn mode_matching_distances<T: Float>(waist_in: T, waist_out: T, focal_length: T, wavelength: T, index: T) -> Result<(T, T), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `waist_in` | `T` | L | Radius of the first waist | Above 0. |
  | `waist_out` | `T` | L | Radius of the wanted waist | Above 0. |
  | `focal_length` | `T` | L | Focal length of the lens | Above 0. |
  | `wavelength` | `T` | L | Vacuum wavelength | Above 0. |
  | `index` | `T` | none | Refractive index | Above 0. |

- **Result:** `Result<(T, T), Error>`. Two distances: from the first waist to the lens, and from the lens to the new waist. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the focal length is too short for this pair of waists. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::beam::mode_matching_distances;
  let (d_in, d_out) = mode_matching_distances(0.2e-3_f64, 0.5e-3, 1.0, 633e-9, 1.0)?;
  println!("{d_in:?} {d_out:?}");
  ```

  Printed result:

  ```text
  1.3472599415980318 3.1703746349876987
  ```

- **Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::g_parameter`.

  ```rust
  pub fn g_parameter<T: Float>(length: T, curvature: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `T` | L | Distance between the mirrors | Finite and above 0. |
  | `curvature` | `T` | 1/L | Mirror curvature | Finite. |

- **Result:** `Result<T, Error>`. The g number. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: `length` is not finite or not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `curvature` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::g_parameter;
  let g = g_parameter(0.3_f64, 1.0)?;
  println!("{g:?}");
  ```

  Printed result:

  ```text
  0.7
  ```

- **Method:** One minus the length times the curvature.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cavity_waist`.

  ```rust
  pub fn cavity_waist<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<Waist<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `T` | L | Distance between the mirrors | Finite and above 0. |
  | `curvature_1` | `T` | 1/L | Curvature of the first mirror | Finite. |
  | `curvature_2` | `T` | 1/L | Curvature of the second mirror | Finite. |
  | `wavelength` | `T` | L | Wavelength in the cavity | Finite and above 0. |

- **Result:** `Result<Waist<T>, Error>`. A waist: its radius and its distance from the first mirror. Unit: none, or see the fields.
  - `Waist`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the cavity is not stable and has no steady beam. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::cavity_waist;
  let waist = cavity_waist(0.3_f64, 1.0, 1.0, 1064e-9)?;
  println!("{waist:?}");
  ```

  Printed result:

  ```text
  Waist { radius: 0.00034775503271534605, position: 0.15 }
  ```

- **Method:** The waist comes from the g numbers of the two mirrors.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::mirror_spot_radii`.

  ```rust
  pub fn mirror_spot_radii<T: Float>(length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Result<(T, T), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `T` | L | Distance between the mirrors | Finite and above 0. |
  | `curvature_1` | `T` | 1/L | Curvature of the first mirror | Finite. |
  | `curvature_2` | `T` | 1/L | Curvature of the second mirror | Finite. |
  | `wavelength` | `T` | L | Wavelength in the cavity | Finite and above 0. |

- **Result:** `Result<(T, T), Error>`. Two radii: on the first mirror and on the second mirror. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the cavity is not stable. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::mirror_spot_radii;
  let (w1, w2) = mirror_spot_radii(0.3_f64, 1.0, 1.0, 1064e-9)?;
  println!("{w1:?} {w2:?}");
  ```

  Printed result:

  ```text
  0.0003771932922784089 0.0003771932922784089
  ```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::gouy_phase_one_pass`.

  ```rust
  pub fn gouy_phase_one_pass<T: Float>(length: T, curvature_1: T, curvature_2: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `length` | `T` | L | Distance between the mirrors | Finite and above 0. |
  | `curvature_1` | `T` | 1/L | Curvature of the first mirror | Finite. |
  | `curvature_2` | `T` | 1/L | Curvature of the second mirror | Finite. |

- **Result:** `Result<T, Error>`. The phase, in radians. Unit: rad.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the cavity is not stable. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::gouy_phase_one_pass;
  let phase = gouy_phase_one_pass(0.3_f64, 1.0, 1.0)?;
  println!("{phase:?}");
  ```

  Printed result:

  ```text
  0.7953988301841435
  ```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cavity::round_trip_stability`.

  ```rust
  pub fn round_trip_stability<T: Float>(m: RayMatrix<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The matrix of one full round trip | All elements are finite. |

- **Result:** `Result<T, Error>`. A number. The cavity is stable when its size is below 1. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element of `m` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
  use ricemath_paraxial::cavity::round_trip_stability;
  let gap = propagation(0.3_f64)?;
  let mirror = curved_mirror(1.0)?;
  let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
  let s = round_trip_stability(round_trip)?;
  println!("{s:?}");
  ```

  Printed result:

  ```text
  -0.019999999999999962
  ```

- **Method:** Half of the sum of A and D of the round trip matrix.

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cavity::round_trip_q`.

  ```rust
  pub fn round_trip_q<T: Float>(m: RayMatrix<T>) -> Result<Complex<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The matrix of one full round trip | All elements are finite. |

- **Result:** `Result<Complex<T>, Error>`. The q parameter of the repeating beam, a complex number. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - `Complex`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element of `m` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the cavity is not stable. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
  use ricemath_paraxial::cavity::round_trip_q;
  let gap = propagation(0.3_f64)?;
  let mirror = curved_mirror(1.0)?;
  let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
  let q = round_trip_q(round_trip)?;
  println!("{q:?}");
  ```

  Printed result:

  ```text
  Complex { re: -0.15000000000000002, im: 0.35707142142714254 }
  ```

- **Method:** The q law is set equal to q, and the result is solved for q.

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cavity::round_trip_gouy`.

  ```rust
  pub fn round_trip_gouy<T: Float>(m: RayMatrix<T>) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The matrix of one full round trip | All elements are finite. |

- **Result:** `Result<T, Error>`. The phase, in radians. Unit: rad.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an element of `m` is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the cavity is not stable. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
  use ricemath_paraxial::cavity::round_trip_gouy;
  let gap = propagation(0.3_f64)?;
  let mirror = curved_mirror(1.0)?;
  let round_trip = system_matrix(&[gap, mirror, gap, mirror])?;
  let phase = round_trip_gouy(round_trip)?;
  println!("{phase:?}");
  ```

  Printed result:

  ```text
  1.5907976603682872
  ```

- **Method:** The arc cosine of half of the sum of A and D.

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::thick_lens_matrix`.

  ```rust
  pub fn thick_lens_matrix<T: Float>(curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | `T` | 1/L | Curvature of the first face | Finite. |
  | `curvature_2` | `T` | 1/L | Curvature of the second face | Finite. |
  | `thickness` | `T` | L | Thickness on the axis | Finite. |
  | `lens_index` | `T` | none | Index of the glass, above 0 | See the meaning. |
  | `medium_index` | `T` | none | Index around the lens, above 0 | See the meaning. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: an element of the result is too large. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::thick_lens_matrix;
  let m = thick_lens_matrix(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 0.9833333333333333, b: 0.0033333333333333335, c: -9.916666666666666, d: 0.9833333333333333 }
  ```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::thick_lens_focal_length`.

  ```rust
  pub fn thick_lens_focal_length<T: Float>(curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature_1` | `T` | 1/L | Curvature of the first face | Finite. |
  | `curvature_2` | `T` | 1/L | Curvature of the second face | Finite. |
  | `thickness` | `T` | L | Thickness on the axis | Finite. |
  | `lens_index` | `T` | none | Index of the glass, above 0 | See the meaning. |
  | `medium_index` | `T` | none | Index around the lens, above 0 | See the meaning. |

- **Result:** `Result<T, Error>`. The focal length, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the lens has no power (it is afocal) so the focal length is infinite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::thick_lens_focal_length;
  let f = thick_lens_focal_length(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
  println!("{f:?}");
  ```

  Printed result:

  ```text
  0.10084033613445378
  ```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::thin_lens_image`.

  ```rust
  pub fn thin_lens_image<T: Float>(focal_length: T, object_distance: T) -> Result<Image<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `T` | L | Focal length | Finite and not 0. |
  | `object_distance` | `T` | L | Distance from the object to the lens | Finite. |

- **Result:** `Result<Image<T>, Error>`. An image: its distance behind the lens and its magnification. Unit: none, or see the fields.
  - Fields of `Image` (first use is here; `T` is `f32` or `f64`):
    - `distance`: The image distance `s'` behind the lens (negative for a virtual image).
    - `magnification`: The transverse magnification `m = -s'/s`.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `focal_length` is 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the object is in the focal plane so the image is at infinity. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::thin_lens_image;
  let image = thin_lens_image(0.1_f64, 0.3)?;
  println!("{image:?}");
  ```

  Printed result:

  ```text
  Image { distance: 0.15000000000000002, magnification: -0.5000000000000001 }
  ```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::lens::abbe_number`.

  ```rust
  pub fn abbe_number<T: Float>(index_d: T, index_f: T, index_c: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index_d` | `T` | none | Index at the yellow d line | Finite and above 0. |
  | `index_f` | `T` | none | Index at the blue F line | Finite and above 0. |
  | `index_c` | `T` | none | Index at the red C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** `Result<T, Error>`. The Abbe number. A high number means little colour spread. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an index is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `index_f` equals `index_c`. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::lens::abbe_number;
  let v = abbe_number(1.52_f64, 1.526, 1.517)?;
  println!("{v:?}");
  ```

  Printed result:

  ```text
  57.77777777777702
  ```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::lens::partial_dispersion`.

  ```rust
  pub fn partial_dispersion<T: Float>(index_short: T, index_long: T, index_f: T, index_c: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `index_short` | `T` | none | Index at the shorter wavelength | Finite and above 0. |
  | `index_long` | `T` | none | Index at the longer wavelength | Finite and above 0. |
  | `index_f` | `T` | none | Index at the F line | Finite and above 0. |
  | `index_c` | `T` | none | Index at the C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** `Result<T, Error>`. The partial dispersion, a number without a unit. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an index is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `index_f` equals `index_c`. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::lens::partial_dispersion;
  let p = partial_dispersion(1.524_f64, 1.518, 1.526, 1.517)?;
  println!("{p:?}");
  ```

  Printed result:

  ```text
  0.6666666666666584
  ```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::lens::axial_colour`.

  ```rust
  pub fn axial_colour<T: Float>(focal_length: T, abbe: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `T` | L | Focal length | Finite and not 0. |
  | `abbe` | `T` | none | Abbe number of the glass | Finite and not 0. |

- **Result:** `Result<T, Error>`. The focus shift, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::lens::axial_colour;
  let shift = axial_colour(0.1_f64, 64.0)?;
  println!("{shift:?}");
  ```

  Printed result:

  ```text
  0.0015625
  ```

- **Method:** The focal length divided by the Abbe number.

### `achromat_powers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::lens::achromat_powers`.

  ```rust
  pub fn achromat_powers<T: Float>(power: T, abbe_1: T, abbe_2: T) -> Result<(T, T), Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `T` | 1/L | The wanted power of the pair | Finite and not 0. |
  | `abbe_1` | `T` | none | Abbe number of the first glass | Finite and not 0. |
  | `abbe_2` | `T` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** `Result<(T, T), Error>`. Two powers: one for each lens. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite or is 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: the two Abbe numbers are equal. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::lens::achromat_powers;
  let (p1, p2) = achromat_powers(10.0_f64, 64.0, 36.0)?;
  println!("{p1:?} {p2:?}");
  ```

  Printed result:

  ```text
  22.857142857142858 -12.857142857142858
  ```

- **Method:** The two powers add up to the total power, and their colour effects cancel.

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::lens::secondary_spectrum`.

  ```rust
  pub fn secondary_spectrum<T: Float>(focal_length: T, partial_1: T, abbe_1: T, partial_2: T, abbe_2: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `focal_length` | `T` | L | Focal length of the pair | Finite and not 0. |
  | `partial_1` | `T` | none | Partial dispersion of the first glass | Finite. |
  | `abbe_1` | `T` | none | Abbe number of the first glass | Finite and not 0. |
  | `partial_2` | `T` | none | Partial dispersion of the second glass | Finite. |
  | `abbe_2` | `T` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** `Result<T, Error>`. The focus shift that stays, in your length unit. Unit: L.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: the two Abbe numbers are equal. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::lens::secondary_spectrum;
  let shift = secondary_spectrum(0.1_f64, 0.53, 64.0, 0.58, 36.0)?;
  println!("{shift:?}");
  ```

  Printed result:

  ```text
  -0.00017857142857142835
  ```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cardinal_points`.

  ```rust
  pub fn cardinal_points<T: Float>(m: RayMatrix<T>, index_in: T, index_out: T) -> Result<CardinalPoints<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The system matrix | All elements are finite. |
  | `index_in` | `T` | none | Index in front of the system | Finite and above 0. |
  | `index_out` | `T` | none | Index behind the system | Finite and above 0. |

- **Result:** `Result<CardinalPoints<T>, Error>`. The power and the places of the focal, principal and nodal points. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - Fields of `CardinalPoints` (first use is here; `T` is `f32` or `f64`):
    - `power`: The power `P` (1 per length): the front focal length is `n1 / P`, the back focal length `n2 / P`.
    - `front_focal_point`: The front focal point `F`.
    - `back_focal_point`: The back focal point `F'`.
    - `front_principal_point`: The front principal point `H`.
    - `back_principal_point`: The back principal point `H'`.
    - `front_nodal_point`: The front nodal point `N`.
    - `back_nodal_point`: The back nodal point `N'`.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the system has no power (an afocal system has no finite points). Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{cardinal_points, thick_lens_matrix};
  let m = thick_lens_matrix(10.0_f64, -10.0, 0.005, 1.5, 1.0)?;
  let points = cardinal_points(m, 1.0, 1.0)?;
  println!("{points:?}");
  ```

  Printed result:

  ```text
  CardinalPoints { power: 9.916666666666666, front_focal_point: -0.09915966386554621, back_focal_point: 0.09915966386554621, front_principal_point: 0.0016806722689075683, back_principal_point: -0.0016806722689075683, front_nodal_point: 0.0016806722689075683, back_nodal_point: -0.0016806722689075683 }
  ```

- **Method:** The points are read from the elements of the matrix and the two indices.

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cardinal::system_image`.

  ```rust
  pub fn system_image<T: Float>(m: RayMatrix<T>, object_distance: T) -> Result<Image<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | `RayMatrix<T>` | none | The system matrix, from the object plane to the image plane | All elements are finite. |
  | `object_distance` | `T` | L | Distance from the front of the system to the object | Finite. |

- **Result:** `Result<Image<T>, Error>`. An image: its distance and its magnification. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
  - `Image`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the image is at infinity. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::thin_lens;
  use ricemath_paraxial::cardinal::system_image;
  let m = thin_lens(0.1_f64)?;
  let image = system_image(m, 0.3)?;
  println!("{image:?}");
  ```

  Printed result:

  ```text
  Image { distance: 0.15, magnification: -0.5 }
  ```

- **Method:** The image is where the ray height after the system is 0 for any start slope.

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::cardinal::matrix_from_cardinal`.

  ```rust
  pub fn matrix_from_cardinal<T: Float>(power: T, front_principal_point: T, back_principal_point: T, index_in: T, index_out: T) -> Result<RayMatrix<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `T` | 1/L | The power of the system | Finite and not 0. |
  | `front_principal_point` | `T` | L | Place of the front principal point | Finite. |
  | `back_principal_point` | `T` | L | Place of the back principal point | Finite. |
  | `index_in` | `T` | none | Index in front | Finite and above 0. |
  | `index_out` | `T` | none | Index behind | Finite and above 0. |

- **Result:** `Result<RayMatrix<T>, Error>`. A ray matrix. Unit: none, or see the fields.
  - `RayMatrix`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the power is 0. Correct it: Change the inputs so that the result has a finite value.
  - `Error::NoValue`: a result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::cardinal::matrix_from_cardinal;
  let m = matrix_from_cardinal(10.0_f64, 0.0, 0.0, 1.0, 1.0)?;
  println!("{m:?}");
  ```

  Printed result:

  ```text
  RayMatrix { a: 1.0, b: -0.0, c: -10.0, d: 1.0 }
  ```

- **Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::surface_seidel`.

  ```rust
  pub fn surface_seidel<T: Float>(curvature: T, index_before: T, index_after: T, marginal: Ray<T>, chief: Ray<T>) -> Result<SeidelSums<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvature` | `T` | 1/L | Curvature of the surface | Finite. |
  | `index_before` | `T` | none | Index before the surface, above 0 | See the meaning. |
  | `index_after` | `T` | none | Index after the surface, above 0 | See the meaning. |
  | `marginal` | `Ray<T>` | none | The marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
  | `chief` | `Ray<T>` | none | The chief ray (a ray through the centre of the opening), as height and slope | Finite. |

- **Result:** `Result<SeidelSums<T>, Error>`. The five Seidel sums for the surface. Unit: none, or see the fields.
  - `Ray`: the fields are in the section of the first function that uses it.
  - Fields of `SeidelSums` (first use is here; `T` is `f32` or `f64`):
    - `spherical`: `S_I`, spherical aberration.
    - `coma`: `S_II`, coma.
    - `astigmatism`: `S_III`, astigmatism.
    - `petzval`: `S_IV`, the Petzval curvature of field.
    - `distortion`: `S_V`, distortion.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: an index is not above 0. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a sum is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{Ray, surface_seidel};
  let marginal = Ray::new(0.01_f64, 0.0);
  let chief = Ray::new(0.002, 0.05);
  let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?;
  println!("{sums:?}");
  ```

  Printed result:

  ```text
  SeidelSums { spherical: 2.222222222222223e-6, coma: 1.555555555555556e-6, astigmatism: 1.0888888888888893e-6, petzval: 8.333333333333336e-7, distortion: 1.3455555555555561e-6 }
  ```

- **Method:** The third-order formulas of Seidel for a spherical surface.

### `system_seidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::seidel::system_seidel`.

  ```rust
  pub fn system_seidel<T: Float>(curvatures: &[T], indices: &[T], gaps: &[T], marginal: Ray<T>, chief: Ray<T>) -> Result<SeidelSums<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `curvatures` | `&[T]` | 1/L | A list with the curvature of each surface | Finite. |
  | `indices` | `&[T]` | none | A list with one more index than surfaces: the index before the first surface, then the index after each surface | Above 0. |
  | `gaps` | `&[T]` | L | A list with the distance from each surface to the next one | It has one value less than the surfaces. Finite. |
  | `marginal` | `Ray<T>` | none | The marginal ray at the first surface | None stated. |
  | `chief` | `Ray<T>` | none | The chief ray at the first surface | None stated. |

- **Result:** `Result<SeidelSums<T>, Error>`. The five Seidel sums for the whole system. Unit: none, or see the fields.
  - `Ray`: the fields are in the section of the first function that uses it.
  - `SeidelSums`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: the lists have lengths that do not fit. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a sum is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::Ray;
  use ricemath_paraxial::seidel::system_seidel;
  let marginal = Ray::new(0.01_f64, 0.0);
  let chief = Ray::new(0.002, 0.05);
  let sums = system_seidel(&[10.0, -10.0], &[1.0, 1.5, 1.0], &[0.005], marginal, chief)?;
  println!("{sums:?}");
  ```

  Printed result:

  ```text
  SeidelSums { spherical: 3.1735145543981476e-5, coma: 3.6009537037037203e-7, astigmatism: 1.137312592592593e-6, petzval: 1.6666666666666667e-6, distortion: 1.3098388148148153e-6 }
  ```

- **Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::seidel::stop_shift_seidel`.

  ```rust
  pub fn stop_shift_seidel<T: Float>(sums: SeidelSums<T>, e: T) -> Result<SeidelSums<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sums` | `SeidelSums<T>` | none | The five Seidel sums for the first stop place | Finite. |
  | `e` | `T` | none | The stop shift, a number without a unit | Finite. |

- **Result:** `Result<SeidelSums<T>, Error>`. The five Seidel sums for the new stop place. Unit: none, or see the fields.
  - `SeidelSums`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::{Ray, surface_seidel};
  use ricemath_paraxial::seidel::stop_shift_seidel;
  let marginal = Ray::new(0.01_f64, 0.0);
  let chief = Ray::new(0.002, 0.05);
  let sums = surface_seidel(10.0, 1.0, 1.5, marginal, chief)?;
  let moved = stop_shift_seidel(sums, 0.1)?;
  println!("{moved:?}");
  ```

  Printed result:

  ```text
  SeidelSums { spherical: 2.222222222222223e-6, coma: 1.7777777777777784e-6, astigmatism: 1.4222222222222227e-6, petzval: 8.333333333333336e-7, distortion: 1.804444444444445e-6 }
  ```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::seidel::thin_lens_seidel`.

  ```rust
  pub fn thin_lens_seidel<T: Float>(power: T, lens_index: T, shape: T, position: T, height: T, lagrange: T) -> Result<SeidelSums<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `power` | `T` | 1/L | Power of the lens | Finite and not 0. |
  | `lens_index` | `T` | none | Index of the glass | Finite and above 1. |
  | `shape` | `T` | none | The shape factor of the lens | Finite. |
  | `position` | `T` | none | The object position factor | Finite. |
  | `height` | `T` | L | Marginal ray height at the lens | Finite. |
  | `lagrange` | `T` | none | The Lagrange invariant of the system | Finite. |

- **Result:** `Result<SeidelSums<T>, Error>`. The five Seidel sums for the lens. Unit: none, or see the fields.
  - `SeidelSums`: the fields are in the section of the first function that uses it.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not valid. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: a sum is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::seidel::thin_lens_seidel;
  let sums = thin_lens_seidel(10.0_f64, 1.5, 0.0, 0.0, 0.01, 0.001)?;
  println!("{sums:?}");
  ```

  Printed result:

  ```text
  SeidelSums { spherical: 2.2499999999999998e-5, coma: 0.0, astigmatism: 9.999999999999999e-6, petzval: 6.666666666666666e-6, distortion: 0.0 }
  ```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `T` is `f32` or `f64`. Path: `ricemath_paraxial::seidel::best_form_shape`.

  ```rust
  pub fn best_form_shape<T: Float>(lens_index: T, position: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `lens_index` | `T` | none | Index of the glass | Finite and above 1. |
  | `position` | `T` | none | The object position factor | Finite. |

- **Result:** `Result<T, Error>`. The shape factor of the best lens. Unit: none, or see the fields.
- **Errors:** the function returns `Err(Error)` in these cases.
  - `Error::InvalidInput`: an input is not finite. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::InvalidInput`: `lens_index` is not above 1. Correct it: Give a value that is inside the limits of the Inputs table.
  - `Error::NoValue`: the result is not finite. Correct it: Change the inputs so that the result has a finite value.
- **Example:** run it in a function that returns `Result<(), ricemath_paraxial::Error>`.

  ```rust
  use ricemath_paraxial::seidel::best_form_shape;
  let shape = best_form_shape(1.5_f64, 0.0)?;
  println!("{shape:?}");
  ```

  Printed result:

  ```text
  -0.0
  ```

- **Method:** The shape that sets the spherical sum to its smallest value.

## Errors

All functions return the non-exhaustive [`Error`](https://github.com/ricemath/ricemath-paraxial/blob/main/src/error.rs) type when they fail.
`Error::InvalidInput { name, reason }` names the first invalid argument in signature order.
All numeric inputs must be finite. Radii, wavelengths, Rayleigh ranges, indices and cavity lengths must be positive.
Focal lengths must be nonzero. Lens thickness must be nonnegative.
`transform_q` requires a finite q with a positive imaginary part. Structured inputs use their argument name in errors.

`Error::NoValue { reason }` means that valid inputs have no finite result. Examples: an afocal focal length or afocal cardinal points,
an object in the focal plane, an unstable cavity, a zero q-law denominator, a nonpositive output Im q in `waist_after_system`,
or a nonfinite computed result. The [specifications](https://github.com/ricemath/ricemath-paraxial/blob/main/spec/) give the rules of each function.
A cavity is stable for `0 < g1 g2 < 1`. Other boundary cases return `NoValue`, except the symmetric confocal limit at exactly `g1 = g2 = 0`.
Cavity functions assume index 1. In another medium, supply λ0/n.

Light travels along increasing z. Surface curvature is positive when its centre is after the surface.
Mirror curvature is positive for a concave mirror. Mirrors are unfolded.
A negative `Waist.position` puts the waist before its reference plane. The complex beam parameter is q = z + i zR.
These are small-angle, first-order relations. The Seidel sums add third-order terms for one surface.
Large angles and a far-field divergence that is not small are outside the paraxial model.

## Number types

Select the number type with an input suffix such as `0.1_f32` or `0.1_f64`. There is no implicit type conversion.
The crate allocates nothing. Transcendental operations use `libm` through `Float`, with and without `std`.

## Accuracy

Every function was compared with an independent calculation in 60-digit arithmetic (mpmath). The comparison covers the 25 root functions, with 1,335 `f64` cases (199 of them error cases) and 1,324 `f32` cases (204 error cases).
A second comparison used numpy `float64` on 938 `f64` cases and 934 `f32` cases. It leaves out cases where a reference value is not available or is ill-conditioned.
Tests in the crate also check identities and physical properties. The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) does not count these tests.
The allowed error is 16 times the machine epsilon times a scale that grows with the sensitivity of the inputs. The epsilon is 2⁻⁵² for `f64` and 2⁻²³ for `f32`.
The largest error found is 0.927 of the allowed error for `f64` and 0.770 for `f32`. These are results of the test cases, not a guarantee of the relative error for all inputs.

## Sources

The code is written new from the mathematical relations. It uses these methods:

- ABCD matrices, Gaussian beams, the q law and two-mirror resonators: A. E. Siegman, *Lasers*, and H. Kogelnik and T. Li, *Laser beams and resonators*.
- Lensmaker relations and cardinal points: M. Born and E. Wolf, *Principles of Optics*.
- Seidel surface sums: W. T. Welford, *Aberrations of Optical Systems*.

The authors did not read the text of these books for the formulas, and the citations have no page locator. The comparison values come from mpmath 1.4.1 and numpy 2.5.5 (both BSD-3-Clause licence).
See [PROVENANCE.md](https://github.com/ricemath/ricemath-paraxial/blob/main/PROVENANCE.md) for the details of each source and of its use, and [NOTICE](https://github.com/ricemath/ricemath-paraxial/blob/main/NOTICE) for third-party notices.

## Release notes

Newest first. The full list, with the other languages, is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

### Next release (not released yet)

- This page has a section for each function, with plain words, inputs, result, errors, an example and the method.

### 0.1.1 (2026-12-08)

- The README explains the library for a new user, with a checked example.

### 0.1.0 (2026-12-08)

- First release on crates.io. It has 25 functions in `f32` and `f64`: ray matrices, Gaussian beams, beams through systems, cavities, lenses, cardinal points and Seidel aberrations.
- Every function returns a value or a clear `Error`. The crate works without `std` and allocates nothing.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
