# ricemath-paraxial

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-09 03:34:12 UTC
Development cycle: 2
Commits ahead of main: 1
Commits to the 500 close: 499

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 111 | 0 | 0 | 0 |

Last 10 merged tasks:
- None recorded.

In work now:
- None.

Last cycle close: none recorded.
<!-- factory-progress:end -->

This crate calculates paraxial optics in Rust. It is for engineers and scientists who design lenses, laser beams and laser cavities.
It gives ABCD ray transfer matrices, Gaussian beams and the q law, two-mirror laser resonators, lensmaker relations, cardinal points and Seidel aberration sums.
It uses the first-order (small-angle) relations of the textbooks below, and the Seidel sums add third-order terms for one surface.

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

## Example

This example traces a parallel ray through a thin lens to its focal plane.
Run it in a function that returns `Result<(), ricemath_paraxial::Error>`.
The complete test is [`readme_block_1`](tests/doc_examples.rs).

```rust
use ricemath_paraxial::{Ray, propagation, system_matrix, thin_lens, trace_ray};
// Use metres throughout; the ray starts 2 mm above the axis.
let focal_length = 0.1_f64;
let lens = thin_lens(focal_length)?;
let space = propagation(focal_length)?;
// Elements appear in the order encountered by light.
let system = system_matrix(&[lens, space])?;
let image_ray = trace_ray(system, Ray::new(0.002, 0.0))?;
assert!(image_ray.height.abs() < 1e-18);
Ok(())
```

## What you can calculate

Use the [guide index and question-to-function map](docs/guide/index.md) to find a function.

- [Trace rays through ABCD matrices](docs/guide/trace-rays-through-abcd-matrices.md): propagation, lenses, mirrors and refracting surfaces.
- [Compute Gaussian beam radius and curvature](docs/guide/gaussian-beam-radius-and-curvature.md): Rayleigh range, Gouy phase, divergence and waist recovery.
- [Propagate a Gaussian beam through an optical system](docs/guide/gaussian-beam-through-optical-system.md): complex q parameter and output waist.
- [Compute two-mirror laser cavity modes](docs/guide/two-mirror-laser-cavity-modes.md): stability, waist, mirror spots and one-pass Gouy phase.
- [Compute lens images and cardinal points](docs/guide/lens-images-and-cardinal-points.md): thick lens matrices and focal lengths, thin lens images and system reference points.
- [Compute Seidel surface aberration sums](docs/guide/seidel-surface-aberration-sums.md): spherical aberration, coma, astigmatism, Petzval curvature and distortion.

## Function index

The crate root ([`src/lib.rs`](src/lib.rs)) re-exports all the functions below.
Each function returns `Result<value, Error>` and accepts `f32` or `f64` through the sealed `Float` trait.

Units: choose one length unit, written **L** below (for example metres). Use it for all lengths and wavelengths.
Curvature is inverse length, **1/L**. Refractive indices and magnifications have no dimension.
Angles are radians. Ray slope is `dy/dz`, a ratio equal to the paraxial angle.
In each ABCD matrix, A and D have no dimension, B has units L and C has units 1/L.
Beam radii are `1/e²` intensity radii. Wavelengths are vacuum wavelengths, except for the cavity rule below.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `propagation` | ABCD matrix | distance (L) | Free propagation; signed distance. |
| `thin_lens` | ABCD matrix | focal length (L) | Focal length must be nonzero. |
| `curved_mirror` | ABCD matrix | curvature (1/L) | Unfolded mirror; positive curvature is concave. |
| `curved_interface` | ABCD matrix | curvature (1/L), indices before/after | Zero curvature gives a flat interface. |
| `compose` | ABCD matrix | second matrix, first matrix | Returns second × first. |
| `system_matrix` | ABCD matrix | slice of matrices | Elements in light-travel order; empty slice gives identity. |
| `trace_ray` | height (L), slope (ratio) | matrix, ray height (L) and slope (ratio) | Slopes are in the medium, not reduced slopes. |
| `determinant` | determinant (dimensionless) | matrix | A physical system from n1 to n2 has determinant n1/n2. |
| `rayleigh_range` | Rayleigh range (L) | waist radius (L), wavelength (L), index | Gaussian beam relation π n w0²/λ0. |
| `beam_radius` | beam radius (L) | waist radius (L), Rayleigh range (L), z (L) | z is measured from the waist. |
| `wavefront_curvature` | wavefront curvature (1/L) | Rayleigh range (L), z (L) | Returns 1/R, zero at the waist. |
| `gouy_phase` | Gouy phase (rad) | Rayleigh range (L), z (L) | Signed phase atan(z/zR). |
| `divergence_half_angle` | far-field half-angle (rad) | waist radius (L), wavelength (L), index | Paraxial relation λ0/(π n w0). |
| `waist_from_beam` | waist radius and position (L) | beam radius (L), curvature (1/L), wavelength (L), index | Position relative to the supplied plane. |
| `transform_q` | complex q (L) | matrix, complex q (L) | q' = (A q + B)/(C q + D); Im q must be positive. |
| `waist_after_system` | waist radius and position (L) | matrix, waist (L), wavelength (L), input/output indices | Input and output positions refer to their respective planes. |
| `g_parameter` | g (dimensionless) | cavity length (L), mirror curvature (1/L) | g = 1 − L c; does not itself test cavity stability. |
| `cavity_waist` | waist radius and position (L) | length (L), two curvatures (1/L), wavelength (L) | Fundamental mode; position from mirror 1 toward mirror 2. |
| `mirror_spot_radii` | two spot radii (L) | length (L), two curvatures (1/L), wavelength (L) | Tuple ordered mirror 1, mirror 2. |
| `gouy_phase_one_pass` | one-pass Gouy phase (rad) | length (L), two curvatures (1/L) | Stable two-mirror cavity only. |
| `thick_lens_matrix` | ABCD matrix | two curvatures (1/L), thickness (L), lens/medium indices | Vertex-to-vertex matrix; same medium on both sides. |
| `thick_lens_focal_length` | effective focal length (L) | two curvatures (1/L), thickness (L), lens/medium indices | Thick lensmaker relation. |
| `thin_lens_image` | image distance (L), magnification (dimensionless) | focal length (L), object distance (L) | Image distance negative for a virtual image. |
| `cardinal_points` | power (1/L), focal/principal/nodal coordinates (L) | matrix, input/output indices | Front points from input plane, back points from output plane. |
| `surface_seidel` | five Seidel sums (L) | curvature (1/L), indices before/after, marginal/chief rays (L, ratio) | One spherical refracting surface; sums depend on ray normalization. |

## Errors and input rules

All functions return the non-exhaustive [`Error`](src/error.rs) type when they fail.
`Error::InvalidInput { name, reason }` names the first invalid argument in signature order.
All numeric inputs must be finite. Radii, wavelengths, Rayleigh ranges, indices and cavity lengths must be positive.
Focal lengths must be nonzero. Lens thickness must be nonnegative.
`transform_q` requires a finite q with a positive imaginary part. Structured inputs use their argument name in errors.

`Error::NoValue { reason }` means that valid inputs have no finite result. Examples: an afocal focal length or afocal cardinal points,
an object in the focal plane, an unstable cavity, a zero q-law denominator, a nonpositive output Im q in `waist_after_system`,
or a nonfinite computed result. The [specifications](spec/) give the rules of each function.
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

## Accuracy and validation

The [validation report](docs/validation-report.json) covers all 25 functions: 1,335 f64 rows (199 error rows) and 1,324 f32 rows (204 error rows).
Route O compares successful results with mpmath at 60 digits. Independent route S calculations check the oracle relations, some with higher precision.
Route X supplies numpy float64 checks for 938 f64 rows and 934 f32 rows. It excludes unavailable and ill-conditioned reference values.
Route P checks identities and physical properties in the Rust tests. The report does not count these checks.
The bound is |y − o| ≤ 16 eps scale, with eps = 2⁻⁵² for f64 and 2⁻²³ for f32. Scale includes input sensitivity as [PLAN.md C8](PLAN.md#design-points) defines it.
The largest reported fractions of that bound are 0.927 (f64) and 0.770 (f32). These are fixture results, not a uniform relative-error guarantee.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (import package `pyrmathparaxial`).
Status: partial. See [docs/python.md](docs/python.md).
The package `python/pyrmathparaxial/` calls the C library through standard-library ctypes.
The PyPI package is `pyrmathparaxial` (platform wheels with the C library inside); see [docs/python.md](docs/python.md) for setup, the API and a checked example.

### C

The repository of this crate also contains a binding over the C library for C: `capi/` exposes each function in f64 and f32 with the bits of the Rust result, also without `std`.
Only the C boundary uses `unsafe`. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for WebAssembly and JavaScript (Node 22 and browsers).
Status: complete, not yet published. See [docs/wasm.md](docs/wasm.md).
Install the JavaScript package with `npm install @ricemath/paraxial`. See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `paraxial`, standard library only, `float32` and `float64`).
Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (Math::RiceMath::Paraxial, through FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (64-bit Excel for Windows).
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (one C MEX gateway).
Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).
>
## Citations and licence

The [specifications](spec/) record these formula citations with `read: none` and `locator: missing`:

- A. E. Siegman, *Lasers*, and H. Kogelnik and T. Li, *Laser beams and resonators*: ABCD matrices, Gaussian beams, q law and resonators.
- M. Born and E. Wolf, *Principles of Optics*: lensmaker relations and cardinal points.
- W. T. Welford, *Aberrations of Optical Systems*: Seidel surface sums.

No source text was read for the formulas. The specs also record mpmath 1.4.1 (BSD-3-Clause),
`read: none`, locator “routes O and S of the generator; documentation only”.
The validation descriptions name numpy 2.5.5 for route X. Its licence is BSD-3-Clause.
See [PROVENANCE.md](PROVENANCE.md) for source use and [NOTICE](NOTICE) for third-party notices.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
