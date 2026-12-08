# pyrmathparaxial

`pyrmathparaxial` calculates paraxial optics in Python.
It is for engineers and scientists who design lenses, laser beams and laser cavities.
It uses the first-order (small-angle) ABCD matrix method and the q law for Gaussian beams.
The Seidel sums add third-order aberration terms.

## Install

```sh
pip install pyrmathparaxial
```

- Python: CPython 3.11 and later (`requires-python = ">=3.11"`).
- Wheels: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It uses only the Python standard library.

Read the [install guide](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-notes.md).

## Example

This example traces a parallel ray through a thin lens to the focal plane.
Then it calculates the Rayleigh range of a laser beam.
All lengths are in metres.

```python
import pyrmathparaxial as rp

# Give the elements in the order that light meets them.
system = rp.system_matrix([rp.thin_lens(0.1), rp.propagation(0.1)])
ray = rp.trace_ray(system, rp.Ray(height=0.002, slope=0.0))
print(f"height: {ray.height:.6f} m")
print(f"slope: {ray.slope:.4f} rad")

# Waist radius 1 mm, vacuum wavelength 633 nm, refractive index 1.
z_r = rp.rayleigh_range(1e-3, 633e-9, 1.0)
print(f"Rayleigh range: {z_r:.3f} m")

try:
    rp.thin_lens(0.0)
except rp.InvalidInputError as error:
    print(f"error: {error.kind_name} {error.name}")
```

The example prints this output:

```text
height: 0.000000 m
slope: -0.0200 rad
Rayleigh range: 4.963 m
error: invalid_input focal_length
```

## What you can calculate

Each function also has an `_f32` form, for example `thin_lens_f32`.

- Ray matrices: `propagation`, `thin_lens`, `curved_mirror`, `curved_interface`, `grin_medium`, `thick_lens_matrix`.
- Optical systems: `compose`, `system_matrix`, `determinant`, `matrix_from_cardinal`.
- Ray traces: `trace_ray` (paraxial), `real_refract` and `real_transfer` (exact).
- Gaussian beams: `rayleigh_range`, `beam_radius`, `wavefront_curvature`, `gouy_phase`, `divergence_half_angle`, `waist_from_beam`.
- Beams through systems: `transform_q`, `waist_after_system`, `mode_overlap`, `mode_matching_distances`.
- Two-mirror cavities: `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`.
- Round trips: `round_trip_stability`, `round_trip_q`, `round_trip_gouy`.
- Lenses and images: `thick_lens_focal_length`, `thin_lens_image`, `system_image`, `cardinal_points`.
- Seidel aberrations: `surface_seidel`, `stop_shift_seidel`, `thin_lens_seidel`, `best_form_shape`.
- Glass and colour: `abbe_number`, `partial_dispersion`, `axial_colour`, `secondary_spectrum`.

Use one length unit in all inputs. Give curvature in inverse length and angles in radians.
Give the vacuum wavelength, unless the convention of the function says a different thing.
Light travels along increasing z. Mirrors are unfolded. The beam parameter is q = z + i zR.
The [specifications](https://github.com/ricemath/ricemath-paraxial/tree/main/spec) give the input ranges and sign conventions.
The [Python document](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python.md) gives the full API.

## Errors and number types

Give numbers as Python `float` or `int`.
The unsuffixed functions calculate in f64.
The `_f32` functions round the inputs to f32 and calculate in f32.
Both forms return Python floats or the same immutable dataclass types.
The types are `RayMatrix`, `Ray`, `Complex`, `Waist`, `Image`, `CardinalPoints` and `SeidelSums`.

A failed calculation raises a subclass of `ParaxialError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the inputs have no finite result. It is also an `ArithmeticError`.
- `NullPointerError`: a necessary native pointer is null.
- `PanicError`: the C library caught a panic.
- `UnknownError`: the core had an unknown failure.

`ErrorKind` is an integer enum: `INVALID_INPUT=1`, `NO_VALUE=2`, `NULL_POINTER=3`, `PANIC=4`, `UNKNOWN_ERROR=5`.
Each `ParaxialError` has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
A wrong argument type or signature can raise a standard exception, for example `TypeError`.
`LibraryNotFoundError` means that the library did not load. It is an `OSError`, not a `ParaxialError`.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) covers 25 functions of the Rust core.
It has 1,335 f64 rows (199 error rows) and 1,324 f32 rows (204 error rows).
The tests compare successful results with mpmath at 60 digits.
numpy float64 gives a second check for 938 f64 rows and 934 f32 rows.
The bound is |y − o| ≤ 16 eps scale, where y is the result and o is the reference.
The value of eps is 2⁻⁵² for f64 and 2⁻²³ for f32. The scale includes input sensitivity.
The largest reported fractions of the bound are 0.927 (f64) and 0.770 (f32).
These are fixture results. They do not guarantee a uniform relative error.

## Rust core

The package calls the Rust crate [`ricemath-paraxial`](https://crates.io/crates/ricemath-paraxial).
Python does no optics arithmetic.

## Licence

`MIT OR Apache-2.0`
