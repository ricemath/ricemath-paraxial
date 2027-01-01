# pyrmathparaxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

`pyrmathparaxial` is the Python package of this library. You need no knowledge of Rust to use it.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

```sh
pip install pyrmathparaxial
```

- Python: CPython 3.11 and later.
- Platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- The package has no dependency. It uses only the Python standard library.
- The current release is 0.1.2 (2026-12-14) on PyPI.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows with CPython 3.11 and later | wheel (abi3) | on PyPI |
| Any other system with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | build from source |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheel for free-threaded Python | built by the workflow |

Then put this line at the top of your program:

```python
import pyrmathparaxial as rp
```

The [Python document](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python.md) has the build from source and the details of how the package loads its library.

## Quick start

This program traces a parallel ray through a thin lens to the focal plane.
Then it calculates the Rayleigh range of a laser beam (the distance over which the beam stays narrow).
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
```

The program prints this output:

```text
height: 0.000000 m
slope: -0.0200 rad
Rayleigh range: 4.963 m
```

This program shows an error. A lens with focal length 0 is not valid.

```python
import pyrmathparaxial as rp

try:
    rp.thin_lens(0.0)
except rp.InvalidInputError as error:
    print(f"error: {error.kind_name} {error.name}")
```

The program prints this output:

```text
error: invalid_input focal_length
```

### Uncertainty: the same calls with measured numbers

A measured number is an object with `nominal` and `std_dev` that supports `+`, `-` and `float *`.
You can take it from any uncertainty package; this library imports none.
Pass it to the function of the same name, in the same input order, in place of a float.
The next example shows the plain call and the measured call side by side.
The name `Measured` stands for the class of your uncertainty package.

```python
import pyrmathparaxial as rp

plain = rp.thin_lens(0.1)
measured = rp.thin_lens(Measured(0.1, 0.001))
print(plain.c == measured.c.nominal)
print(f"{measured.c.std_dev:.1f}")
```

The program prints `True`, then `0.1`.

Plain calls do not change: a call with plain numbers gives the same type and the same result bits as before.
The measured result has the same shape as the plain result, with `nominal` and `std_dev` in each field.
Use one measured object in two calls and the results stay linked, so their difference has the deviation of the combined derivative.
A failure raises the error class of this package with the input name. An input within two deviations of a limit gives the result and a `NearLimitWarning`.

## Functions

Use one length unit in all inputs. Give curvature in inverse length and angles in radians.
Give the vacuum wavelength, unless the convention of the function says a different thing.
Light travels along increasing z. Mirrors are unfolded. The beam parameter is q = z + i zR.
The [specifications](https://github.com/ricemath/ricemath-paraxial/tree/main/spec) give the input ranges and sign conventions.

Each function below also has an `_f32` form, for example `thin_lens_f32`. It rounds the inputs to f32 and calculates in f32.
Each example in this page imports the package as `rp`.

The Rust crate has seven more functions that this package does not have yet.
Not in this language: matrix_power, rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss, achromat_powers, system_seidel

| Group | Functions |
| --- | --- |
| Ray matrices | [`propagation`](#propagation), [`thin_lens`](#thin_lens), [`curved_mirror`](#curved_mirror), [`curved_interface`](#curved_interface), [`grin_medium`](#grin_medium), [`thick_lens_matrix`](#thick_lens_matrix), [`compose`](#compose), [`system_matrix`](#system_matrix), [`determinant`](#determinant), [`matrix_from_cardinal`](#matrix_from_cardinal) |
| Ray traces | [`trace_ray`](#trace_ray), [`real_refract`](#real_refract), [`real_transfer`](#real_transfer) |
| Gaussian beams | [`rayleigh_range`](#rayleigh_range), [`beam_radius`](#beam_radius), [`wavefront_curvature`](#wavefront_curvature), [`gouy_phase`](#gouy_phase), [`divergence_half_angle`](#divergence_half_angle), [`waist_from_beam`](#waist_from_beam) |
| Beams through systems | [`transform_q`](#transform_q), [`waist_after_system`](#waist_after_system), [`mode_overlap`](#mode_overlap), [`mode_matching_distances`](#mode_matching_distances) |
| Two-mirror cavities and round trips | [`g_parameter`](#g_parameter), [`cavity_waist`](#cavity_waist), [`mirror_spot_radii`](#mirror_spot_radii), [`gouy_phase_one_pass`](#gouy_phase_one_pass), [`round_trip_stability`](#round_trip_stability), [`round_trip_q`](#round_trip_q), [`round_trip_gouy`](#round_trip_gouy) |
| Lenses and images | [`thick_lens_focal_length`](#thick_lens_focal_length), [`thin_lens_image`](#thin_lens_image), [`system_image`](#system_image), [`cardinal_points`](#cardinal_points) |
| Seidel aberrations | [`surface_seidel`](#surface_seidel), [`stop_shift_seidel`](#stop_shift_seidel), [`thin_lens_seidel`](#thin_lens_seidel), [`best_form_shape`](#best_form_shape) |
| Glass and colour | [`abbe_number`](#abbe_number), [`partial_dispersion`](#partial_dispersion), [`axial_colour`](#axial_colour), [`secondary_spectrum`](#secondary_spectrum) |
| Transverse modes | [`hermite_gauss_amplitude`](#hermite_gauss_amplitude), [`hermite_gauss_intensity`](#hermite_gauss_intensity), [`laguerre_gauss_amplitude`](#laguerre_gauss_amplitude), [`laguerre_gauss_intensity`](#laguerre_gauss_intensity), [`elliptical_gauss_amplitude`](#elliptical_gauss_amplitude) |

### Ray matrices


#### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `rp.propagation(distance: float) -> RayMatrix`. The `_f32` form is `rp.propagation_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `distance` | `float` | your length unit | length of the gap | Any finite number. A negative number moves the ray backward |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix`: A ray matrix. A frozen dataclass. Fields:
    - `a` (`float`, unit: none): height factor of the height (A).
    - `b` (`float`, unit: length): height from the slope (B).
    - `c` (`float`, unit: 1 per length): slope from the height (C).
    - `d` (`float`, unit: none): slope factor of the slope (D).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `distance` is NaN (not a number) or infinite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.propagation(0.1))
  ```

  ```text
  RayMatrix(a=1.0, b=0.1, c=0.0, d=1.0)
  ```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.

#### `thin_lens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `rp.thin_lens(focal_length: float) -> RayMatrix`. The `_f32` form is `rp.thin_lens_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `focal_length` | `float` | your length unit | focal length | Any finite number except 0. A negative number is a diverging lens |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `focal_length` is 0 or NaN or infinite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.thin_lens(0.1))
  ```

  ```text
  RayMatrix(a=1.0, b=0.0, c=-10.0, d=1.0)
  ```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

#### `curved_mirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `rp.curved_mirror(curvature: float) -> RayMatrix`. The `_f32` form is `rp.curved_mirror_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature` | `float` | 1 per your length unit | one divided by the mirror radius | Any finite number. 0 is a flat mirror |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `curvature` is NaN or infinite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.curved_mirror(2.0))
  ```

  ```text
  RayMatrix(a=1.0, b=0.0, c=-4.0, d=1.0)
  ```

- **Method:** The slope changes by minus two times the curvature times the height.

#### `curved_interface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** `rp.curved_interface(curvature: float, index_before: float, index_after: float) -> RayMatrix`. The `_f32` form is `rp.curved_interface_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature` | `float` | 1 per your length unit | one divided by the radius | Any finite number. 0 is flat |
  | `index_before` | `float` | none | refractive index in front of the surface, above 0 | none |
  | `index_after` | `float` | none | refractive index behind the surface, above 0 | none |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `curvature` is not finite or an index is not finite or is not above 0. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.curved_interface(10.0, 1.0, 1.5))
  ```

  ```text
  RayMatrix(a=1.0, b=0.0, c=-3.3333333333333335, d=0.6666666666666666)
  ```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

#### `grin_medium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `rp.grin_medium(length: float, gradient: float) -> RayMatrix`. The `_f32` form is `rp.grin_medium_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `length` | `float` | your length unit | length of the rod | Finite |
  | `gradient` | `float` | 1 per your length unit | strength of the index change | Finite |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.grin_medium(0.1, 4.0))
  ```

  ```text
  RayMatrix(a=0.9210609940028851, b=0.09735458557716263, c=-1.557673369234602, d=0.9210609940028851)
  ```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

#### `thick_lens_matrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `rp.thick_lens_matrix(curvature_1: float, curvature_2: float, thickness: float, lens_index: float, medium_index: float) -> RayMatrix`. The `_f32` form is `rp.thick_lens_matrix_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature_1` | `float` | 1 per your length unit | curvature of the first face | Finite |
  | `curvature_2` | `float` | 1 per your length unit | curvature of the second face | Finite |
  | `thickness` | `float` | your length unit | thickness on the axis | Finite |
  | `lens_index` | `float` | none | index of the glass, above 0 | none |
  | `medium_index` | `float` | none | index around the lens, above 0 | none |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but an element of the result is too large. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.thick_lens_matrix(10.0, -10.0, 0.01, 1.5, 1.0))
  ```

  ```text
  RayMatrix(a=0.9666666666666667, b=0.006666666666666667, c=-9.833333333333334, d=0.9666666666666667)
  ```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.

#### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `rp.compose(second: RayMatrix, first: RayMatrix) -> RayMatrix`. The `_f32` form is `rp.compose_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `second` | `RayMatrix` | see the fields | the matrix of the part that light meets second | none |
  | `first` | `RayMatrix` | see the fields | the matrix of the part that light meets first | All elements are finite |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.compose(rp.thin_lens(0.1), rp.propagation(0.1)))
  ```

  ```text
  RayMatrix(a=1.0, b=0.1, c=-10.0, d=0.0)
  ```

- **Method:** The two matrices are multiplied, with `second` on the left.

#### `system_matrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `rp.system_matrix(elements: Sequence[RayMatrix]) -> RayMatrix`. The `_f32` form is `rp.system_matrix_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `elements` | `Sequence[RayMatrix]` | none | a list of matrices in the order that the light meets them | Each element is finite |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but a product is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.system_matrix([rp.propagation(0.1), rp.thin_lens(0.1)]))
  ```

  ```text
  RayMatrix(a=1.0, b=0.1, c=-10.0, d=0.0)
  ```

- **Method:** The matrices are multiplied in order, with the first part on the right.

#### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `rp.determinant(m: RayMatrix) -> float`. The `_f32` form is `rp.determinant_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | a matrix with finite elements | none |

- **Result:** `float`. One number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.determinant(rp.thin_lens(0.1)), 6))
  ```

  ```text
  1.0
  ```

- **Method:** The product of the two diagonal elements minus the product of the other two.

#### `matrix_from_cardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** `rp.matrix_from_cardinal(power: float, front_principal_point: float, back_principal_point: float, index_in: float, index_out: float) -> RayMatrix`. The `_f32` form is `rp.matrix_from_cardinal_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `power` | `float` | 1 per your length unit | the power of the system | Finite and not 0 |
  | `front_principal_point` | `float` | your length unit | place of the front principal point | Finite |
  | `back_principal_point` | `float` | the same unit | place of the back principal point | Finite |
  | `index_in` | `float` | none | index in front | Finite and above 0 |
  | `index_out` | `float` | none | index behind | Finite and above 0 |

- **Result:** `RayMatrix`. A ray matrix.
  - `RayMatrix` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid or the power is 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but a result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.matrix_from_cardinal(10.0, 0.0, 0.0, 1.0, 1.0))
  ```

  ```text
  RayMatrix(a=1.0, b=-0.0, c=-10.0, d=1.0)
  ```

- **Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### Ray traces


#### `trace_ray`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `rp.trace_ray(m: RayMatrix, ray: Ray) -> Ray`. The `_f32` form is `rp.trace_ray_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the system matrix, with finite elements | none |
  | `ray` | `Ray` | see the fields | the start height | Both are finite |

- **Result:** `Ray`. A ray with the new height and slope.
  - `Ray`: One ray. A frozen dataclass. Fields:
    - `height` (`float`, unit: length): distance of the ray from the optical axis.
    - `slope` (`float`, unit: radian): angle of the ray to the optical axis.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: the ray is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the matrix or the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.trace_ray(rp.thin_lens(0.1), rp.Ray(0.002, 0.0)))
  ```

  ```text
  Ray(height=0.002, slope=-0.02)
  ```

- **Method:** The matrix is multiplied by the height and slope of the ray.

#### `real_refract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `rp.real_refract(curvature: float, index_before: float, index_after: float, ray: Ray) -> Ray`. The `_f32` form is `rp.real_refract_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature` | `float` | 1 per your length unit | one divided by the radius | Finite |
  | `index_before` | `float` | none | index before the surface, above 0 | none |
  | `index_after` | `float` | none | index after the surface, above 0 | none |
  | `ray` | `Ray` | see the fields | the height and the tangent of the slope angle | Both are finite |

- **Result:** `Ray`. A ray after the surface.
  - `Ray` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or an index is not above 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the ray does not leave the surface (total internal reflection). Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.real_refract(10.0, 1.0, 1.5, rp.Ray(0.01, 0.0)))
  ```

  ```text
  Ray(height=0.01001677391792208, slope=-0.033463755525606244)
  ```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.

#### `real_transfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `rp.real_transfer(distance: float, ray: Ray) -> Ray`. The `_f32` form is `rp.real_transfer_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `distance` | `float` | your length unit | length of the gap | Finite |
  | `ray` | `Ray` | see the fields | the height and the tangent of the slope angle | Both are finite |

- **Result:** `Ray`. A ray at the end of the gap.
  - `Ray` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.real_transfer(0.1, rp.Ray(0.01, 0.1)))
  ```

  ```text
  Ray(height=0.020000000000000004, slope=0.1)
  ```

- **Method:** The height grows by the tangent of the slope times the distance.

### Gaussian beams


#### `rayleigh_range`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `rp.rayleigh_range(waist_radius: float, wavelength: float, index: float) -> float`. The `_f32` form is `rp.rayleigh_range_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `waist_radius` | `float` | your length unit | radius of the waist | Finite and above 0 |
  | `wavelength` | `float` | the same unit | vacuum wavelength | Finite and above 0 |
  | `index` | `float` | none | refractive index of the medium | Finite and above 0 |

- **Result:** `float`. The Rayleigh range, in your length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is not above 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large for the number type. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.rayleigh_range(1e-3, 633e-9, 1.0), 6))
  ```

  ```text
  4.963022
  ```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.

#### `beam_radius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `rp.beam_radius(waist_radius: float, rayleigh_range: float, z: float) -> float`. The `_f32` form is `rp.beam_radius_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `waist_radius` | `float` | your length unit | radius at the waist | Finite and above 0 |
  | `rayleigh_range` | `float` | the same unit | the Rayleigh range | Finite and above 0 |
  | `z` | `float` | the same unit | distance from the waist | Finite. Positive is after the waist |

- **Result:** `float`. The beam radius at `z`, in your length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `rayleigh_range` is not finite or not above 0 or `z` is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but `waist_radius` or the result is too large. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.beam_radius(1e-3, 4.963, 2.0), 6))
  ```

  ```text
  0.001078
  ```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

#### `wavefront_curvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `rp.wavefront_curvature(rayleigh_range: float, z: float) -> float`. The `_f32` form is `rp.wavefront_curvature_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rayleigh_range` | `float` | your length unit | the Rayleigh range | Finite and above 0 |
  | `z` | `float` | the same unit | distance from the waist | Finite |

- **Result:** `float`. The curvature, in 1 per your length unit. It is 0 at the waist.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `rayleigh_range` is not finite or not above 0 or `z` is not finite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.wavefront_curvature(4.963, 2.0), 6))
  ```

  ```text
  0.069853
  ```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

#### `gouy_phase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `rp.gouy_phase(rayleigh_range: float, z: float) -> float`. The `_f32` form is `rp.gouy_phase_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `rayleigh_range` | `float` | your length unit | the Rayleigh range | Finite and above 0 |
  | `z` | `float` | the same unit | distance from the waist | Finite |

- **Result:** `float`. The phase, in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `rayleigh_range` is not finite or not above 0 or `z` is not finite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.gouy_phase(4.963, 2.0), 6))
  ```

  ```text
  0.383074
  ```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.

#### `divergence_half_angle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `rp.divergence_half_angle(waist_radius: float, wavelength: float, index: float) -> float`. The `_f32` form is `rp.divergence_half_angle_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `waist_radius` | `float` | your length unit | radius of the waist | Finite and above 0 |
  | `wavelength` | `float` | the same unit | vacuum wavelength | Finite and above 0 |
  | `index` | `float` | none | refractive index | Finite and above 0 |

- **Result:** `float`. The half angle, in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is not above 0. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.divergence_half_angle(1e-3, 633e-9, 1.0), 6))
  ```

  ```text
  0.000201
  ```

- **Method:** The wavelength divided by pi, the index and the waist radius.

#### `waist_from_beam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** `rp.waist_from_beam(beam_radius: float, curvature: float, wavelength: float, index: float) -> Waist`. The `_f32` form is `rp.waist_from_beam_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `beam_radius` | `float` | your length unit | radius at the measured place | Finite and above 0 |
  | `curvature` | `float` | 1 per your length unit | wave front curvature there | Finite |
  | `wavelength` | `float` | the same unit | vacuum wavelength | Finite and above 0 |
  | `index` | `float` | none | refractive index | Finite and above 0 |

- **Result:** `Waist`. A waist: its radius and its distance from the measured place.
  - `Waist`: A beam waist. A frozen dataclass. Fields:
    - `radius` (`float`, unit: length): radius of the beam at the waist.
    - `position` (`float`, unit: length): distance of the waist from the reference plane.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is not above 0 where it must be. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.waist_from_beam(2e-3, 0.5, 633e-9, 1.0))
  ```

  ```text
  Waist(radius=0.0002004753569737918, position=-1.9799048156231152)
  ```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### Beams through systems


#### `transform_q`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `rp.transform_q(m: RayMatrix, q: Complex) -> Complex`. The `_f32` form is `rp.transform_q_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the system matrix | All elements are finite |
  | `q` | `Complex` | see the fields | the q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam |

- **Result:** `Complex`. The q parameter after the system.
  - `Complex`: A complex number, used for the beam parameter q. A frozen dataclass. Fields:
    - `re` (`float`, unit: length): real part (the distance z).
    - `im` (`float`, unit: length): imaginary part (the Rayleigh range).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: a part of `q` is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but an element of `m` or the result has no finite value. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.transform_q(rp.thin_lens(0.1), rp.Complex(0.0, 1.0)))
  ```

  ```text
  Complex(re=-0.09900990099009901, im=0.009900990099009901)
  ```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).

#### `waist_after_system`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `rp.waist_after_system(m: RayMatrix, waist: Waist, wavelength: float, index_in: float, index_out: float) -> Waist`. The `_f32` form is `rp.waist_after_system_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the system matrix | All elements are finite |
  | `waist` | `Waist` | see the fields | the waist before the system: its radius and its position | none |
  | `wavelength` | `float` | your length unit | vacuum wavelength | Finite and above 0 |
  | `index_in` | `float` | none | index before the system, above 0 | none |
  | `index_out` | `float` | none | index after the system, above 0 | none |

- **Result:** `Waist`. The new waist: its radius and its position.
  - `Waist` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is not above 0 where it must be. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result has no finite value. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.waist_after_system(rp.thin_lens(0.1), rp.Waist(1e-3, 0.2), 633e-9, 1.0, 1.0))
  ```

  ```text
  Waist(radius=2.0112305668980405e-05, position=0.09987864854820326)
  ```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

#### `mode_overlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** `rp.mode_overlap(q1: Complex, q2: Complex) -> float`. The `_f32` form is `rp.mode_overlap_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `q1` | `Complex` | see the fields | the q parameter of the first beam | none |
  | `q2` | `Complex` | see the fields | the q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit |

- **Result:** `float`. A number from 0 to 1. A value of 1 means a perfect fit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `q2` is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but `q1` or the result is too large. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.mode_overlap(rp.Complex(0.0, 1.0), rp.Complex(0.5, 1.0)), 6))
  ```

  ```text
  0.941176
  ```

- **Method:** The overlap integral of two Gaussian beams in closed form.

#### `mode_matching_distances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** `rp.mode_matching_distances(waist_in: float, waist_out: float, focal_length: float, wavelength: float, index: float) -> tuple[float, float]`. The `_f32` form is `rp.mode_matching_distances_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `waist_in` | `float` | your length unit | radius of the first waist | Above 0 |
  | `waist_out` | `float` | the same unit | radius of the wanted waist | Above 0 |
  | `focal_length` | `float` | the same unit | focal length of the lens | Above 0 |
  | `wavelength` | `float` | the same unit | vacuum wavelength | Above 0 |
  | `index` | `float` | none | refractive index | Above 0 |

- **Result:** `tuple[float, float]`. Two distances: from the first waist to the lens, and from the lens to the new waist.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is not above 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the focal length is too short for this pair of waists. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.mode_matching_distances(1e-3, 2e-3, 30.0, 633e-9, 1.0))
  ```

  ```text
  (44.15515513511483, 86.62062054045933)
  ```

- **Method:** The distances come from the condition that the lens must turn the first waist into the second.

### Two-mirror cavities and round trips


#### `g_parameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `rp.g_parameter(length: float, curvature: float) -> float`. The `_f32` form is `rp.g_parameter_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `length` | `float` | your length unit | distance between the mirrors | Finite and above 0 |
  | `curvature` | `float` | 1 per your length unit | mirror curvature | Finite |

- **Result:** `float`. The g number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: `length` is not finite or not above 0 or `curvature` is not finite. Fix: give finite numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.g_parameter(0.5, 1.0), 6))
  ```

  ```text
  0.5
  ```

- **Method:** One minus the length times the curvature.

#### `cavity_waist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `rp.cavity_waist(length: float, curvature_1: float, curvature_2: float, wavelength: float) -> Waist`. The `_f32` form is `rp.cavity_waist_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `length` | `float` | your length unit | distance between the mirrors | Finite and above 0 |
  | `curvature_1` | `float` | 1 per your length unit | curvature of the first mirror | Finite |
  | `curvature_2` | `float` | 1 per your length unit | curvature of the second mirror | Finite |
  | `wavelength` | `float` | the same length unit | wavelength in the cavity | Finite and above 0 |

- **Result:** `Waist`. A waist: its radius and its distance from the first mirror.
  - `Waist` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the cavity is not stable and has no steady beam. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.cavity_waist(0.5, 1.0, 1.0, 633e-9))
  ```

  ```text
  Waist(radius=0.00029537738183635283, position=0.25)
  ```

- **Method:** The waist comes from the g numbers of the two mirrors.

#### `mirror_spot_radii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `rp.mirror_spot_radii(length: float, curvature_1: float, curvature_2: float, wavelength: float) -> tuple[float, float]`. The `_f32` form is `rp.mirror_spot_radii_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `length` | `float` | your length unit | distance between the mirrors | Finite and above 0 |
  | `curvature_1` | `float` | 1 per your length unit | curvature of the first mirror | Finite |
  | `curvature_2` | `float` | 1 per your length unit | curvature of the second mirror | Finite |
  | `wavelength` | `float` | the same length unit | wavelength in the cavity | Finite and above 0 |

- **Result:** `tuple[float, float]`. Two radii: on the first mirror and on the second mirror.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the cavity is not stable. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.mirror_spot_radii(0.5, 1.0, 1.0, 633e-9))
  ```

  ```text
  (0.00034107242183149036, 0.00034107242183149036)
  ```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.

#### `gouy_phase_one_pass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `rp.gouy_phase_one_pass(length: float, curvature_1: float, curvature_2: float) -> float`. The `_f32` form is `rp.gouy_phase_one_pass_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `length` | `float` | your length unit | distance between the mirrors | Finite and above 0 |
  | `curvature_1` | `float` | 1 per your length unit | curvature of the first mirror | Finite |
  | `curvature_2` | `float` | 1 per your length unit | curvature of the second mirror | Finite |

- **Result:** `float`. The phase, in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the cavity is not stable. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.gouy_phase_one_pass(0.5, 1.0, 1.0), 6))
  ```

  ```text
  1.047198
  ```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.

#### `round_trip_stability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** `rp.round_trip_stability(m: RayMatrix) -> float`. The `_f32` form is `rp.round_trip_stability_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the matrix of one full round trip | All elements are finite |

- **Result:** `float`. A number. The cavity is stable when its size is below 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element of `m` is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is too large. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(
      round(
          rp.round_trip_stability(
              rp.system_matrix(
                  [
                      rp.propagation(0.5),
                      rp.curved_mirror(1.0),
                      rp.propagation(0.5),
                      rp.curved_mirror(1.0),
                  ]
              )
          ),
          6,
      )
  )
  ```

  ```text
  -0.5
  ```

- **Method:** Half of the sum of A and D of the round trip matrix.

#### `round_trip_q`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** `rp.round_trip_q(m: RayMatrix) -> Complex`. The `_f32` form is `rp.round_trip_q_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the matrix of one full round trip | All elements are finite |

- **Result:** `Complex`. The q parameter of the repeating beam, a complex number.
  - `Complex` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element of `m` is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the cavity is not stable. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(
      rp.round_trip_q(
          rp.system_matrix(
              [rp.propagation(0.5), rp.curved_mirror(1.0), rp.propagation(0.5), rp.curved_mirror(1.0)]
          )
      )
  )
  ```

  ```text
  Complex(re=-0.2500000000000001, im=0.43301270189221946)
  ```

- **Method:** The q law is set equal to q, and the result is solved for q.

#### `round_trip_gouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** `rp.round_trip_gouy(m: RayMatrix) -> float`. The `_f32` form is `rp.round_trip_gouy_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the matrix of one full round trip | All elements are finite |

- **Result:** `float`. The phase, in radians.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an element of `m` is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the cavity is not stable. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(
      round(
          rp.round_trip_gouy(
              rp.system_matrix(
                  [
                      rp.propagation(0.5),
                      rp.curved_mirror(1.0),
                      rp.propagation(0.5),
                      rp.curved_mirror(1.0),
                  ]
              )
          ),
          6,
      )
  )
  ```

  ```text
  2.094395
  ```

- **Method:** The arc cosine of half of the sum of A and D.

### Lenses and images


#### `thick_lens_focal_length`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `rp.thick_lens_focal_length(curvature_1: float, curvature_2: float, thickness: float, lens_index: float, medium_index: float) -> float`. The `_f32` form is `rp.thick_lens_focal_length_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature_1` | `float` | 1 per your length unit | curvature of the first face | Finite |
  | `curvature_2` | `float` | 1 per your length unit | curvature of the second face | Finite |
  | `thickness` | `float` | your length unit | thickness on the axis | Finite |
  | `lens_index` | `float` | none | index of the glass, above 0 | none |
  | `medium_index` | `float` | none | index around the lens, above 0 | none |

- **Result:** `float`. The focal length, in your length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the lens has no power (it is afocal) so the focal length is infinite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.thick_lens_focal_length(10.0, -10.0, 0.01, 1.5, 1.0), 6))
  ```

  ```text
  0.101695
  ```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

#### `thin_lens_image`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `rp.thin_lens_image(focal_length: float, object_distance: float) -> Image`. The `_f32` form is `rp.thin_lens_image_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `focal_length` | `float` | your length unit | focal length | Finite and not 0 |
  | `object_distance` | `float` | the same unit | distance from the object to the lens | Finite |

- **Result:** `Image`. An image: its distance behind the lens and its magnification.
  - `Image`: An image. A frozen dataclass. Fields:
    - `distance` (`float`, unit: length): distance of the image from the lens or system.
    - `magnification` (`float`, unit: none): image size divided by object size.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or `focal_length` is 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the object is in the focal plane so the image is at infinity. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.thin_lens_image(0.1, 0.2))
  ```

  ```text
  Image(distance=0.2, magnification=-1.0)
  ```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

#### `system_image`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** `rp.system_image(m: RayMatrix, object_distance: float) -> Image`. The `_f32` form is `rp.system_image_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the system matrix, from the object plane to the image plane | All elements are finite |
  | `object_distance` | `float` | your length unit | distance from the front of the system to the object | Finite |

- **Result:** `Image`. An image: its distance and its magnification.
  - `Image` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the image is at infinity. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.system_image(rp.thin_lens(0.1), 0.2))
  ```

  ```text
  Image(distance=0.2, magnification=-1.0)
  ```

- **Method:** The image is where the ray height after the system is 0 for any start slope.

#### `cardinal_points`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** `rp.cardinal_points(m: RayMatrix, index_in: float, index_out: float) -> CardinalPoints`. The `_f32` form is `rp.cardinal_points_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `m` | `RayMatrix` | see the fields | the system matrix | All elements are finite |
  | `index_in` | `float` | none | index in front of the system | Finite and above 0 |
  | `index_out` | `float` | none | index behind the system | Finite and above 0 |

- **Result:** `CardinalPoints`. The power and the places of the focal, principal and nodal points.
  - `CardinalPoints`: The cardinal points of a system. A frozen dataclass. Fields:
    - `power` (`float`, unit: 1 per length): power of the system.
    - `front_focal_point` (`float`, unit: length): front focal point.
    - `back_focal_point` (`float`, unit: length): back focal point.
    - `front_principal_point` (`float`, unit: length): front principal point.
    - `back_principal_point` (`float`, unit: length): back principal point.
    - `front_nodal_point` (`float`, unit: length): front nodal point.
    - `back_nodal_point` (`float`, unit: length): back nodal point.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the system has no power (an afocal system has no finite points). Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.cardinal_points(rp.thin_lens(0.1), 1.0, 1.0))
  ```

  ```text
  CardinalPoints(power=10.0, front_focal_point=-0.1, back_focal_point=0.1, front_principal_point=-0.0, back_principal_point=-0.0, front_nodal_point=-0.0, back_nodal_point=-0.0)
  ```

- **Method:** The points are read from the elements of the matrix and the two indices.

### Seidel aberrations


#### `surface_seidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** `rp.surface_seidel(curvature: float, index_before: float, index_after: float, marginal: Ray, chief: Ray) -> SeidelSums`. The `_f32` form is `rp.surface_seidel_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `curvature` | `float` | 1 per your length unit | curvature of the surface | Finite |
  | `index_before` | `float` | none | index before the surface, above 0 | none |
  | `index_after` | `float` | none | index after the surface, above 0 | none |
  | `marginal` | `Ray` | see the fields | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite |
  | `chief` | `Ray` | see the fields | the chief ray (a ray through the centre of the opening), as height and slope | Finite |

- **Result:** `SeidelSums`. The five Seidel sums for the surface.
  - `SeidelSums`: The five Seidel sums (third-order aberration terms). A frozen dataclass. Fields:
    - `spherical` (`float`, unit: length): spherical aberration sum.
    - `coma` (`float`, unit: length): coma sum.
    - `astigmatism` (`float`, unit: length): astigmatism sum.
    - `petzval` (`float`, unit: length): Petzval (field curvature) sum.
    - `distortion` (`float`, unit: length): distortion sum.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or an index is not above 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but a sum is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.surface_seidel(10.0, 1.0, 1.5, rp.Ray(0.01, 0.0), rp.Ray(0.0, 0.1)))
  ```

  ```text
  SeidelSums(spherical=2.222222222222223e-06, coma=2.222222222222223e-06, astigmatism=2.222222222222223e-06, petzval=3.333333333333333e-06, distortion=5.5555555555555575e-06)
  ```

- **Method:** The third-order formulas of Seidel for a spherical surface.

#### `stop_shift_seidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `rp.stop_shift_seidel(sums: SeidelSums, e: float) -> SeidelSums`. The `_f32` form is `rp.stop_shift_seidel_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `sums` | `SeidelSums` | see the fields | the five Seidel sums for the first stop place | Finite |
  | `e` | `float` | none | the stop shift, a number without a unit | Finite |

- **Result:** `SeidelSums`. The five Seidel sums for the new stop place.
  - `SeidelSums` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but a result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.stop_shift_seidel(rp.SeidelSums(1.0, 0.5, 0.2, 0.1, 0.05), 0.3))
  ```

  ```text
  SeidelSums(spherical=1.0, coma=0.8, astigmatism=0.59, petzval=0.1, distortion=0.42200000000000004)
  ```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

#### `thin_lens_seidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `rp.thin_lens_seidel(power: float, lens_index: float, shape: float, position: float, height: float, lagrange: float) -> SeidelSums`. The `_f32` form is `rp.thin_lens_seidel_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `power` | `float` | 1 per your length unit | power of the lens | Finite and not 0 |
  | `lens_index` | `float` | none | index of the glass | Finite and above 1 |
  | `shape` | `float` | none | the shape factor of the lens | Finite |
  | `position` | `float` | none | the object position factor | Finite |
  | `height` | `float` | your length unit | marginal ray height at the lens | Finite |
  | `lagrange` | `float` | none | the Lagrange invariant of the system | Finite |

- **Result:** `SeidelSums`. The five Seidel sums for the lens.
  - `SeidelSums` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but a sum is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.thin_lens_seidel(10.0, 1.5, 0.0, 0.0, 0.01, 0.001))
  ```

  ```text
  SeidelSums(spherical=2.2499999999999998e-05, coma=0.0, astigmatism=9.999999999999999e-06, petzval=6.666666666666666e-06, distortion=0.0)
  ```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

#### `best_form_shape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `rp.best_form_shape(lens_index: float, position: float) -> float`. The `_f32` form is `rp.best_form_shape_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `lens_index` | `float` | none | index of the glass | Finite and above 1 |
  | `position` | `float` | none | the object position factor | Finite |

- **Result:** `float`. The shape factor of the best lens.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or `lens_index` is not above 1. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.best_form_shape(1.5, 0.0), 6))
  ```

  ```text
  -0.0
  ```

- **Method:** The shape that sets the spherical sum to its smallest value. --- **[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library. Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option. <!-- user-page -->

### Glass and colour


#### `abbe_number`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `rp.abbe_number(index_d: float, index_f: float, index_c: float) -> float`. The `_f32` form is `rp.abbe_number_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `index_d` | `float` | none | index at the yellow d line | Finite and above 0 |
  | `index_f` | `float` | none | index at the blue F line | Finite and above 0 |
  | `index_c` | `float` | none | index at the red C line | Finite and above 0, and not equal to `index_f` |

- **Result:** `float`. The Abbe number. A high number means little colour spread.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an index is not valid or `index_f` equals `index_c`. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.abbe_number(1.5168, 1.5224, 1.5143), 6))
  ```

  ```text
  63.802469
  ```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.

#### `partial_dispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** `rp.partial_dispersion(index_short: float, index_long: float, index_f: float, index_c: float) -> float`. The `_f32` form is `rp.partial_dispersion_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `index_short` | `float` | none | index at the shorter wavelength | Finite and above 0 |
  | `index_long` | `float` | none | index at the longer wavelength | Finite and above 0 |
  | `index_f` | `float` | none | index at the F line | Finite and above 0 |
  | `index_c` | `float` | none | index at the C line | Finite and above 0, and not equal to `index_f` |

- **Result:** `float`. The partial dispersion, a number without a unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an index is not valid or `index_f` equals `index_c`. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.partial_dispersion(1.5224, 1.5168, 1.5224, 1.5143), 6))
  ```

  ```text
  0.691358
  ```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

#### `axial_colour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `rp.axial_colour(focal_length: float, abbe: float) -> float`. The `_f32` form is `rp.axial_colour_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `focal_length` | `float` | your length unit | focal length | Finite and not 0 |
  | `abbe` | `float` | none | Abbe number of the glass | Finite and not 0 |

- **Result:** `float`. The focus shift, in your length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is 0. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.axial_colour(0.1, 64.0), 6))
  ```

  ```text
  0.001563
  ```

- **Method:** The focal length divided by the Abbe number.

#### `secondary_spectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `rp.secondary_spectrum(focal_length: float, partial_1: float, abbe_1: float, partial_2: float, abbe_2: float) -> float`. The `_f32` form is `rp.secondary_spectrum_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `focal_length` | `float` | your length unit | focal length of the pair | Finite and not 0 |
  | `partial_1` | `float` | none | partial dispersion of the first glass | Finite |
  | `abbe_1` | `float` | none | Abbe number of the first glass | Finite and not 0 |
  | `partial_2` | `float` | none | partial dispersion of the second glass | Finite |
  | `abbe_2` | `float` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1` |

- **Result:** `float`. The focus shift that stays, in your length unit.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an input is not valid or the two Abbe numbers are equal. Fix: give finite numbers inside the limits of the inputs table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the inputs are valid, but the result is not finite. Fix: change the inputs so that the result is finite.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(round(rp.secondary_spectrum(0.1, 0.3, 64.0, 0.35, 36.0), 6))
  ```

  ```text
  -0.000179
  ```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### Transverse modes

#### `hermite_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

- **Call:** `rp.hermite_gauss_amplitude(l: int, m: int, x: float, y: float, z: float, waist_radius: float, wavelength: float, index: float) -> Complex`. The `_f32` form is `rp.hermite_gauss_amplitude_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `int` | none | the order of the mode along x | From 0 to 10000 |
  | `m` | `int` | none | the order of the mode along y | From 0 to 10000 |
  | `x` | `float` | length | the position along x | Finite |
  | `y` | `float` | length | the position along y | Finite |
  | `z` | `float` | length | the position along the axis | Finite |
  | `waist_radius` | `float` | length | the radius of the waist | Finite and greater than 0 |
  | `wavelength` | `float` | length | the wavelength in vacuum | Finite and greater than 0 |
  | `index` | `float` | none | the refractive index of the medium | Finite and greater than 0 |

- **Result:** `Complex`. The field: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.
  - `Complex` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an order is more than 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Fix: give numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.hermite_gauss_amplitude(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0))
  ```

  ```text
  Complex(re=797.8845608028653, im=0.0)
  ```

- **Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

#### `hermite_gauss_intensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

- **Call:** `rp.hermite_gauss_intensity(l: int, m: int, x: float, y: float, z: float, waist_radius: float, wavelength: float, index: float) -> float`. The `_f32` form is `rp.hermite_gauss_intensity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `l` | `int` | none | the order of the mode along x | From 0 to 10000 |
  | `m` | `int` | none | the order of the mode along y | From 0 to 10000 |
  | `x` | `float` | length | the position along x | Finite |
  | `y` | `float` | length | the position along y | Finite |
  | `z` | `float` | length | the position along the axis | Finite |
  | `waist_radius` | `float` | length | the radius of the waist | Finite and greater than 0 |
  | `wavelength` | `float` | length | the wavelength in vacuum | Finite and greater than 0 |
  | `index` | `float` | none | the refractive index of the medium | Finite and greater than 0 |

- **Result:** `float`. The intensity, the square of the size of the field. The unit is 1/length squared.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an order is more than 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Fix: give numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.hermite_gauss_intensity(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0))
  ```

  ```text
  636619.7723675813
  ```

- **Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

#### `laguerre_gauss_amplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

- **Call:** `rp.laguerre_gauss_amplitude(p: int, l: int, r: float, phi: float, z: float, waist_radius: float, wavelength: float, index: float) -> Complex`. The `_f32` form is `rp.laguerre_gauss_amplitude_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `int` | none | the radial order of the mode | From 0 to 10000 |
  | `l` | `int` | none | the order of the mode along x | From 0 to 10000 |
  | `r` | `float` | length | the distance from the axis | Finite and not less than 0 |
  | `phi` | `float` | radian | the angle around the axis | Finite |
  | `z` | `float` | length | the position along the axis | Finite |
  | `waist_radius` | `float` | length | the radius of the waist | Finite and greater than 0 |
  | `wavelength` | `float` | length | the wavelength in vacuum | Finite and greater than 0 |
  | `index` | `float` | none | the refractive index of the medium | Finite and greater than 0 |

- **Result:** `Complex`. The field: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.
  - `Complex` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an order is more than 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Fix: give numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.laguerre_gauss_amplitude(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0))
  ```

  ```text
  Complex(re=797.8845608028654, im=0.0)
  ```

- **Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

#### `laguerre_gauss_intensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

- **Call:** `rp.laguerre_gauss_intensity(p: int, l: int, r: float, phi: float, z: float, waist_radius: float, wavelength: float, index: float) -> float`. The `_f32` form is `rp.laguerre_gauss_intensity_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `p` | `int` | none | the radial order of the mode | From 0 to 10000 |
  | `l` | `int` | none | the order of the mode along x | From 0 to 10000 |
  | `r` | `float` | length | the distance from the axis | Finite and not less than 0 |
  | `phi` | `float` | radian | the angle around the axis | Finite |
  | `z` | `float` | length | the position along the axis | Finite |
  | `waist_radius` | `float` | length | the radius of the waist | Finite and greater than 0 |
  | `wavelength` | `float` | length | the wavelength in vacuum | Finite and greater than 0 |
  | `index` | `float` | none | the refractive index of the medium | Finite and greater than 0 |

- **Result:** `float`. The intensity, the square of the size of the field. The unit is 1/length squared.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an order is more than 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Fix: give numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.laguerre_gauss_intensity(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0))
  ```

  ```text
  636619.7723675814
  ```

- **Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

#### `elliptical_gauss_amplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

- **Call:** `rp.elliptical_gauss_amplitude(x: float, y: float, z: float, waist_x: float, waist_y: float, z0_x: float, z0_y: float, wavelength: float, index: float) -> Complex`. The `_f32` form is `rp.elliptical_gauss_amplitude_f32` with the same arguments.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  | --- | --- | --- | --- | --- |
  | `x` | `float` | length | the position along x | Finite |
  | `y` | `float` | length | the position along y | Finite |
  | `z` | `float` | length | the position along the axis | Finite |
  | `waist_x` | `float` | length | the waist radius along x | Finite and greater than 0 |
  | `waist_y` | `float` | length | the waist radius along y | Finite and greater than 0 |
  | `z0_x` | `float` | length | the position of the waist along x | Finite |
  | `z0_y` | `float` | length | the position of the waist along y | Finite |
  | `wavelength` | `float` | length | the wavelength in vacuum | Finite and greater than 0 |
  | `index` | `float` | none | the refractive index of the medium | Finite and greater than 0 |

- **Result:** `Complex`. The field: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.
  - `Complex` is described at its first use above.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`). Cause: an order is more than 10000, a waist, the wavelength or the index is not above 0, or a number is not finite. Fix: give numbers inside the limits of the inputs table.
- **Example:**

  ```python
  import pyrmathparaxial as rp

  print(rp.elliptical_gauss_amplitude(0.001, 0.001, 1.0, 0.001, 0.002, 0.0, 0.0, 1e-6, 1.0))
  ```

  ```text
  Complex(re=171.85132076718781, im=-19.851367815714212)
  ```

- **Method:** A closed form with a stable recurrence in the order. The phase uses the Gouy phase and the curvature of the wavefront.

## Errors

A failed calculation raises a subclass of `ParaxialError`. Catch it with `try` and `except`:

```python
import pyrmathparaxial as rp

try:
    rp.cavity_waist(5.0, 1.0, 1.0, 633e-9)
except rp.NoValueError as error:
    print(error.kind_name, error.reason)
except rp.InvalidInputError as error:
    print(error.name, error.reason)
```

The program prints this output:

```text
no_value the cavity is not stable
```

- `InvalidInputError`: an input is invalid. It is also a `ValueError`. Change the input.
- `NoValueError`: the inputs are valid, but the result is not a finite number. It is also an `ArithmeticError`.
- `NullPointerError`, `PanicError` and `UnknownError`: faults of the native library. You should not see them.
- `LibraryNotFoundError`: the package could not load its library. It is an `OSError`, not a `ParaxialError`.
- A wrong argument type or a wrong number of arguments raises a standard exception, for example `TypeError`.

`ErrorKind` is an integer enum: `INVALID_INPUT=1`, `NO_VALUE=2`, `NULL_POINTER=3`, `PANIC=4`, `UNKNOWN_ERROR=5`.
Each `ParaxialError` has these attributes:

- `kind` and `kind_name`: the kind of the error, as an `ErrorKind` and as text.
- `name`: the name of the input that caused the error. It can be empty.
- `reason`: the cause, in words.
- `position`: the place of the argument in the call, counted from 0. It can be `None`.
- `status`: the numeric status code.
- `expected`, `found`, `index`, `expected_value` and `found_value`: more detail that some errors give. Each can be `None`.

## Number types

Give numbers as Python `float` or `int`.
The functions without a suffix calculate in f64 (64-bit floating point).
The `_f32` functions round the inputs to f32 (32-bit floating point) and calculate in f32.
Both forms return Python floats or the same immutable dataclass types:
`RayMatrix`, `Ray`, `Complex`, `Waist`, `Image`, `CardinalPoints` and `SeidelSums`.
The sections above describe each field where the type is first used.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) has an entry for each function of the Rust core that has reference data.
For the 25 functions of release 0.1.0 it has 1,335 f64 rows (199 error rows) and 1,324 f32 rows (204 error rows).
The tests compare successful results with mpmath at 60 digits.
numpy float64 gives a second check for 938 f64 rows and 934 f32 rows.
The bound is |y − o| ≤ 16 eps scale, where y is the result and o is the reference.
The value of eps is 2⁻⁵² for f64 and 2⁻²³ for f32. The scale includes input sensitivity.
The largest reported fractions of the bound are 0.927 (f64) and 0.770 (f32).
These are results of the test cases. They do not guarantee a uniform relative error.
Python does no optics arithmetic. The package calls the Rust crate [`ricemath-paraxial`](https://crates.io/crates/ricemath-paraxial).

## Release notes

Newest first. The [full changelog](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md) has all changes.

- **0.1.2 (2026-12-14):** New pages. Each function has a section in plain words with its inputs, its result, its errors and an example. No change to the functions or their results.
- **0.1.1 (2026-12-10):** the first release of the Python package on PyPI. It has the same functions as the Rust crate, in f64 and f32.

## Help

More documents:

- [Install guide](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-install.md): install steps and checks.
- [Wheels](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-wheels.md): which platforms have a ready package.
- [Python notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-notes.md): more notes for Python users.

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

<!-- number-form-exclusions -->
- `rayleigh_range_batch`: no plain binding in the present Python package.
- `divergence_half_angle_batch`: no plain binding in the present Python package.
- `batch_kernel`: no plain binding in the present Python package.
- `transform_q`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `mode_overlap`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `round_trip_stability`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `round_trip_q`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `round_trip_gouy`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `rayleigh_range_m2`: no plain binding in the present Python package.
- `divergence_half_angle_m2`: no plain binding in the present Python package.
- `gouy_phase_hermite_gauss`: no plain binding in the present Python package.
- `gouy_phase_laguerre_gauss`: no plain binding in the present Python package.
- `achromat_powers`: no plain binding in the present Python package.
- `compose`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `matrix_power`: no plain binding in the present Python package.
- `system_matrix`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `trace_ray`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `determinant`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `elliptical_gauss_amplitude`: ratio and integer forms have no scalar exact-number input representation in the present binding.
- `system_seidel`: no plain binding in the present Python package.
<!-- /number-form-exclusions -->

## Number types

The same name selects a form from the types of its real arguments.
Python floats keep the usual binary64 result. Integers and `fractions.Fraction`
select the ratio form when all real arguments are exact. An exact result is a
`Fraction`; a rounded result has the usual result type. With a float beside an
integer or fraction, the call uses binary64 and checks every integer for exact
conversion. An integer such as `2**53 + 1` raises `ValueError` when conversion
would lose information. Ratios must fit signed 64-bit numerator and denominator.
A zero denominator raises `ZeroDivisionError` when constructing the fraction.
Booleans are refused.

```python
from fractions import Fraction
import pyrmathparaxial as rp

print(rp.g_parameter(1.0, 0.5))             # 0.5
print(rp.g_parameter(1, 2))                 # -1 (a Fraction)
print(rp.g_parameter(Fraction(1), Fraction(1, 2)))  # 1/2
```

If numpy is already imported, all `numpy.float32` real arguments select f32.
The package never imports numpy. The existing `_f32` names remain available
without numpy. They reject values above the f32 range.

```python
print(rp.g_parameter_f32(1.0, 0.5))  # 0.5
# With numpy already imported as np:
# print(rp.g_parameter(np.float32(1), np.float32(0.5)))  # 0.5
```

Structures and matrix sequences keep their existing floating point fields;
the library does not create exact-number arrays. A function with scalar real
arguments beside a structure can use ratios for those scalar arguments only.
The generated list above states which functions have no ratio or integer form.
