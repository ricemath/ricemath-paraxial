# ricemath-paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

Not in this language: rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

Run this command in your project:

```sh
cargo add ricemath-paraxial
```

Or add this line to the `[dependencies]` section of Cargo.toml:

```toml
ricemath-paraxial = "0.1"
```

- **Rust version:** 1.85 or later (Rust 2024 edition).
- **Platforms:** every platform that Rust supports. The crate has no system calls. It also works without the standard library (`no_std`), for example on microcontrollers.
- **`no_std`:** turn off the default `std` feature: `ricemath-paraxial = { version = "0.1", default-features = false }`.
- **SIMD (optional):** turn on the feature `simd`: `ricemath-paraxial = { version = "0.1", features = ["simd"] }`. This enables AVX2 kernels on x86-64 and NEON kernels on ARM64 for `rayleigh_range_batch` and `divergence_half_angle_batch`. The feature is off by default. With `std`, the crate picks the kernel at run time; `batch_kernel` names it. Results do not change: each lane has the same bits as the scalar function. See the [measured gains](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/benchmarks.md). ARM64 speed has not been measured.
- **Perl:** run `cpanm Math::RiceMath::Paraxial`. See [docs/perl.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md).
- [Excel add-in](docs/excel.md)
- [Worked examples](docs/pages/examples.md): daily lens, laser beam, cavity and ray trace calculations with their results.
- **Import:** `use ricemath_paraxial::thin_lens;`. The crate root has 25 scalar functions, two batch functions, and `batch_kernel`. The other functions are in the modules `matrix`, `gaussian`, `beam`, `cavity`, `lens`, `cardinal`, `seidel` and `batch`. The section of each function shows its `use` line.

What else the crate gives:

- No allocation.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64` through the sealed `Float` trait.
- Transcendental operations (for example `sin`, `exp` and `atan`) use `libm` in both modes, so the result bits are the same on every platform.

## Quick start

This program gets a result. It finds where a lens makes the image of an object.
The tested copy of each example is in [tests/doc_examples.rs](https://github.com/ricemath/ricemath-paraxial/blob/main/tests/doc_examples.rs).

```rust
use ricemath_paraxial::thin_lens_image;

fn main() -> Result<(), ricemath_paraxial::Error> {
    
    // A lens of focal length 0.1 m and an object 0.2 m in front of it.
    let image = thin_lens_image(0.1_f64, 0.2)?;
    println!("{image:?}");
    Ok(())
}
```

It prints:

```text
Image { distance: 0.2, magnification: -1.0 }
```

This program shows an error. A focal length of 0 is not valid, so the function gives an `Error` and no matrix.

```rust
use ricemath_paraxial::thin_lens;

fn main() {
    
    // A focal length of 0 is not valid.
    match thin_lens(0.0_f64) {
        Ok(matrix) => println!("{matrix:?}"),
        Err(error) => println!("{error}"),
    }
}
```

It prints:

```text
invalid input focal_length: must not be 0
```

## Functions

The crate has 49 scalar functions, two batch functions, and `batch_kernel`. Each scalar function accepts `f32` or `f64` through the sealed `Float` trait. In the signatures, `T` is `f32` or `f64`. Each function returns `Result<value, Error>`.

The index below lists every function. Each name links to its section.

| Function | Group | What it does |
|---|---|---|
| [`propagation`](#propagation) | Ray matrices | Gives the matrix for light that travels through free space. |
| [`thin_lens`](#thin_lens) | Ray matrices | Gives the matrix for a thin lens. |
| [`curved_mirror`](#curved_mirror) | Ray matrices | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`curved_interface`](#curved_interface) | Ray matrices | Gives the matrix for one curved surface between two materials. |
| [`compose`](#compose) | Ray matrices | Joins two matrices into one. |
| [`grin_medium`](#grin_medium) | Ray matrices | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`matrix_power`](#matrix_power) | Ray matrices | Repeats the same system many times. |
| [`system_matrix`](#system_matrix) | Ray matrices | Joins a list of parts into one matrix. |
| [`trace_ray`](#trace_ray) | Ray matrices | Follows one ray through a system. |
| [`real_refract`](#real_refract) | Ray matrices | Bends one ray at a curved surface with the exact law of refraction. |
| [`real_transfer`](#real_transfer) | Ray matrices | Moves one ray straight through free space with no small-angle rule. |
| [`determinant`](#determinant) | Ray matrices | Gives a check number for a matrix. |
| [`rayleigh_range`](#rayleigh_range) | Gaussian beams | Tells you how far a laser beam stays narrow after its waist. |
| [`beam_radius`](#beam_radius) | Gaussian beams | Tells you how wide a laser beam is at a given distance from its waist. |
| [`wavefront_curvature`](#wavefront_curvature) | Gaussian beams | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`gouy_phase`](#gouy_phase) | Gaussian beams | Tells you the extra phase that a beam gets on its way through the waist. |
| [`divergence_half_angle`](#divergence_half_angle) | Gaussian beams | Tells you how fast a laser beam spreads out far from its waist. |
| [`waist_from_beam`](#waist_from_beam) | Gaussian beams | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`rayleigh_range_m2`](#rayleigh_range_m2) | Gaussian beams | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`divergence_half_angle_m2`](#divergence_half_angle_m2) | Gaussian beams | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) | Gaussian beams | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) | Gaussian beams | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`transform_q`](#transform_q) | Beams through systems | Tells you how a lens system changes a laser beam. |
| [`waist_after_system`](#waist_after_system) | Beams through systems | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`mode_overlap`](#mode_overlap) | Beams through systems | Tells you how well two beams fit each other. |
| [`mode_matching_distances`](#mode_matching_distances) | Beams through systems | Tells you where to put a lens so that one beam waist is turned into another. |
| [`g_parameter`](#g_parameter) | Cavities | Gives the g number of one mirror of a cavity. |
| [`cavity_waist`](#cavity_waist) | Cavities | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`mirror_spot_radii`](#mirror_spot_radii) | Cavities | Tells you how wide the beam is on each mirror of a cavity. |
| [`gouy_phase_one_pass`](#gouy_phase_one_pass) | Cavities | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`round_trip_stability`](#round_trip_stability) | Cavities | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`round_trip_q`](#round_trip_q) | Cavities | Finds the beam that repeats itself after one round trip. |
| [`round_trip_gouy`](#round_trip_gouy) | Cavities | Tells you the Gouy phase of one full round trip. |
| [`thick_lens_matrix`](#thick_lens_matrix) | Lenses | Gives the matrix for a lens that has a real thickness. |
| [`thick_lens_focal_length`](#thick_lens_focal_length) | Lenses | Tells you the focal length of a lens that has a real thickness. |
| [`thin_lens_image`](#thin_lens_image) | Lenses | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`abbe_number`](#abbe_number) | Lenses | Tells you how much the colour of the light changes the index of a glass. |
| [`partial_dispersion`](#partial_dispersion) | Lenses | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`axial_colour`](#axial_colour) | Lenses | Tells you how far the focus of a single lens moves between colours. |
| [`achromat_powers`](#achromat_powers) | Lenses | Splits the power of a lens pair so that two colours focus at the same point. |
| [`secondary_spectrum`](#secondary_spectrum) | Lenses | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`cardinal_points`](#cardinal_points) | Focal, principal and nodal points | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`system_image`](#system_image) | Focal, principal and nodal points | Tells you where a whole system makes the image of an object. |
| [`matrix_from_cardinal`](#matrix_from_cardinal) | Focal, principal and nodal points | Builds the matrix of a system from its power and principal points. |
| [`surface_seidel`](#surface_seidel) | Seidel aberrations | Tells you how much one curved surface adds to each of the five main image errors. |
| [`system_seidel`](#system_seidel) | Seidel aberrations | Tells you the five main image errors of a whole system of surfaces. |
| [`stop_shift_seidel`](#stop_shift_seidel) | Seidel aberrations | Tells you how the five image errors change when you move the aperture stop. |
| [`thin_lens_seidel`](#thin_lens_seidel) | Seidel aberrations | Tells you the five main image errors of one thin lens. |
| [`best_form_shape`](#best_form_shape) | Seidel aberrations | Tells you the lens shape that gives the least spherical error. |

**Words to know**

- **Paraxial:** describes light rays that stay close to the main line of the system and make only small angles with it.
- **Optical axis:** the straight line through the centre of the lenses and mirrors.
- **Ray:** one line of light. Here it has a height above the axis and a slope.
- **Slope:** the angle of a ray to the axis, in radians. For small angles it is nearly the same as the angle itself.
- **Radian:** a unit of angle. A half turn is about 3.14159 radians.
- **Ray matrix (ABCD matrix):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **Focal length:** the distance from a lens to the point where parallel light meets.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **Refractive index:** a number that tells how much a material slows light. Vacuum has index 1.
- **Wavelength:** the distance between two crests of a light wave. This library uses the wavelength in vacuum.
- **Gaussian beam:** a laser beam whose brightness is highest in the middle and falls off smoothly to the sides.
- **Waist:** the narrowest place of a beam.
- **Beam radius:** the distance from the beam centre to where the brightness falls to 1/e^2 (about 13.5 percent) of its centre value.
- **Rayleigh range:** the distance from the waist over which the beam area doubles.
- **Divergence:** the angle at which a beam spreads out far from its waist.
- **Wavefront curvature:** how much the surface of equal phase of the beam bends at one place.
- **Gouy phase:** an extra phase shift that a beam gets when it passes through its waist.
- **q parameter:** one complex number that holds both the position and the size of a beam.
- **M squared (M2):** a number, 1 or more, that tells how far a real beam is from an ideal Gaussian beam.
- **Cavity:** a space between two mirrors that traps light.
- **Stable cavity:** a cavity that holds a steady beam. The g parameters tell if it is stable.
- **Principal points and nodal points:** special places on the axis that let you treat a thick system as a thin lens.
- **Abbe number:** a number that tells how much the index of a glass changes with colour.
- **Seidel sums:** five numbers that tell how large the main image errors (aberrations) of an optical surface are.
- **Aberration:** an error that makes an image blurred or bent.

**Conventions**

- Units: choose one length unit, written **L** below (for example metres). Use it for all lengths and wavelengths.
- Curvature is inverse length, **1/L**. Refractive indices and magnifications have no unit.
- Angles are radians. Ray slope is `dy/dz`, a ratio equal to the paraxial angle. The slope is the slope in the medium, not the reduced slope.
- In each ABCD matrix, A and D have no unit, B has the unit L and C has the unit 1/L.
- A physical system from index n1 to index n2 has the determinant n1/n2.
- Beam radii are `1/e²` intensity radii. Wavelengths are vacuum wavelengths, except for the cavity functions (see below).
- Light travels along increasing z. Surface curvature is positive when its centre is after the surface.
- Mirror curvature is positive for a concave mirror. Mirrors are unfolded.
- A negative `Waist.position` puts the waist before its reference plane. The complex beam parameter is q = z + i zR.
- Cavity functions assume index 1. In another medium, supply λ0/n as the wavelength.
- These are small-angle, first-order relations. The Seidel sums add third-order terms for one surface. Large angles and a far-field divergence that is not small are outside the paraxial model.

**Guides**

Use the [guide index and question-to-function map](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/index.md) to find a function.

- [Trace rays through ABCD matrices](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/trace-rays-through-abcd-matrices.md): propagation, lenses, mirrors and refracting surfaces.
- [Compute Gaussian beam radius and curvature](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/gaussian-beam-radius-and-curvature.md): Rayleigh range, Gouy phase, divergence and waist recovery.
- [Propagate a Gaussian beam through an optical system](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/gaussian-beam-through-optical-system.md): complex q parameter and output waist.
- [Compute two-mirror laser cavity modes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/two-mirror-laser-cavity-modes.md): stability, waist, mirror spots and one-pass Gouy phase.
- [Compute lens images and cardinal points](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/lens-images-and-cardinal-points.md): thick lens matrices and focal lengths, thin lens images and system reference points.
- [Compute Seidel surface aberration sums](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/seidel-surface-aberration-sums.md): spherical aberration, coma, astigmatism, Petzval curvature and distortion.

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:**

```rust
pub fn propagation<T: Float>(distance: T) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `distance`: type `T`; unit L; meaning length of the gap, in your length unit; limits Any finite number. A negative number moves the ray backward.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  `RayMatrix<T>` has these public fields:

  - `a`: type `T`; unit none; meaning The element `A` (the height per height).
  - `b`: type `T`; unit L; meaning The element `B` (the height per slope, a length).
  - `c`: type `T`; unit 1/L; meaning The element `C` (the slope per height, 1 per length).
  - `d`: type `T`; unit none; meaning The element `D` (the slope per slope).

  Build one with `RayMatrix::new(a, b, c, d)`.

- **Errors:**

- `Error::InvalidInput`: `distance` is NaN (not a number) or infinite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::propagation;
let m = propagation(0.25_f64)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: 0.25, c: 0.0, d: 1.0 }
```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.
- **Note:** Free propagation; signed distance.

### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:**

```rust
pub fn thin_lens<T: Float>(
    focal_length: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `focal_length`: type `T`; unit L; meaning focal length, in your length unit; limits Any finite number except 0. A negative number is a diverging lens.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: `focal_length` is 0, NaN or infinite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::thin_lens;
let m = thin_lens(0.5_f64)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: 0.0, c: -2.0, d: 1.0 }
```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.
- **Note:** Focal length must be nonzero.

### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:**

```rust
pub fn curved_mirror<T: Float>(
    curvature: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `curvature`: type `T`; unit 1/L; meaning one divided by the mirror radius, in 1 per your length unit; limits Any finite number. 0 is a flat mirror.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: `curvature` is NaN or infinite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::curved_mirror;
let m = curved_mirror(0.2_f64)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: 0.0, c: -0.4, d: 1.0 }
```

- **Method:** The slope changes by minus two times the curvature times the height.
- **Note:** Unfolded mirror; positive curvature is concave.

### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:**

```rust
pub fn curved_interface<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `curvature`: type `T`; unit 1/L; meaning one divided by the radius, in 1 per your length unit; limits Any finite number. 0 is flat.
- `index_before`: type `T`; unit none; meaning refractive index in front of the surface, above 0; limits no limit besides the type
- `index_after`: type `T`; unit none; meaning refractive index behind the surface, above 0; limits no limit besides the type

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: `curvature` is not finite, or an index is not finite or is not above 0. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::curved_interface;
let m = curved_interface(0.05_f64, 1.0, 1.5)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: 0.0, c: -0.016666666666666666, d: 0.6666666666666666 }
```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.
- **Note:** Zero curvature gives a flat interface.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:**

```rust
pub fn compose<T: Float>(
    second: RayMatrix<T>,
    first: RayMatrix<T>,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `second`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of the part that light meets second; limits no limit besides the type
- `first`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of the part that light meets first; limits All elements are finite.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::{compose, propagation, thin_lens};
let lens = thin_lens(0.1_f64)?;
let gap = propagation(0.05)?;
// The gap is second, because light meets the lens first.
let m = compose(gap, lens)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 0.5, b: 0.05, c: -10.0, d: 1.0 }
```

- **Method:** The two matrices are multiplied, with `second` on the left.
- **Note:** Returns second × first.

### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:**

```rust
pub fn grin_medium<T: Float>(
    length: T,
    gradient: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `length`: type `T`; unit L; meaning length of the rod, in your length unit; limits Finite.
- `gradient`: type `T`; unit 1/L; meaning strength of the index change, in 1 per your length unit; limits Finite.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::matrix::grin_medium;
let m = grin_medium(0.2_f64, 4.0)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 0.6967067093471654, b: 0.1793390227248807, c: -2.869424363598091, d: 0.6967067093471654 }
```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.
- **Import:** `use ricemath_paraxial::matrix::grin_medium;` (the crate root does not re-export this function).

### `matrix_power`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:**

```rust
pub fn matrix_power<T: Float>(
    m: RayMatrix<T>,
    n: u32,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of one pass, with finite elements; limits no limit besides the type
- `n`: type `u32`; unit none (whole number); meaning the number of passes, a whole number of 0 or more; limits no limit besides the type

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element of `m` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a product is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::RayMatrix;
use ricemath_paraxial::matrix::matrix_power;
let one_pass = RayMatrix::new(1.0_f64, 0.5, 0.0, 1.0);
let m = matrix_power(one_pass, 4)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: 2.0, c: 0.0, d: 1.0 }
```

- **Method:** The matrix is multiplied by itself `n` times.
- **Import:** `use ricemath_paraxial::matrix::matrix_power;` (the crate root does not re-export this function).

### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:**

```rust
pub fn system_matrix<T: Float>(
    elements: &[RayMatrix<T>],
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `elements`: type `&[RayMatrix<T>]`; unit none; meaning a list of matrices in the order that the light meets them; limits Each element is finite.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a product is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::{propagation, system_matrix, thin_lens};
let lens = thin_lens(0.1_f64)?;
let space = propagation(0.1)?;
let m = system_matrix(&[lens, space])?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 0.0, b: 0.1, c: -10.0, d: 1.0 }
```

- **Method:** The matrices are multiplied in order, with the first part on the right.
- **Note:** Elements in light-travel order; empty slice gives identity.

### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:**

```rust
pub fn trace_ray<T: Float>(
    m: RayMatrix<T>,
    ray: Ray<T>,
) -> Result<Ray<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the system matrix, with finite elements; limits no limit besides the type
- `ray`: type `Ray<T>`; unit L; meaning the start height, in your length unit, and the start slope, in radians; limits Both are finite.

- **Result:**

  - Type: `Ray<T>`.
  - Unit: height: L; slope: rad.
  - Meaning: A ray with the new height and slope.

  `Ray<T>` has these public fields:

  - `height`: type `T`; unit L; meaning The height `y` (a length).
  - `slope`: type `T`; unit rad; meaning The slope `u = dy/dz` (a ratio; the paraxial angle in radians).

  Build one with `Ray::new(height, slope)`.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: the matrix or the ray is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::{
    Ray, propagation, system_matrix, thin_lens, trace_ray,
};
let lens = thin_lens(0.1_f64)?;
let space = propagation(0.1)?;
let system = system_matrix(&[lens, space])?;
// The ray starts 2 mm above the axis and is parallel to it.
let ray = trace_ray(system, Ray::new(0.002, 0.0))?;
println!("{ray:?}");
```

It prints:

```text
Ray { height: 0.0, slope: -0.02 }
```

- **Method:** The matrix is multiplied by the height and slope of the ray.
- **Note:** Slopes are in the medium, not reduced slopes.

### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:**

```rust
pub fn real_refract<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
    ray: Ray<T>,
) -> Result<Ray<T>, Error>
```

- **Inputs:**

- `curvature`: type `T`; unit 1/L; meaning one divided by the radius, in 1 per your length unit; limits Finite.
- `index_before`: type `T`; unit none; meaning index before the surface, above 0; limits no limit besides the type
- `index_after`: type `T`; unit none; meaning index after the surface, above 0; limits no limit besides the type
- `ray`: type `Ray<T>`; unit height: L; tangent: none; meaning the height and the tangent of the slope angle; limits Both are finite.

- **Result:**

  - Type: `Ray<T>`.
  - Unit: height: L; slope: rad.
  - Meaning: A ray after the surface.

  Fields: `Ray<T>` (see [`trace_ray`](#trace_ray)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite, an index is not above 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the ray does not leave the surface (total internal reflection). Use a smaller ray height or slope, or other indices.

- **Example:**

```rust
use ricemath_paraxial::Ray;
use ricemath_paraxial::matrix::real_refract;
let ray = real_refract(0.05_f64, 1.0, 1.5, Ray::new(0.01, 0.02))?;
println!("{ray:?}");
```

It prints:

```text
Ray { height: 0.010000017087378528, slope: 0.013165117366075226 }
```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.
- **Import:** `use ricemath_paraxial::matrix::real_refract;` (the crate root does not re-export this function).

### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:**

```rust
pub fn real_transfer<T: Float>(
    distance: T,
    ray: Ray<T>,
) -> Result<Ray<T>, Error>
```

- **Inputs:**

- `distance`: type `T`; unit L; meaning length of the gap, in your length unit; limits Finite.
- `ray`: type `Ray<T>`; unit height: L; tangent: none; meaning the height and the tangent of the slope angle; limits Both are finite.

- **Result:**

  - Type: `Ray<T>`.
  - Unit: height: L; slope: rad.
  - Meaning: A ray at the end of the gap.

  Fields: `Ray<T>` (see [`trace_ray`](#trace_ray)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::Ray;
use ricemath_paraxial::matrix::real_transfer;
let ray = real_transfer(0.1_f64, Ray::new(0.001, 0.05))?;
println!("{ray:?}");
```

It prints:

```text
Ray { height: 0.006000000000000001, slope: 0.05 }
```

- **Method:** The height grows by the tangent of the slope times the distance.
- **Import:** `use ricemath_paraxial::matrix::real_transfer;` (the crate root does not re-export this function).

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:**

```rust
pub fn determinant<T: Float>(m: RayMatrix<T>) -> Result<T, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning a matrix with finite elements; limits no limit besides the type

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: One number.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::{curved_interface, determinant};
let m = curved_interface(0.05_f64, 1.0, 1.5)?;
let det = determinant(m)?;
println!("{det}");
```

It prints:

```text
0.6666666666666666
```

- **Method:** The product of the two diagonal elements minus the product of the other two.
- **Note:** A physical system from n1 to n2 has determinant n1/n2.

### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:**

```rust
pub fn rayleigh_range<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `waist_radius`: type `T`; unit L; meaning radius of the waist, in your length unit; limits Finite and above 0.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Finite and above 0.
- `index`: type `T`; unit none; meaning refractive index of the medium; limits Finite and above 0.

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The Rayleigh range, in your length unit.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large for the number type. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::rayleigh_range;
// A waist radius of 0.5 mm and a wavelength of 633 nm, in metres.
let zr = rayleigh_range(0.5e-3_f64, 633e-9, 1.0)?;
println!("{zr}");
```

It prints:

```text
1.2407553924130306
```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.
- **Note:** Gaussian beam relation π n w0²/λ0.

### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:**

```rust
pub fn beam_radius<T: Float>(
    waist_radius: T,
    rayleigh_range: T,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `waist_radius`: type `T`; unit L; meaning radius at the waist, in your length unit; limits Finite and above 0.
- `rayleigh_range`: type `T`; unit L; meaning the Rayleigh range, in the same unit; limits Finite and above 0.
- `z`: type `T`; unit L; meaning distance from the waist, in the same unit; limits Finite. Positive is after the waist.

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The beam radius at `z`, in your length unit.

- **Errors:**

- `Error::InvalidInput`: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::beam_radius;
let w = beam_radius(0.5e-3_f64, 1.24, 2.0)?;
println!("{w}");
```

It prints:

```text
0.0009488752309730793
```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.
- **Note:** z is measured from the waist.

### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:**

```rust
pub fn wavefront_curvature<T: Float>(
    rayleigh_range: T,
    z: T,
) -> Result<T, Error>
```

- **Inputs:**

- `rayleigh_range`: type `T`; unit L; meaning the Rayleigh range, in your length unit; limits Finite and above 0.
- `z`: type `T`; unit L; meaning distance from the waist, in the same unit; limits Finite.

- **Result:**

  - Type: `T`.
  - Unit: 1/L.
  - Meaning: The curvature, in 1 per your length unit. It is 0 at the waist.

- **Errors:**

- `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0, or `z` is not finite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::wavefront_curvature;
let c = wavefront_curvature(1.24_f64, 2.0)?;
println!("{c}");
```

It prints:

```text
0.36116729268997394
```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.
- **Note:** Returns 1/R, zero at the waist.

### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:**

```rust
pub fn gouy_phase<T: Float>(rayleigh_range: T, z: T) -> Result<T, Error>
```

- **Inputs:**

- `rayleigh_range`: type `T`; unit L; meaning the Rayleigh range, in your length unit; limits Finite and above 0.
- `z`: type `T`; unit L; meaning distance from the waist, in the same unit; limits Finite.

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The phase, in radians.

- **Errors:**

- `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0, or `z` is not finite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::gouy_phase;
let phase = gouy_phase(1.24_f64, 2.0)?;
println!("{phase}");
```

It prints:

```text
1.01580059945631
```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.
- **Note:** Signed phase atan(z/zR).

### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:**

```rust
pub fn divergence_half_angle<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `waist_radius`: type `T`; unit L; meaning radius of the waist, in your length unit; limits Finite and above 0.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Finite and above 0.
- `index`: type `T`; unit none; meaning refractive index; limits Finite and above 0.

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The half angle, in radians.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::divergence_half_angle;
let angle = divergence_half_angle(0.5e-3_f64, 633e-9, 1.0)?;
println!("{angle}");
```

It prints:

```text
0.000402980315908679
```

- **Method:** The wavelength divided by pi, the index and the waist radius.
- **Note:** Paraxial relation λ0/(π n w0).

### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:**

```rust
pub fn waist_from_beam<T: Float>(
    beam_radius: T,
    curvature: T,
    wavelength: T,
    index: T,
) -> Result<Waist<T>, Error>
```

- **Inputs:**

- `beam_radius`: type `T`; unit L; meaning radius at the measured place, in your length unit; limits Finite and above 0.
- `curvature`: type `T`; unit 1/L; meaning wave front curvature there, in 1 per your length unit; limits Finite.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Finite and above 0.
- `index`: type `T`; unit none; meaning refractive index; limits Finite and above 0.

- **Result:**

  - Type: `Waist<T>`.
  - Unit: L.
  - Meaning: A waist: its radius and its distance from the measured place.

  `Waist<T>` has these public fields:

  - `radius`: type `T`; unit L; meaning The waist radius `w0` (the `1/e^2` intensity radius, a length).
  - `position`: type `T`; unit L; meaning The coordinate of the waist relative to the reference plane, along the direction of propagation: negative when the waist lies before the plane.

  Build one with `Waist::new(radius, position)`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0 where it must be. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::waist_from_beam;
let waist = waist_from_beam(1.0e-3_f64, 0.5, 633e-9, 1.0)?;
println!("{waist:?}");
```

It prints:

```text
Waist { radius: 0.00037377247368739484, position: -1.7205882758272117 }
```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.
- **Note:** Position relative to the supplied plane.

### `rayleigh_range_m2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:**

```rust
pub fn rayleigh_range_m2<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
    m2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `waist_radius`: type `T`; unit L; meaning radius of the waist, in your length unit; limits Finite and above 0.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Finite and above 0.
- `index`: type `T`; unit none; meaning refractive index; limits Finite and above 0.
- `m2`: type `T`; unit none; meaning the M squared value; limits Finite and at least 1.

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The Rayleigh range, in your length unit.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0, or `m2` is below 1. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::gaussian::rayleigh_range_m2;
let zr = rayleigh_range_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
println!("{zr}");
```

It prints:

```text
0.9544272249331004
```

- **Method:** The ideal Rayleigh range divided by `m2`.
- **Import:** `use ricemath_paraxial::gaussian::rayleigh_range_m2;` (the crate root does not re-export this function).

### `divergence_half_angle_m2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:**

```rust
pub fn divergence_half_angle_m2<T: Float>(
    waist_radius: T,
    wavelength: T,
    index: T,
    m2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `waist_radius`: type `T`; unit L; meaning radius of the waist, in your length unit; limits Finite and above 0.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Finite and above 0.
- `index`: type `T`; unit none; meaning refractive index; limits Finite and above 0.
- `m2`: type `T`; unit none; meaning the M squared value; limits Finite and at least 1.

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The half angle, in radians.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0, or `m2` is below 1. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::gaussian::divergence_half_angle_m2;
let angle = divergence_half_angle_m2(0.5e-3_f64, 633e-9, 1.0, 1.3)?;
println!("{angle}");
```

It prints:

```text
0.0005238744106812827
```

- **Method:** The ideal half angle times `m2`.
- **Import:** `use ricemath_paraxial::gaussian::divergence_half_angle_m2;` (the crate root does not re-export this function).

### `gouy_phase_hermite_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:**

```rust
pub fn gouy_phase_hermite_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    m: u32,
    n: u32,
) -> Result<T, Error>
```

- **Inputs:**

- `rayleigh_range`: type `T`; unit L; meaning the Rayleigh range, in your length unit; limits Finite and above 0.
- `z`: type `T`; unit L; meaning distance from the waist, in the same unit; limits Finite.
- `m`: type `u32`; unit none (whole number); meaning mode number across, a whole number of 0 or more; limits no limit besides the type
- `n`: type `u32`; unit none (whole number); meaning mode number up and down, a whole number of 0 or more; limits no limit besides the type

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The phase, in radians.

- **Errors:**

- `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0, `z` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss;
let phase = gouy_phase_hermite_gauss(1.24_f64, 2.0, 1, 0)?;
println!("{phase}");
```

It prints:

```text
2.03160119891262
```

- **Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.
- **Import:** `use ricemath_paraxial::gaussian::gouy_phase_hermite_gauss;` (the crate root does not re-export this function).

### `gouy_phase_laguerre_gauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:**

```rust
pub fn gouy_phase_laguerre_gauss<T: Float>(
    rayleigh_range: T,
    z: T,
    p: u32,
    l: i32,
) -> Result<T, Error>
```

- **Inputs:**

- `rayleigh_range`: type `T`; unit L; meaning the Rayleigh range, in your length unit; limits Finite and above 0.
- `z`: type `T`; unit L; meaning distance from the waist, in the same unit; limits Finite.
- `p`: type `u32`; unit none (whole number); meaning ring number, a whole number of 0 or more; limits no limit besides the type
- `l`: type `i32`; unit none (whole number); meaning twist number, any whole number; limits no limit besides the type

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The phase, in radians.

- **Errors:**

- `Error::InvalidInput`: `rayleigh_range` is not finite or not above 0, `z` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss;
let phase = gouy_phase_laguerre_gauss(1.24_f64, 2.0, 1, 2)?;
println!("{phase}");
```

It prints:

```text
5.07900299728155
```

- **Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.
- **Import:** `use ricemath_paraxial::gaussian::gouy_phase_laguerre_gauss;` (the crate root does not re-export this function).

### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**More detail:** The field is scaled so that the total power over a plane is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate. The sum of the polynomials runs on scaled functions, so orders up to 10000 do not overflow.

**How it fits:** Use [`hermite_gauss_intensity`](#hermite_gauss_intensity) when you need only the brightness. Choose [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) for modes with rings, and [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss) for the phase alone.

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The Hermite-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on the scaled polynomials.

**Example:**

```rust
use ricemath_paraxial::modes::hermite_gauss_amplitude;
let (re, im) = hermite_gauss_amplitude(1, 0, 0.0005_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!(re.is_finite() && im.abs() < 1e-9 * re.abs());
```

**Availability:** Rust only.

### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**More detail:** It is the square of the size of [`hermite_gauss_amplitude`](#hermite_gauss_amplitude), with no phase. The field is scaled so that the intensity over a whole plane adds up to 1.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) when you need the phase too.

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The square of the size of the field.

**Example:**

```rust
use ricemath_paraxial::modes::hermite_gauss_intensity;
let i = hermite_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() < 1e-9 * i);
```

**Availability:** Rust only.

### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**More detail:** The field is scaled so that the total power over a plane is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate. With `p` and `l` both 0 it is the same field as [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) with orders 0.

**How it fits:** Use [`laguerre_gauss_intensity`](#laguerre_gauss_intensity) when you need only the brightness. Choose [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) for modes along two axes, and [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss) for the phase alone.

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The Laguerre-Gauss equation of the Wikipedia article "Gaussian beam", with a recurrence on the scaled polynomials.

**Example:**

```rust
use ricemath_paraxial::modes::laguerre_gauss_amplitude;
let (re, im) = laguerre_gauss_amplitude(1, 2, 0.0005_f64, 0.3, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!(re.is_finite() && im.is_finite());
```

**Availability:** Rust only.

### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**More detail:** It is the square of the size of [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude), with no phase. The field is scaled so that the intensity over a whole plane adds up to 1.

**How it fits:** Use [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) when you need the phase too.

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The square of the size of the field.

**Example:**

```rust
use ricemath_paraxial::modes::laguerre_gauss_intensity;
let i = laguerre_gauss_intensity(0, 0, 0.0_f64, 0.0, 0.0, 1e-3, 1e-6, 1.0).unwrap();
assert!((i - 2.0 / core::f64::consts::PI / 1e-6).abs() < 1e-9 * i);
```

**Availability:** Rust only.

### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**More detail:** The field is the product of two one-axis factors. Each has its own waist and focus position and half of the Gouy phase. The total power is 1. The field has the factor exp(-i k z) with the plane wave left out, so the Gouy phase is plus and the curvature phase is minus, as in the other functions of the crate.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) with orders 0 for a round beam. Choose [`rayleigh_range`](#rayleigh_range) to find the length scale of each axis.

**Inputs:** `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waist_x`, `waist_y`: waist radii, above 0. `z0_x`, `z0_y`: focus positions, finite. `wavelength`, `index`: above 0 and finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

**Method:** The product of the two one-axis Gaussian factors.

**Example:**

```rust
use ricemath_paraxial::modes::elliptical_gauss_amplitude;
let (re, im) = elliptical_gauss_amplitude(0.0_f64, 0.0, 0.0, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0).unwrap();
assert!(re > 0.0 && im.abs() < 1e-12 * re);
```

**Availability:** Rust only.

### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:**

```rust
pub fn transform_q<T: Float>(
    m: RayMatrix<T>,
    q: Complex<T>,
) -> Result<Complex<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the system matrix; limits All elements are finite.
- `q`: type `Complex<T>`; unit L; meaning the q parameter of the beam before the system, a complex number with finite parts; limits The imaginary part must describe a real beam.

- **Result:**

  - Type: `Complex<T>`.
  - Unit: L.
  - Meaning: The q parameter after the system.

  `Complex<T>` has these public fields:

  - `re`: type `T`; unit L; meaning The real part.
  - `im`: type `T`; unit L; meaning The imaginary part.

  Build one with `Complex::new(re, im)`.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element of `m` or a part of `q` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result has no finite value. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::{Complex, propagation, transform_q};
// The beam has its waist at the start plane;
// its Rayleigh range is 1.24 m.
let q = Complex::new(0.0_f64, 1.24);
let m = propagation(1.0)?;
let q_out = transform_q(m, q)?;
println!("{q_out:?}");
```

It prints:

```text
Complex { re: 1.0, im: 1.24 }
```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).
- **Note:** q' = (A q + B)/(C q + D); Im q must be positive.

### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:**

```rust
pub fn waist_after_system<T: Float>(
    m: RayMatrix<T>,
    waist: Waist<T>,
    wavelength: T,
    index_in: T,
    index_out: T,
) -> Result<Waist<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the system matrix; limits All elements are finite.
- `waist`: type `Waist<T>`; unit L; meaning the waist before the system: its radius and its position; limits no limit besides the type
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in your length unit; limits Finite and above 0.
- `index_in`: type `T`; unit none; meaning index before the system, above 0; limits no limit besides the type
- `index_out`: type `T`; unit none; meaning index after the system, above 0; limits no limit besides the type

- **Result:**

  - Type: `Waist<T>`.
  - Unit: L.
  - Meaning: The new waist: its radius and its position.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)), `Waist<T>` (see [`waist_from_beam`](#waist_from_beam)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0 where it must be. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result has no finite value. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::{Waist, thin_lens, waist_after_system};
let lens = thin_lens(0.5_f64)?;
let waist = Waist::new(0.5e-3, -1.0);
let out = waist_after_system(lens, waist, 633e-9, 1.0, 1.0)?;
println!("{out:?}");
```

It prints:

```text
Waist { radius: 0.0001868862368436974, position: 0.569852931043197 }
```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.
- **Note:** Input and output positions refer to their respective planes.

### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:**

```rust
pub fn mode_overlap<T: Float>(
    q1: Complex<T>,
    q2: Complex<T>,
) -> Result<T, Error>
```

- **Inputs:**

- `q1`: type `Complex<T>`; unit L; meaning the q parameter of the first beam; limits no limit besides the type
- `q2`: type `Complex<T>`; unit L; meaning the q parameter of the second beam; limits Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: A number from 0 to 1. A value of 1 means a perfect fit.

  Fields: `Complex<T>` (see [`transform_q`](#transform_q)).

- **Errors:**

- `Error::InvalidInput`: `q1` or `q2` is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::Complex;
use ricemath_paraxial::beam::mode_overlap;
let q1 = Complex::new(0.0_f64, 1.24);
let q2 = Complex::new(0.3, 1.0);
let overlap = mode_overlap(q1, q2)?;
println!("{overlap}");
```

It prints:

```text
0.9711018873835069
```

- **Method:** The overlap integral of two Gaussian beams in closed form.
- **Import:** `use ricemath_paraxial::beam::mode_overlap;` (the crate root does not re-export this function).

### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:**

```rust
pub fn mode_matching_distances<T: Float>(
    waist_in: T,
    waist_out: T,
    focal_length: T,
    wavelength: T,
    index: T,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `waist_in`: type `T`; unit L; meaning radius of the first waist, in your length unit; limits Above 0.
- `waist_out`: type `T`; unit L; meaning radius of the wanted waist, in the same unit; limits Above 0.
- `focal_length`: type `T`; unit L; meaning focal length of the lens, in the same unit; limits Above 0.
- `wavelength`: type `T`; unit L; meaning vacuum wavelength, in the same unit; limits Above 0.
- `index`: type `T`; unit none; meaning refractive index; limits Above 0.

- **Result:**

  - Type: `(T, T)`.
  - Unit: none.
  - Meaning: Two distances: from the first waist to the lens, and from the lens to the new waist.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is not above 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the focal length is too short for this pair of waists. Use a longer focal length.

- **Example:**

```rust
use ricemath_paraxial::beam::mode_matching_distances;
let (to_lens, from_lens) = mode_matching_distances(
    0.5e-3_f64,
    1.0e-3,
    5.0,
    633e-9,
    1.0,
)?;
println!("{to_lens} {from_lens}");
```

It prints:

```text
7.170374634987699 13.681498539950795
```

- **Method:** The distances come from the condition that the lens must turn the first waist into the second.
- **Import:** `use ricemath_paraxial::beam::mode_matching_distances;` (the crate root does not re-export this function).

### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:**

```rust
pub fn g_parameter<T: Float>(
    length: T,
    curvature: T,
) -> Result<T, Error>
```

- **Inputs:**

- `length`: type `T`; unit L; meaning distance between the mirrors, in your length unit; limits Finite and above 0.
- `curvature`: type `T`; unit 1/L; meaning mirror curvature, in 1 per your length unit; limits Finite.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: The g number.

- **Errors:**

- `Error::InvalidInput`: `length` is not finite or not above 0, or `curvature` is not finite. The error names the input. Give a value inside the limits of the Inputs table.

- **Example:**

```rust
use ricemath_paraxial::g_parameter;
let g = g_parameter(0.3_f64, 0.5)?;
println!("{g}");
```

It prints:

```text
0.85
```

- **Method:** One minus the length times the curvature.
- **Note:** g = 1 − L c; does not itself test cavity stability.

### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:**

```rust
pub fn cavity_waist<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
    wavelength: T,
) -> Result<Waist<T>, Error>
```

- **Inputs:**

- `length`: type `T`; unit L; meaning distance between the mirrors, in your length unit; limits Finite and above 0.
- `curvature_1`: type `T`; unit 1/L; meaning curvature of the first mirror, in 1 per your length unit; limits Finite.
- `curvature_2`: type `T`; unit 1/L; meaning curvature of the second mirror, in 1 per your length unit; limits Finite.
- `wavelength`: type `T`; unit L; meaning wavelength in the cavity, in the same length unit; limits Finite and above 0.

- **Result:**

  - Type: `Waist<T>`.
  - Unit: L.
  - Meaning: A waist: its radius and its distance from the first mirror.

  Fields: `Waist<T>` (see [`waist_from_beam`](#waist_from_beam)).

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the cavity is not stable and has no steady beam. Change the mirror curvatures or the length, until the cavity is stable (`0 < g1 g2 < 1`).

- **Example:**

```rust
use ricemath_paraxial::cavity_waist;
let waist = cavity_waist(0.3_f64, 0.5, 0.5, 633e-9)?;
println!("{waist:?}");
```

It prints:

```text
Waist { radius: 0.0003257936876931878, position: 0.15 }
```

- **Method:** The waist comes from the g numbers of the two mirrors.
- **Note:** Fundamental mode; position from mirror 1 toward mirror 2.

### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:**

```rust
pub fn mirror_spot_radii<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
    wavelength: T,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `length`: type `T`; unit L; meaning distance between the mirrors, in your length unit; limits Finite and above 0.
- `curvature_1`: type `T`; unit 1/L; meaning curvature of the first mirror, in 1 per your length unit; limits Finite.
- `curvature_2`: type `T`; unit 1/L; meaning curvature of the second mirror, in 1 per your length unit; limits Finite.
- `wavelength`: type `T`; unit L; meaning wavelength in the cavity, in the same length unit; limits Finite and above 0.

- **Result:**

  - Type: `(T, T)`.
  - Unit: none.
  - Meaning: Two radii: on the first mirror and on the second mirror.

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the cavity is not stable. Change the mirror curvatures or the length, until the cavity is stable (`0 < g1 g2 < 1`).

- **Example:**

```rust
use ricemath_paraxial::mirror_spot_radii;
let (w1, w2) = mirror_spot_radii(0.3_f64, 0.5, 0.5, 633e-9)?;
println!("{w1} {w2}");
```

It prints:

```text
0.0003387441463592798 0.0003387441463592798
```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.
- **Note:** Tuple ordered mirror 1, mirror 2.

### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:**

```rust
pub fn gouy_phase_one_pass<T: Float>(
    length: T,
    curvature_1: T,
    curvature_2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `length`: type `T`; unit L; meaning distance between the mirrors, in your length unit; limits Finite and above 0.
- `curvature_1`: type `T`; unit 1/L; meaning curvature of the first mirror, in 1 per your length unit; limits Finite.
- `curvature_2`: type `T`; unit 1/L; meaning curvature of the second mirror, in 1 per your length unit; limits Finite.

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The phase, in radians.

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the cavity is not stable. Change the mirror curvatures or the length, until the cavity is stable (`0 < g1 g2 < 1`).

- **Example:**

```rust
use ricemath_paraxial::gouy_phase_one_pass;
let phase = gouy_phase_one_pass(0.3_f64, 0.5, 0.5)?;
println!("{phase}");
```

It prints:

```text
0.5548110329800715
```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.
- **Note:** Stable two-mirror cavity only.

### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:**

```rust
pub fn round_trip_stability<T: Float>(
    m: RayMatrix<T>,
) -> Result<T, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of one full round trip; limits All elements are finite.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: A number. The cavity is stable when its size is below 1.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element of `m` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::cavity::round_trip_stability;
use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
let m = system_matrix(&[
    propagation(0.3_f64)?,
    curved_mirror(0.5)?,
    propagation(0.3)?,
    curved_mirror(0.5)?,
])?;
let s = round_trip_stability(m)?;
println!("{s}");
```

It prints:

```text
0.44499999999999995
```

- **Method:** Half of the sum of A and D of the round trip matrix.
- **Import:** `use ricemath_paraxial::cavity::round_trip_stability;` (the crate root does not re-export this function).

### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:**

```rust
pub fn round_trip_q<T: Float>(
    m: RayMatrix<T>,
) -> Result<Complex<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of one full round trip; limits All elements are finite.

- **Result:**

  - Type: `Complex<T>`.
  - Unit: L.
  - Meaning: The q parameter of the repeating beam, a complex number.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)), `Complex<T>` (see [`transform_q`](#transform_q)).

- **Errors:**

- `Error::InvalidInput`: an element of `m` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the cavity is not stable. Change the mirror curvatures or the length, until the cavity is stable (`0 < g1 g2 < 1`).

- **Example:**

```rust
use ricemath_paraxial::cavity::round_trip_q;
use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
let m = system_matrix(&[
    propagation(0.3_f64)?,
    curved_mirror(0.5)?,
    propagation(0.3)?,
    curved_mirror(0.5)?,
])?;
let q = round_trip_q(m)?;
println!("{q:?}");
```

It prints:

```text
Complex { re: -0.14999999999999997, im: 0.5267826876426369 }
```

- **Method:** The q law is set equal to q, and the result is solved for q.
- **Import:** `use ricemath_paraxial::cavity::round_trip_q;` (the crate root does not re-export this function).

### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:**

```rust
pub fn round_trip_gouy<T: Float>(m: RayMatrix<T>) -> Result<T, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the matrix of one full round trip; limits All elements are finite.

- **Result:**

  - Type: `T`.
  - Unit: rad.
  - Meaning: The phase, in radians.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an element of `m` is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the cavity is not stable. Change the mirror curvatures or the length, until the cavity is stable (`0 < g1 g2 < 1`).

- **Example:**

```rust
use ricemath_paraxial::cavity::round_trip_gouy;
use ricemath_paraxial::{curved_mirror, propagation, system_matrix};
let m = system_matrix(&[
    propagation(0.3_f64)?,
    curved_mirror(0.5)?,
    propagation(0.3)?,
    curved_mirror(0.5)?,
])?;
let phase = round_trip_gouy(m)?;
println!("{phase}");
```

It prints:

```text
1.109622065960143
```

- **Method:** The arc cosine of half of the sum of A and D.
- **Import:** `use ricemath_paraxial::cavity::round_trip_gouy;` (the crate root does not re-export this function).

### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:**

```rust
pub fn thick_lens_matrix<T: Float>(
    curvature_1: T,
    curvature_2: T,
    thickness: T,
    lens_index: T,
    medium_index: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `curvature_1`: type `T`; unit 1/L; meaning curvature of the first face, in 1 per your length unit; limits Finite.
- `curvature_2`: type `T`; unit 1/L; meaning curvature of the second face, in 1 per your length unit; limits Finite.
- `thickness`: type `T`; unit L; meaning thickness on the axis, in your length unit; limits Finite.
- `lens_index`: type `T`; unit none; meaning index of the glass, above 0; limits no limit besides the type
- `medium_index`: type `T`; unit none; meaning index around the lens, above 0; limits no limit besides the type

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an input is not valid; or an element of. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is too large. Use smaller inputs, or use `f64`.

- **Example:**

```rust
use ricemath_paraxial::thick_lens_matrix;
let m = thick_lens_matrix(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 0.9998333333333334, b: 0.006666666666666667, c: -0.04999583333333334, d: 0.9998333333333334 }
```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.
- **Note:** Vertex-to-vertex matrix; same medium on both sides.

### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:**

```rust
pub fn thick_lens_focal_length<T: Float>(
    curvature_1: T,
    curvature_2: T,
    thickness: T,
    lens_index: T,
    medium_index: T,
) -> Result<T, Error>
```

- **Inputs:**

- `curvature_1`: type `T`; unit 1/L; meaning curvature of the first face, in 1 per your length unit; limits Finite.
- `curvature_2`: type `T`; unit 1/L; meaning curvature of the second face, in 1 per your length unit; limits Finite.
- `thickness`: type `T`; unit L; meaning thickness on the axis, in your length unit; limits Finite.
- `lens_index`: type `T`; unit none; meaning index of the glass, above 0; limits no limit besides the type
- `medium_index`: type `T`; unit none; meaning index around the lens, above 0; limits no limit besides the type

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The focal length, in your length unit.

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the lens has no power (it is afocal) so the focal length is infinite. Use a system with power. An afocal system has no finite focal points.

- **Example:**

```rust
use ricemath_paraxial::thick_lens_focal_length;
let f = thick_lens_focal_length(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
println!("{f}");
```

It prints:

```text
20.00166680556713
```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.
- **Note:** Thick lensmaker relation.

### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:**

```rust
pub fn thin_lens_image<T: Float>(
    focal_length: T,
    object_distance: T,
) -> Result<Image<T>, Error>
```

- **Inputs:**

- `focal_length`: type `T`; unit L; meaning focal length, in your length unit; limits Finite and not 0.
- `object_distance`: type `T`; unit L; meaning distance from the object to the lens, in the same unit; limits Finite.

- **Result:**

  - Type: `Image<T>`.
  - Unit: none.
  - Meaning: An image: its distance behind the lens and its magnification.

  `Image<T>` has these public fields:

  - `distance`: type `T`; unit L; meaning The image distance `s'` behind the lens (negative for a virtual image).
  - `magnification`: type `T`; unit none; meaning The transverse magnification `m = -s'/s`.

- **Errors:**

- `Error::InvalidInput`: an input is not finite, `focal_length` is 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the object is in the focal plane so; or the image is at infinity. Move the object out of the focal plane.

- **Example:**

```rust
use ricemath_paraxial::thin_lens_image;
// A lens of focal length 0.1 m and an object 0.2 m in front of it.
let image = thin_lens_image(0.1_f64, 0.2)?;
println!("{image:?}");
```

It prints:

```text
Image { distance: 0.2, magnification: -1.0 }
```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.
- **Note:** Image distance negative for a virtual image.

### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:**

```rust
pub fn abbe_number<T: Float>(
    index_d: T,
    index_f: T,
    index_c: T,
) -> Result<T, Error>
```

- **Inputs:**

- `index_d`: type `T`; unit none; meaning index at the yellow d line; limits Finite and above 0.
- `index_f`: type `T`; unit none; meaning index at the blue F line; limits Finite and above 0.
- `index_c`: type `T`; unit none; meaning index at the red C line; limits Finite and above 0, and not equal to `index_f`.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: The Abbe number. A high number means little colour spread.

- **Errors:**

- `Error::InvalidInput`: an index is not valid, `index_f` equals `index_c`. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::lens::abbe_number;
let v = abbe_number(1.5168_f64, 1.5224, 1.5143)?;
println!("{v}");
```

It prints:

```text
63.80246913580249
```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.
- **Import:** `use ricemath_paraxial::lens::abbe_number;` (the crate root does not re-export this function).

### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:**

```rust
pub fn partial_dispersion<T: Float>(
    index_short: T,
    index_long: T,
    index_f: T,
    index_c: T,
) -> Result<T, Error>
```

- **Inputs:**

- `index_short`: type `T`; unit none; meaning index at the shorter wavelength; limits Finite and above 0.
- `index_long`: type `T`; unit none; meaning index at the longer wavelength; limits Finite and above 0.
- `index_f`: type `T`; unit none; meaning index at the F line; limits Finite and above 0.
- `index_c`: type `T`; unit none; meaning index at the C line; limits Finite and above 0, and not equal to `index_f`.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: The partial dispersion, a number without a unit.

- **Errors:**

- `Error::InvalidInput`: an index is not valid, `index_f` equals `index_c`. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::lens::partial_dispersion;
let p = partial_dispersion(1.5308_f64, 1.5224, 1.5224, 1.5143)?;
println!("{p}");
```

It prints:

```text
1.037037037037033
```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.
- **Import:** `use ricemath_paraxial::lens::partial_dispersion;` (the crate root does not re-export this function).

### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:**

```rust
pub fn axial_colour<T: Float>(
    focal_length: T,
    abbe: T,
) -> Result<T, Error>
```

- **Inputs:**

- `focal_length`: type `T`; unit L; meaning focal length, in your length unit; limits Finite and not 0.
- `abbe`: type `T`; unit none; meaning Abbe number of the glass; limits Finite and not 0.

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The focus shift, in your length unit.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::lens::axial_colour;
let shift = axial_colour(0.1_f64, 64.0)?;
println!("{shift}");
```

It prints:

```text
0.0015625
```

- **Method:** The focal length divided by the Abbe number.
- **Import:** `use ricemath_paraxial::lens::axial_colour;` (the crate root does not re-export this function).

### `achromat_powers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:**

```rust
pub fn achromat_powers<T: Float>(
    power: T,
    abbe_1: T,
    abbe_2: T,
) -> Result<(T, T), Error>
```

- **Inputs:**

- `power`: type `T`; unit 1/L; meaning the wanted power of the pair, in 1 per your length unit; limits Finite and not 0.
- `abbe_1`: type `T`; unit none; meaning Abbe number of the first glass; limits Finite and not 0.
- `abbe_2`: type `T`; unit none; meaning Abbe number of the second glass; limits Finite, not 0 and not equal to `abbe_1`.

- **Result:**

  - Type: `(T, T)`.
  - Unit: none.
  - Meaning: Two powers: one for each lens.

- **Errors:**

- `Error::InvalidInput`: an input is not finite or is 0, the two Abbe numbers are equal. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::lens::achromat_powers;
let (p1, p2) = achromat_powers(10.0_f64, 64.0, 36.0)?;
println!("{p1} {p2}");
```

It prints:

```text
22.857142857142858 -12.857142857142858
```

- **Method:** The two powers add up to the total power, and their colour effects cancel.
- **Import:** `use ricemath_paraxial::lens::achromat_powers;` (the crate root does not re-export this function).

### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:**

```rust
pub fn secondary_spectrum<T: Float>(
    focal_length: T,
    partial_1: T,
    abbe_1: T,
    partial_2: T,
    abbe_2: T,
) -> Result<T, Error>
```

- **Inputs:**

- `focal_length`: type `T`; unit L; meaning focal length of the pair, in your length unit; limits Finite and not 0.
- `partial_1`: type `T`; unit none; meaning partial dispersion of the first glass; limits Finite.
- `abbe_1`: type `T`; unit none; meaning Abbe number of the first glass; limits Finite and not 0.
- `partial_2`: type `T`; unit none; meaning partial dispersion of the second glass; limits Finite.
- `abbe_2`: type `T`; unit none; meaning Abbe number of the second glass; limits Finite, not 0 and not equal to `abbe_1`.

- **Result:**

  - Type: `T`.
  - Unit: L.
  - Meaning: The focus shift that stays, in your length unit.

- **Errors:**

- `Error::InvalidInput`: an input is not valid, the two Abbe numbers are equal. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::lens::secondary_spectrum;
let shift = secondary_spectrum(0.1_f64, 0.54, 64.0, 0.57, 36.0)?;
println!("{shift}");
```

It prints:

```text
-0.00010714285714285685
```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.
- **Import:** `use ricemath_paraxial::lens::secondary_spectrum;` (the crate root does not re-export this function).

### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:**

```rust
pub fn cardinal_points<T: Float>(
    m: RayMatrix<T>,
    index_in: T,
    index_out: T,
) -> Result<CardinalPoints<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the system matrix; limits All elements are finite.
- `index_in`: type `T`; unit none; meaning index in front of the system; limits Finite and above 0.
- `index_out`: type `T`; unit none; meaning index behind the system; limits Finite and above 0.

- **Result:**

  - Type: `CardinalPoints<T>`.
  - Unit: power: 1/L; points: L.
  - Meaning: The power and the places of the focal, principal and nodal points.

  `CardinalPoints<T>` has these public fields:

  - `power`: type `T`; unit 1/L; meaning The power `P` (1 per length): the front focal length is `n1 / P`, the back focal length `n2 / P`.
  - `front_focal_point`: type `T`; unit L; meaning The front focal point `F`.
  - `back_focal_point`: type `T`; unit L; meaning The back focal point `F'`.
  - `front_principal_point`: type `T`; unit L; meaning The front principal point `H`.
  - `back_principal_point`: type `T`; unit L; meaning The back principal point `H'`.
  - `front_nodal_point`: type `T`; unit L; meaning The front nodal point `N`.
  - `back_nodal_point`: type `T`; unit L; meaning The back nodal point `N'`.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the system has no power (an afocal system has no finite points). Use a system with power. An afocal system has no finite focal points.

- **Example:**

```rust
use ricemath_paraxial::{cardinal_points, thick_lens_matrix};
let m = thick_lens_matrix(0.05_f64, -0.05, 0.01, 1.5, 1.0)?;
let points = cardinal_points(m, 1.0, 1.0)?;
println!("{points:?}");
```

It prints:

```text
CardinalPoints { power: 0.04999583333333334, front_focal_point: -19.998333194432867, back_focal_point: 19.998333194432867, front_principal_point: 0.003333611134260821, back_principal_point: -0.003333611134260821, front_nodal_point: 0.003333611134260821, back_nodal_point: -0.003333611134260821 }
```

- **Method:** The points are read from the elements of the matrix and the two indices.
- **Note:** Front points from input plane, back points from output plane.

### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:**

```rust
pub fn system_image<T: Float>(
    m: RayMatrix<T>,
    object_distance: T,
) -> Result<Image<T>, Error>
```

- **Inputs:**

- `m`: type `RayMatrix<T>`; unit A, D: none; B: L; C: 1/L; meaning the system matrix, from the object plane to the image plane; limits All elements are finite.
- `object_distance`: type `T`; unit L; meaning distance from the front of the system to the object, in your length unit; limits Finite.

- **Result:**

  - Type: `Image<T>`.
  - Unit: none.
  - Meaning: An image: its distance and its magnification.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)), `Image<T>` (see [`thin_lens_image`](#thin_lens_image)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the image is at infinity. Change the set-up so that the image is not at infinity.

- **Example:**

```rust
use ricemath_paraxial::cardinal::system_image;
use ricemath_paraxial::thin_lens;
let m = thin_lens(0.1_f64)?;
let image = system_image(m, 0.2)?;
println!("{image:?}");
```

It prints:

```text
Image { distance: 0.2, magnification: -1.0 }
```

- **Method:** The image is where the ray height after the system is 0 for any start slope.
- **Import:** `use ricemath_paraxial::cardinal::system_image;` (the crate root does not re-export this function).

### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:**

```rust
pub fn matrix_from_cardinal<T: Float>(
    power: T,
    front_principal_point: T,
    back_principal_point: T,
    index_in: T,
    index_out: T,
) -> Result<RayMatrix<T>, Error>
```

- **Inputs:**

- `power`: type `T`; unit 1/L; meaning the power of the system, in 1 per your length unit; limits Finite and not 0.
- `front_principal_point`: type `T`; unit L; meaning place of the front principal point, in your length unit; limits Finite.
- `back_principal_point`: type `T`; unit L; meaning place of the back principal point, in the same unit; limits Finite.
- `index_in`: type `T`; unit none; meaning index in front; limits Finite and above 0.
- `index_out`: type `T`; unit none; meaning index behind; limits Finite and above 0.

- **Result:**

  - Type: `RayMatrix<T>`.
  - Unit: A, D: none; B: L; C: 1/L.
  - Meaning: A ray matrix.

  Fields: `RayMatrix<T>` (see [`propagation`](#propagation)).

- **Errors:**

- `Error::InvalidInput`: an input is not valid, the power is 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::cardinal::matrix_from_cardinal;
let m = matrix_from_cardinal(10.0_f64, 0.0, 0.0, 1.0, 1.0)?;
println!("{m:?}");
```

It prints:

```text
RayMatrix { a: 1.0, b: -0.0, c: -10.0, d: 1.0 }
```

- **Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.
- **Import:** `use ricemath_paraxial::cardinal::matrix_from_cardinal;` (the crate root does not re-export this function).

### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:**

```rust
pub fn surface_seidel<T: Float>(
    curvature: T,
    index_before: T,
    index_after: T,
    marginal: Ray<T>,
    chief: Ray<T>,
) -> Result<SeidelSums<T>, Error>
```

- **Inputs:**

- `curvature`: type `T`; unit 1/L; meaning curvature of the surface, in 1 per your length unit; limits Finite.
- `index_before`: type `T`; unit none; meaning index before the surface, above 0; limits no limit besides the type
- `index_after`: type `T`; unit none; meaning index after the surface, above 0; limits no limit besides the type
- `marginal`: type `Ray<T>`; unit height: L; slope: rad; meaning the marginal ray (a ray from the axis point at the edge of the opening), as height and slope; limits Finite.
- `chief`: type `Ray<T>`; unit height: L; slope: rad; meaning the chief ray (a ray through the centre of the opening), as height and slope; limits Finite.

- **Result:**

  - Type: `SeidelSums<T>`.
  - Unit: L.
  - Meaning: The five Seidel sums for the surface.

  `SeidelSums<T>` has these public fields:

  - `spherical`: type `T`; unit L; meaning `S_I`, spherical aberration.
  - `coma`: type `T`; unit L; meaning `S_II`, coma.
  - `astigmatism`: type `T`; unit L; meaning `S_III`, astigmatism.
  - `petzval`: type `T`; unit L; meaning `S_IV`, the Petzval curvature of field.
  - `distortion`: type `T`; unit L; meaning `S_V`, distortion.

  Fields: `Ray<T>` (see [`trace_ray`](#trace_ray)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite, an index is not above 0. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a sum is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::{Ray, surface_seidel};
let marginal = Ray::new(0.01_f64, 0.0);
let chief = Ray::new(0.005, -0.02);
let sums = surface_seidel(0.05, 1.0, 1.5, marginal, chief)?;
println!("{sums:?}");
```

It prints:

```text
SeidelSums { spherical: 2.777777777777778e-13, coma: -1.0972222222222222e-11, astigmatism: 4.3340277777777784e-10, petzval: 6.666666666666666e-10, distortion: -4.345274305555556e-8 }
```

- **Method:** The third-order formulas of Seidel for a spherical surface.
- **Note:** One spherical refracting surface; sums depend on ray normalization.

### `system_seidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:**

```rust
pub fn system_seidel<T: Float>(
    curvatures: &[T],
    indices: &[T],
    gaps: &[T],
    marginal: Ray<T>,
    chief: Ray<T>,
) -> Result<SeidelSums<T>, Error>
```

- **Inputs:**

- `curvatures`: type `&[T]`; unit 1/L; meaning a list with the curvature of each surface, in 1 per your length unit; limits Finite.
- `indices`: type `&[T]`; unit none; meaning refractive indices: the index before surface 1, then the index after each surface (s + 1 values for s surfaces); limits Above 0.
- `gaps`: type `&[T]`; unit L; meaning distance from each surface to the next one, in your length unit (s − 1 values); limits Finite.
- `marginal`: type `Ray<T>`; unit height: L; slope: rad; meaning the marginal ray at the first surface; limits no limit besides the type
- `chief`: type `Ray<T>`; unit height: L; slope: rad; meaning the chief ray at the first surface; limits no limit besides the type

- **Result:**

  - Type: `SeidelSums<T>`.
  - Unit: L.
  - Meaning: The five Seidel sums for the whole system.

  Fields: `Ray<T>` (see [`trace_ray`](#trace_ray)), `SeidelSums<T>` (see [`surface_seidel`](#surface_seidel)).

- **Errors:**

- `Error::InvalidInput`: the lists have lengths that do not fit, an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a sum is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::Ray;
use ricemath_paraxial::seidel::system_seidel;
let marginal = Ray::new(0.01_f64, 0.0);
let chief = Ray::new(0.005, -0.02);
let sums = system_seidel(
    &[0.05, -0.05],
    &[1.0, 1.5, 1.0],
    &[0.01],
    marginal,
    chief,
)?;
println!("{sums:?}");
```

It prints:

```text
SeidelSums { spherical: 4.164630026007668e-12, coma: 6.867909383024926e-11, astigmatism: 2.0656572973006057e-9, petzval: 1.333333333333333e-9, distortion: 3.6578971969245945e-9 }
```

- **Method:** The rays are traced surface by surface, and the sums of all surfaces are added.
- **Import:** `use ricemath_paraxial::seidel::system_seidel;` (the crate root does not re-export this function).

### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:**

```rust
pub fn stop_shift_seidel<T: Float>(
    sums: SeidelSums<T>,
    e: T,
) -> Result<SeidelSums<T>, Error>
```

- **Inputs:**

- `sums`: type `SeidelSums<T>`; unit L; meaning the five Seidel sums for the first stop place; limits Finite.
- `e`: type `T`; unit none; meaning the stop shift, a number without a unit; limits Finite.

- **Result:**

  - Type: `SeidelSums<T>`.
  - Unit: L.
  - Meaning: The five Seidel sums for the new stop place.

  Fields: `SeidelSums<T>` (see [`surface_seidel`](#surface_seidel)).

- **Errors:**

- `Error::InvalidInput`: an input is not finite. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::seidel::stop_shift_seidel;
use ricemath_paraxial::{Ray, surface_seidel};
let marginal = Ray::new(0.01_f64, 0.0);
let chief = Ray::new(0.005, -0.02);
let sums = surface_seidel(0.05, 1.0, 1.5, marginal, chief)?;
let shifted = stop_shift_seidel(sums, 0.2)?;
println!("{shifted:?}");
```

It prints:

```text
SeidelSums { spherical: 2.777777777777778e-13, coma: -1.0916666666666666e-11, astigmatism: 4.29025e-10, petzval: 6.666666666666666e-10, distortion: -4.3060682500000004e-8 }
```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.
- **Import:** `use ricemath_paraxial::seidel::stop_shift_seidel;` (the crate root does not re-export this function).

### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:**

```rust
pub fn thin_lens_seidel<T: Float>(
    power: T,
    lens_index: T,
    shape: T,
    position: T,
    height: T,
    lagrange: T,
) -> Result<SeidelSums<T>, Error>
```

- **Inputs:**

- `power`: type `T`; unit 1/L; meaning power of the lens, in 1 per your length unit; limits Finite and not 0.
- `lens_index`: type `T`; unit none; meaning index of the glass; limits Finite and above 1.
- `shape`: type `T`; unit none; meaning the shape factor of the lens; limits Finite.
- `position`: type `T`; unit none; meaning the object position factor; limits Finite.
- `height`: type `T`; unit L; meaning marginal ray height at the lens, in your length unit; limits Finite.
- `lagrange`: type `T`; unit none; meaning the Lagrange invariant of the system; limits Finite.

- **Result:**

  - Type: `SeidelSums<T>`.
  - Unit: L.
  - Meaning: The five Seidel sums for the lens.

  Fields: `SeidelSums<T>` (see [`surface_seidel`](#surface_seidel)).

- **Errors:**

- `Error::InvalidInput`: an input is not valid. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: a sum is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::seidel::thin_lens_seidel;
let sums = thin_lens_seidel(10.0_f64, 1.5, 0.5, 0.2, 0.01, 0.001)?;
println!("{sums:?}");
```

It prints:

```text
SeidelSums { spherical: 3.21e-5, coma: 1.1000000000000001e-5, astigmatism: 9.999999999999999e-6, petzval: 6.666666666666666e-6, distortion: 0.0 }
```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.
- **Import:** `use ricemath_paraxial::seidel::thin_lens_seidel;` (the crate root does not re-export this function).

### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:**

```rust
pub fn best_form_shape<T: Float>(
    lens_index: T,
    position: T,
) -> Result<T, Error>
```

- **Inputs:**

- `lens_index`: type `T`; unit none; meaning index of the glass; limits Finite and above 1.
- `position`: type `T`; unit none; meaning the object position factor; limits Finite.

- **Result:**

  - Type: `T`.
  - Unit: none.
  - Meaning: The shape factor of the best lens.

- **Errors:**

- `Error::InvalidInput`: an input is not finite, `lens_index` is not above 1. The error names the input. Give a value inside the limits of the Inputs table.
- `Error::NoValue`: the result is not finite. Change the inputs so that the result is finite.

- **Example:**

```rust
use ricemath_paraxial::seidel::best_form_shape;
let shape = best_form_shape(1.5_f64, 0.5)?;
println!("{shape}");
```

It prints:

```text
-0.35714285714285715
```

- **Method:** The shape that sets the spherical sum to its smallest value. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->
- **Import:** `use ricemath_paraxial::seidel::best_form_shape;` (the crate root does not re-export this function).

### hermite_gauss_amplitude_u

**In plain words:** Gives the Hermite-Gauss field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`hermite_gauss_amplitude`](#hermite_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `hermite_gauss_amplitude`.

### hermite_gauss_intensity_u

**In plain words:** Gives the Hermite-Gauss intensity and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`hermite_gauss_intensity`](#hermite_gauss_intensity) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** One uncertain intensity.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `hermite_gauss_intensity`.

### laguerre_gauss_amplitude_u

**In plain words:** Gives the Laguerre-Gauss field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `laguerre_gauss_amplitude`.

### laguerre_gauss_intensity_u

**In plain words:** Gives the Laguerre-Gauss intensity and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`laguerre_gauss_intensity`](#laguerre_gauss_intensity) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`.

**Result:** One uncertain intensity.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `laguerre_gauss_intensity`.

### elliptical_gauss_amplitude_u

**In plain words:** Gives the elliptical Gaussian field and its standard deviation for independent measured inputs.

**More detail:** The value has exactly the bits of the plain result. Each output has its own standard deviation and an optional warning. Separate real and imaginary standard deviations do not describe their correlation.

**How it fits:** Use [`elliptical_gauss_amplitude`](#elliptical_gauss_amplitude) for plain inputs. The Rust API documentation includes a measured-input example.

**Inputs:** Measured arrays `position = [x, y, z]`, `waists = [waist_x, waist_y]`, `waist_places = [z0_x, z0_y]`, then measured `wavelength` and `index`.

**Result:** Two uncertain values `[re, im]`.

**It fails when:** The plain call refuses an input or a varied output has no single finite slope. Constructing a measured input refuses a negative or nonfinite standard deviation.

**Method:** Checked central differences give the partial derivatives. Independent contributions add in quadrature. An input within two standard deviations of its domain boundary can produce a `NearLimit` warning.

**Availability:** Rust only. The C form and language bindings come with their own tasks.

**Sources:** Same method and sources as `elliptical_gauss_amplitude`.

## Errors

All functions return the non-exhaustive [`Error`](https://github.com/ricemath/ricemath-paraxial/blob/main/src/error.rs) type when they fail. It has two variants:

| Variant | Fields | Meaning |
|---|---|---|
| `Error::InvalidInput { name, reason }` | `name`: the argument name, as in the signature (`&'static str`). `reason`: what is wrong (`&'static str`). | An input is not valid. The error names the first invalid argument in signature order. |
| `Error::NoValue { reason }` | `reason`: why there is no value (`&'static str`). | The inputs are valid, but the result has no finite value. |

- All numeric inputs must be finite. Radii, wavelengths, Rayleigh ranges, indices and cavity lengths must be positive.
- Focal lengths must be nonzero. Lens thickness must be nonnegative.
- `transform_q` requires a finite q with a positive imaginary part. Structured inputs use their argument name in errors.
- `Error::NoValue` examples: an afocal focal length or afocal cardinal points, an object in the focal plane, an unstable cavity, a zero q-law denominator, a nonpositive output Im q in `waist_after_system`, or a nonfinite computed result. The [specifications](https://github.com/ricemath/ricemath-paraxial/blob/main/spec/) give the rules of each function.
- A cavity is stable for `0 < g1 g2 < 1`. Other boundary cases return `NoValue`, except the symmetric confocal limit at exactly `g1 = g2 = 0`.
- `Error` implements `Display`. The quick start shows the message of an `InvalidInput` error.

## Number types

- Each function `name` takes `f64`; `name_f32` takes `f32` and rounds the result once; `name_u` takes measured numbers; and `name_ratio` takes integers and exact ratios. A ratio result is exact when its rational value fits in the shared `Fraction` type; otherwise the call returns an error. An integer that `f64` cannot hold exactly is also an error, not a rounded input.
- For example, `propagation(0.5_f64)` returns a matrix with `b = 0.5`; `propagation_f32(0.5_f32)` returns `b = 0.5_f32`; `thin_lens_u(Measured::new(0.5, 0.01)?)` returns a matrix entry `c = -2 ± 0.04`; and `g_parameter_ratio(3, (1, 6))` returns the exact fraction `1/2`.
- The full list of forms is in `docs/number-forms.tsv`.
- The crate allocates nothing. Transcendental operations use `libm` through `Float`, with and without `std`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) has an entry for each function that has reference data. A function that is checked only by a property is not in it. For each entry the report gives the rows, the error rows and the largest error. The numbers in the next list are for the 25 functions of release 0.1.0: 1,335 `f64` cases (199 of them error cases) and 1,324 `f32` cases (204 error cases).

- Each successful result was compared with the same calculation in mpmath at 60 digits (mpmath is a Python maths library).
- A second, independent calculation checked the reference relations, some with higher precision.
- numpy (a Python maths library) in `float64` gave a third check for 938 `f64` cases and 934 `f32` cases. This check leaves out the cases where no reference value exists or where the reference value is too sensitive to its inputs.
- The Rust tests check identities and physical properties. The report does not count these checks.
- The allowed error is |y − o| ≤ 16 eps scale. Here y is the result of the crate and o is the reference value. eps is 2⁻⁵² for `f64` and 2⁻²³ for `f32`. Scale includes the sensitivity of the result to its inputs.
- The largest error found is 0.927 of the allowed error for `f64` and 0.770 for `f32`. These are results for the reference cases. They are not a guarantee of the relative error for all inputs.

## Sources

- The formulas are the textbook relations for ABCD matrices, Gaussian beams, the q law, two-mirror resonators, lenses, cardinal points and Seidel sums.
- The code is written new from the mathematics. No code of another optics library is copied.
- The books and the paper that name these relations are A. E. Siegman, *Lasers*; H. Kogelnik and T. Li, *Laser beams and resonators*; M. Born and E. Wolf, *Principles of Optics*; and W. T. Welford, *Aberrations of Optical Systems*. No source text was read for the formulas. The authors give them as references for the user.
- mpmath and numpy give reference values for the tests only. Neither is a dependency of the crate. The Rust crate has two dependencies: `libm` for elementary functions and `ricemath-core` for shared number and measured-value types.

The [bibliography](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/bibliography.md) names the source of each function.

[PROVENANCE.md](https://github.com/ricemath/ricemath-paraxial/blob/main/PROVENANCE.md) gives the details and the citation table with its "Read" column. The [NOTICE](https://github.com/ricemath/ricemath-paraxial/blob/main/NOTICE) file lists the third-party notices.

## Numbers with an uncertainty (optional)

The measured-value types (`Measured`, `Uncertain`, `Warning`, `WarningKind`, `Unavailable`, `Field`) are the shared types of `ricemath-core`, the same in each ricemath library; `ricemath_paraxial::uncertain` exports them again at the same paths, with `Fraction` for `Measured::from_fraction`.

If your inputs are measured, the same call can take a value and a standard deviation for each input. The value of the result has the same bits as the plain result.

| Plain | With uncertainty |
| --- | --- |
| `thin_lens(0.1_f64)?` | `thin_lens_u(Measured::new(0.1_f64, 0.001)?)?` |

The result holds the value, its standard deviation and an optional `near_limit` warning. Plain calls do not change. See [the guide](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md) has the full list for all languages.

### 0.1.2 (2026-12-14)

- The README has a plain-language description of the library and a section for each function.

### 0.1.1 (2026-12-08)

- The README explains the library for a new user, with a checked example.

### 0.1.0 (2026-12-08)

First release on crates.io. It has 25 functions in `f32` and `f64`:

- Ray matrices: `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `compose`, `system_matrix`, `trace_ray`, `determinant`.
- Gaussian beams: `rayleigh_range`, `beam_radius`, `wavefront_curvature`, `gouy_phase`, `divergence_half_angle`, `waist_from_beam`.
- Beams through systems: `transform_q`, `waist_after_system`.
- Cavities: `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`.
- Lenses: `thick_lens_matrix`, `thick_lens_focal_length`, `thin_lens_image`.
- Cardinal points: `cardinal_points`.
- Seidel aberrations: `surface_seidel`.
- Every function returns a value or a clear `Error`. The crate works without `std` and allocates nothing.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## rayleigh_range_batch
**In plain words:** Find the Rayleigh range for each beam in a list.

**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.
## divergence_half_angle_batch
**In plain words:** Find the far-field half-angle for each beam in a list.

**Availability:** Rust only. Equal-length slices return scalar values or errors; a length error leaves output unchanged.
## batch_kernel
**In plain words:** Get the name of the method that runs the batch functions.

**Availability:** Rust only. The current method is `scalar`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
