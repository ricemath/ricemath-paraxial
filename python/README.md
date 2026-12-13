# pyrmathparaxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `thin_lens_image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.

## Install

```sh
pip install pyrmathparaxial
```

- Python: CPython 3.11 and later (`requires-python = ">=3.11"`).
- Wheels: Linux (x86_64, aarch64), macOS (x86_64, arm64) and Windows (AMD64).
- A wheel has no runtime dependency. It uses only the Python standard library.

Read the [install guide](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-wheels.md), the [Python notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python-notes.md).

The [Python technical notes](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/python.md) explain how the package works.

Import the package with `import pyrmathparaxial as rp`.

## Quick start

This program traces a parallel ray through a lens to its focal plane.
It also finds the Rayleigh range of a laser beam.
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

```text
height: 0.000000 m
slope: -0.0200 rad
Rayleigh range: 4.963 m
```

This program shows an input error.

```python
import pyrmathparaxial as rp

try:
    rp.thin_lens(0.0)
except rp.InvalidInputError as error:
    print(f"error: {error.kind_name} {error.name}")
```

```text
error: invalid_input focal_length
```

## Functions

Each name links to its function section.
Each function also has an `_f32` form.

- Ray matrices: [`propagation`](#propagation), [`thin_lens`](#thin_lens), [`curved_mirror`](#curved_mirror), [`curved_interface`](#curved_interface), [`grin_medium`](#grin_medium), [`thick_lens_matrix`](#thick_lens_matrix).
- Optical systems: [`compose`](#compose), [`system_matrix`](#system_matrix), [`determinant`](#determinant), [`matrix_from_cardinal`](#matrix_from_cardinal).
- Ray traces: [`trace_ray`](#trace_ray) (paraxial), [`real_refract`](#real_refract) and [`real_transfer`](#real_transfer) (exact).
- Gaussian beams: [`rayleigh_range`](#rayleigh_range), [`beam_radius`](#beam_radius), [`wavefront_curvature`](#wavefront_curvature), [`gouy_phase`](#gouy_phase), [`divergence_half_angle`](#divergence_half_angle), [`waist_from_beam`](#waist_from_beam).
- Beams through systems: [`transform_q`](#transform_q), [`waist_after_system`](#waist_after_system), [`mode_overlap`](#mode_overlap), [`mode_matching_distances`](#mode_matching_distances).
- Two-mirror cavities: [`g_parameter`](#g_parameter), [`cavity_waist`](#cavity_waist), [`mirror_spot_radii`](#mirror_spot_radii), [`gouy_phase_one_pass`](#gouy_phase_one_pass).
- Round trips: [`round_trip_stability`](#round_trip_stability), [`round_trip_q`](#round_trip_q), [`round_trip_gouy`](#round_trip_gouy).
- Lenses and images: [`thick_lens_focal_length`](#thick_lens_focal_length), [`thin_lens_image`](#thin_lens_image), [`system_image`](#system_image), [`cardinal_points`](#cardinal_points).
- Seidel aberrations: [`surface_seidel`](#surface_seidel), [`stop_shift_seidel`](#stop_shift_seidel), [`thin_lens_seidel`](#thin_lens_seidel), [`best_form_shape`](#best_form_shape).
- Glass and colour: [`abbe_number`](#abbe_number), [`partial_dispersion`](#partial_dispersion), [`axial_colour`](#axial_colour), [`secondary_spectrum`](#secondary_spectrum).

Use one length unit in all inputs. The examples use metres.
Curvature uses inverse length. For example, a radius of 0.5 m has curvature 2 per metre.
Angles use radians. The word "none" in a unit column means a number without a unit.
Use the wavelength in vacuum, except for the cavity functions as stated below.
Light travels along increasing z. Mirror matrices unfold the reflected path along z.
The beam parameter is q = z + i zR. Here i is the imaginary unit and zR is the Rayleigh range.
Paraxial formulas require small angles. They do not model large-angle beams.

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

Not in this language: rayleigh_range_m2, divergence_half_angle_m2, gouy_phase_hermite_gauss, gouy_phase_laguerre_gauss, achromat_powers, matrix_power, system_seidel

These functions have no Python binding.

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `propagation(distance: float) -> RayMatrix`

The `propagation_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `float` | length | length of the gap, in your length unit. Any finite number. A negative number moves the ray backward. | Finite. |

**Result:** `RayMatrix`. A ray matrix.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `a` | none | Height per input height. |
| `b` | length | Height per input slope. |
| `c` | 1/length | Slope per input height. |
| `d` | none | Slope per input slope. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.propagation(0.2)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=1 b=0.2 c=0 d=1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `thin_lens(focal_length: float) -> RayMatrix`

The `thin_lens_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `float` | length | focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens. | Finite and not 0. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.thin_lens(0.1)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=1 b=0 c=-10 d=1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `curved_mirror(curvature: float) -> RayMatrix`

The `curved_mirror_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `float` | 1/length | one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror. | Finite. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.curved_mirror(2.0)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=1 b=0 c=-4 d=1
```

**Method:** The slope changes by minus two times the curvature times the height.

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `curved_interface(curvature: float, index_before: float, index_after: float) -> RayMatrix`

The `curved_interface_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `float` | 1/length | one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. | Finite. |
| `index_before` | `float` | none | refractive index in front of the surface, above 0. | Finite and above 0. |
| `index_after` | `float` | none | refractive index behind the surface, above 0. | Finite and above 0. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.curved_interface(10.0, 1.0, 1.5)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=1 b=0 c=-3.33333 d=0.666667
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `compose(second: RayMatrix, first: RayMatrix) -> RayMatrix`

The `compose_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `RayMatrix` | field units | the matrix of the part that light meets second. | All fields finite. |
| `first` | `RayMatrix` | field units | the matrix of the part that light meets first. All elements are finite. | All fields finite. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.compose(rp.propagation(0.1), rp.thin_lens(0.1))
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=0 b=0.1 c=-10 d=1
```

**Method:** The two matrices are multiplied, with `second` on the left.

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `trace_ray(m: RayMatrix, ray: Ray) -> Ray`

The `trace_ray_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the system matrix, with finite elements. | All fields finite. |
| `ray` | `Ray` | field units | the start height, in your length unit, and the start slope, in radians. Both are finite. | All fields finite. |

**Result:** `Ray`. A ray with the new height and slope.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `height` | length | Height above the optical axis. |
| `slope` | none | dy/dz; approximately the angle in radians for a paraxial ray. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.trace_ray(rp.thin_lens(0.1), rp.Ray(0.002, 0.0))
print(f"height={result.height:.6g}", f"slope={result.slope:.6g}")
```

```text
height=0.002 slope=-0.02
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `determinant(m: RayMatrix) -> float`

The `determinant_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | a matrix with finite elements. | All fields finite. |

**Result:** `float`, no unit. One number.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.determinant(rp.curved_interface(10.0, 1.0, 1.5))
print(f"{result:.6g}")
```

```text
0.666667
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `rayleigh_range(waist_radius: float, wavelength: float, index: float) -> float`

The `rayleigh_range_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `float` | length | radius of the waist, in your length unit. Finite and above 0. | Finite and above 0. |
| `wavelength` | `float` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite and above 0. |
| `index` | `float` | none | refractive index of the medium. Finite and above 0. | Finite and above 0. |

**Result:** `float`. The Rayleigh range, in your length unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.rayleigh_range(1e-3, 633e-9, 1.0)
print(f"{result:.6g}")
```

```text
4.96302
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `beam_radius(waist_radius: float, rayleigh_range: float, z: float) -> float`

The `beam_radius_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `float` | length | radius at the waist, in your length unit. Finite and above 0. | Finite and above 0. |
| `rayleigh_range` | `float` | length | the Rayleigh range, in the same unit. Finite and above 0. | Finite and above 0. |
| `z` | `float` | length | distance from the waist, in the same unit. Finite. Positive is after the waist. | Finite. |

**Result:** `float`. The beam radius at `z`, in your length unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.beam_radius(1e-3, 4.963, 1.0)
print(f"{result:.6g}")
```

```text
0.0010201
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `wavefront_curvature(rayleigh_range: float, z: float) -> float`

The `wavefront_curvature_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `float` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite and above 0. |
| `z` | `float` | length | distance from the waist, in the same unit. Finite. | Finite. |

**Result:** `float`. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.wavefront_curvature(4.963, 1.0)
print(f"{result:.6g}")
```

```text
0.0390147
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `gouy_phase(rayleigh_range: float, z: float) -> float`

The `gouy_phase_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleigh_range` | `float` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite and above 0. |
| `z` | `float` | length | distance from the waist, in the same unit. Finite. | Finite. |

**Result:** `float`. The phase, in radians.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.gouy_phase(4.963, 1.0)
print(f"{result:.6g}")
```

```text
0.198829
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `divergence_half_angle(waist_radius: float, wavelength: float, index: float) -> float`

The `divergence_half_angle_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_radius` | `float` | length | radius of the waist, in your length unit. Finite and above 0. | Finite and above 0. |
| `wavelength` | `float` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite and above 0. |
| `index` | `float` | none | refractive index. Finite and above 0. | Finite and above 0. |

**Result:** `float`. The half angle, in radians.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.divergence_half_angle(1e-3, 633e-9, 1.0)
print(f"{result:.6g}")
```

```text
0.00020149
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `waist_from_beam(beam_radius: float, curvature: float, wavelength: float, index: float) -> Waist`

The `waist_from_beam_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beam_radius` | `float` | length | radius at the measured place, in your length unit. Finite and above 0. | Finite and above 0. |
| `curvature` | `float` | 1/length | wave front curvature there, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `float` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite and above 0. |
| `index` | `float` | none | refractive index. Finite and above 0. | Finite and above 0. |

**Result:** `Waist`. A waist: its radius and its distance from the measured place.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `radius` | length | Radius at the narrowest plane. |
| `position` | length | Waist position from the reference plane; negative before that plane. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.waist_from_beam(1e-3, 0.2, 633e-9, 1.0)
print(f"radius={result.radius:.6g}", f"position={result.position:.6g}")
```

```text
radius=0.000709726 position=-2.48144
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `transform_q(m: RayMatrix, q: Complex) -> Complex`

The `transform_q_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the system matrix. All elements are finite. | All fields finite. |
| `q` | `Complex` | field units | the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam. | Finite parts; im > 0. |

**Result:** `Complex`. The q parameter after the system.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `re` | length | Real part of q; distance from the waist to the reference plane. |
| `im` | length | Imaginary part of q; Rayleigh range for a physical beam. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The denominator c*q + d is zero, or an output part is not finite. Change the matrix or beam.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.transform_q(rp.thin_lens(0.1), rp.Complex(0.0, 0.5))
print(f"re={result.re:.6g}", f"im={result.im:.6g}")
```

```text
re=-0.0961538 im=0.0192308
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `waist_after_system(m: RayMatrix, waist: Waist, wavelength: float, index_in: float, index_out: float) -> Waist`

The `waist_after_system_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the system matrix. All elements are finite. | All fields finite. |
| `waist` | `Waist` | field units | the waist before the system: its radius and its position. | Finite fields; radius > 0. |
| `wavelength` | `float` | length | vacuum wavelength, in your length unit. Finite and above 0. | Finite and above 0. |
| `index_in` | `float` | none | index before the system, above 0. | Finite and above 0. |
| `index_out` | `float` | none | index after the system, above 0. | Finite and above 0. |

**Result:** `Waist`. The new waist: its radius and its position.

The [waist fields](#waist_from_beam) are `radius` and `position`, both in length units.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The q-law denominator is zero, the output q has no positive imaginary part, or a result is not finite. Change the system or beam.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.waist_after_system(rp.thin_lens(0.1), rp.Waist(1e-3, 0.0), 633e-9, 1.0, 1.0)
print(f"radius={result.radius:.6g}", f"position={result.position:.6g}")
```

```text
radius=2.01449e-05 position=0.0999594
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `g_parameter(length: float, curvature: float) -> float`

The `g_parameter_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite and above 0. |
| `curvature` | `float` | 1/length | mirror curvature, in 1 per your length unit. Finite. | Finite. |

**Result:** `float`, no unit. The g number.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.g_parameter(0.2, 2.0)
print(f"{result:.6g}")
```

```text
0.6
```

**Method:** One minus the length times the curvature.

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `cavity_waist(length: float, curvature_1: float, curvature_2: float, wavelength: float) -> Waist`

The `cavity_waist_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite and above 0. |
| `curvature_1` | `float` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `float` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `float` | length | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite and above 0. |

**Result:** `Waist`. A waist: its radius and its distance from the first mirror.

The [waist fields](#waist_from_beam) are `radius` and `position`, both in length units.

Stability requires 0 < g1*g2 < 1. The symmetric confocal case g1 = g2 = 0 is also accepted.
Other boundary cases fail. Curvature is positive for a concave mirror.
For a medium with index n, give vacuum wavelength / n as `wavelength`.

Here `position` is measured from the first mirror toward the second mirror.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The cavity is unstable or the result is not finite. Change the mirror spacing or curvatures.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.cavity_waist(0.2, 2.0, 2.0, 633e-9)
print(f"radius={result.radius:.6g}", f"position={result.position:.6g}")
```

```text
radius=0.000200744 position=0.1
```

**Method:** The waist comes from the g numbers of the two mirrors.

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `gouy_phase_one_pass(length: float, curvature_1: float, curvature_2: float) -> float`

The `gouy_phase_one_pass_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite and above 0. |
| `curvature_1` | `float` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `float` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |

**Result:** `float`. The phase, in radians.

Stability requires 0 < g1*g2 < 1. The symmetric confocal case g1 = g2 = 0 is also accepted.
Other boundary cases fail. Curvature is positive for a concave mirror.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The cavity is unstable or the result is not finite. Change the mirror spacing or curvatures.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.gouy_phase_one_pass(0.2, 2.0, 2.0)
print(f"{result:.6g}")
```

```text
0.927295
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `thick_lens_matrix(curvature_1: float, curvature_2: float, thickness: float, lens_index: float, medium_index: float) -> RayMatrix`

The `thick_lens_matrix_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `float` | 1/length | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `float` | 1/length | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `float` | length | thickness on the axis, in your length unit. Finite. | Finite. |
| `lens_index` | `float` | none | index of the glass, above 0. | Finite and above 0. |
| `medium_index` | `float` | none | index around the lens, above 0. | Finite and above 0. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.thick_lens_matrix(10.0, -10.0, 0.005, 1.5, 1.0)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=0.983333 b=0.00333333 c=-9.91667 d=0.983333
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `thick_lens_focal_length(curvature_1: float, curvature_2: float, thickness: float, lens_index: float, medium_index: float) -> float`

The `thick_lens_focal_length_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature_1` | `float` | 1/length | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `float` | 1/length | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `float` | length | thickness on the axis, in your length unit. Finite. | Finite. |
| `lens_index` | `float` | none | index of the glass, above 0. | Finite and above 0. |
| `medium_index` | `float` | none | index around the lens, above 0. | Finite and above 0. |

**Result:** `float`. The focal length, in your length unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.thick_lens_focal_length(10.0, -10.0, 0.005, 1.5, 1.0)
print(f"{result:.6g}")
```

```text
0.10084
```

**Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `thin_lens_image(focal_length: float, object_distance: float) -> Image`

The `thin_lens_image_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `float` | length | focal length, in your length unit. Finite and not 0. | Finite and not 0. |
| `object_distance` | `float` | length | distance from the object to the lens, in the same unit. Finite. | Finite. |

**Result:** `Image`. An image: its distance behind the lens and its magnification.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `distance` | length | Image distance after the lens or output plane; negative for a virtual image. |
| `magnification` | none | Image height divided by object height; negative means an inverted image. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The object is in the focal plane, or a result is not finite. Change the object distance or focal length.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.thin_lens_image(0.1, 0.2)
print(f"distance={result.distance:.6g}", f"magnification={result.magnification:.6g}")
```

```text
distance=0.2 magnification=-1
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `cardinal_points(m: RayMatrix, index_in: float, index_out: float) -> CardinalPoints`

The `cardinal_points_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the system matrix. All elements are finite. | All fields finite. |
| `index_in` | `float` | none | index in front of the system. Finite and above 0. | Finite and above 0. |
| `index_out` | `float` | none | index behind the system. Finite and above 0. | Finite and above 0. |

**Result:** `CardinalPoints`. The power and the places of the focal, principal and nodal points.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `power` | 1/length | System power. |
| `front_focal_point` | length | Front focal point from the input plane. |
| `back_focal_point` | length | Back focal point from the output plane. |
| `front_principal_point` | length | Front principal point from the input plane. |
| `back_principal_point` | length | Back principal point from the output plane. |
| `front_nodal_point` | length | Front nodal point from the input plane. |
| `back_nodal_point` | length | Back nodal point from the output plane. |

All point coordinates increase in the direction of light. Supply a matrix with determinant index_in / index_out.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The system has zero power, or a point is not finite. Use a system with nonzero power and representable points.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.cardinal_points(rp.thin_lens(0.1), 1.0, 1.0)
print(
    f"power={result.power:.6g}",
    f"front_focal_point={result.front_focal_point:.6g}",
    f"back_focal_point={result.back_focal_point:.6g}",
    f"front_principal_point={result.front_principal_point:.6g}",
    f"back_principal_point={result.back_principal_point:.6g}",
    f"front_nodal_point={result.front_nodal_point:.6g}",
    f"back_nodal_point={result.back_nodal_point:.6g}",
)
```

```text
power=10 front_focal_point=-0.1 back_focal_point=0.1 front_principal_point=-0 back_principal_point=-0 front_nodal_point=-0 back_nodal_point=-0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `surface_seidel(curvature: float, index_before: float, index_after: float, marginal: Ray, chief: Ray) -> SeidelSums`

The `surface_seidel_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `float` | 1/length | curvature of the surface, in 1 per your length unit. Finite. | Finite. |
| `index_before` | `float` | none | index before the surface, above 0. | Finite and above 0. |
| `index_after` | `float` | none | index after the surface, above 0. | Finite and above 0. |
| `marginal` | `Ray` | field units | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. | All fields finite. |
| `chief` | `Ray` | field units | the chief ray (a ray through the centre of the opening), as height and slope. Finite. | All fields finite. |

**Result:** `SeidelSums`. The five Seidel sums for the surface.

Each field is a Python `float`.

| Field | Unit | Meaning |
|---|---|---|
| `spherical` | length | Spherical aberration: focus changes with ray height. |
| `coma` | length | Coma: an off-axis point has a tail. |
| `astigmatism` | length | Astigmatism: two ray planes have different foci. |
| `petzval` | length | Petzval term: curvature of the image surface. |
| `distortion` | length | Distortion: image scale changes across the field. |

The Seidel sums use the ray normalization supplied by the caller. Keep that normalization when you compare sums.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.surface_seidel(10.0, 1.0, 1.5, rp.Ray(0.002, 0.0), rp.Ray(0.001, 0.01))
print(
    f"spherical={result.spherical:.6g}",
    f"coma={result.coma:.6g}",
    f"astigmatism={result.astigmatism:.6g}",
    f"petzval={result.petzval:.6g}",
    f"distortion={result.distortion:.6g}",
)
```

```text
spherical=3.55556e-09 coma=3.55556e-09 astigmatism=3.55556e-09 petzval=1.33333e-09 distortion=4.88889e-09
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `grin_medium(length: float, gradient: float) -> RayMatrix`

The `grin_medium_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | length of the rod, in your length unit. Finite. | Finite. |
| `gradient` | `float` | 1/length | strength of the index change, in 1 per your length unit. Finite. | Finite. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.grin_medium(0.02, 10.0)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=0.980067 b=0.0198669 c=-1.98669 d=0.980067
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `real_refract(curvature: float, index_before: float, index_after: float, ray: Ray) -> Ray`

The `real_refract_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `float` | 1/length | one divided by the radius, in 1 per your length unit. Finite. | Finite. |
| `index_before` | `float` | none | index before the surface, above 0. | Finite and above 0. |
| `index_after` | `float` | none | index after the surface, above 0. | Finite and above 0. |
| `ray` | `Ray` | field units | the height and the tangent of the slope angle. Both are finite. | All fields finite. |

**Result:** `Ray`. A ray after the surface.

The [ray fields](#trace_ray) are `height` and `slope`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The ray misses the near surface, reflects internally, or cannot travel forward. Change the ray or surface. A nonfinite result also fails.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.real_refract(10.0, 1.0, 1.5, rp.Ray(0.002, 0.01))
print(f"height={result.height:.6g}", f"slope={result.slope:.6g}")
```

```text
height=0.0020002 slope=-3.00113e-06
```

The ray height is measured at the vertex tangent plane. The returned ray uses the same plane.
Its slope is the tangent of the ray angle.

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `real_transfer(distance: float, ray: Ray) -> Ray`

The `real_transfer_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `float` | length | length of the gap, in your length unit. Finite. | Finite. |
| `ray` | `Ray` | field units | the height and the tangent of the slope angle. Both are finite. | All fields finite. |

**Result:** `Ray`. A ray at the end of the gap.

The [ray fields](#trace_ray) are `height` and `slope`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.real_transfer(0.1, rp.Ray(0.002, 0.01))
print(f"height={result.height:.6g}", f"slope={result.slope:.6g}")
```

```text
height=0.003 slope=0.01
```

**Method:** The height grows by the tangent of the slope times the distance.

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `abbe_number(index_d: float, index_f: float, index_c: float) -> float`

The `abbe_number_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_d` | `float` | none | index at the yellow d line. Finite and above 0. | Finite and above 0. |
| `index_f` | `float` | none | index at the blue F line. Finite and above 0. | Finite and above 0. |
| `index_c` | `float` | none | index at the red C line. Finite and above 0, and not equal to `index_f`. | Finite and above 0; different from index_f. |

**Result:** `float`, no unit. The Abbe number. A high number means little colour spread.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.abbe_number(1.5168, 1.52238, 1.51432)
print(f"{result:.6g}")
```

```text
64.1191
```

The example indices are illustrative caller inputs, not a glass catalog entry.

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `partial_dispersion(index_short: float, index_long: float, index_f: float, index_c: float) -> float`

The `partial_dispersion_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `index_short` | `float` | none | index at the shorter wavelength. Finite and above 0. | Finite and above 0. |
| `index_long` | `float` | none | index at the longer wavelength. Finite and above 0. | Finite and above 0. |
| `index_f` | `float` | none | index at the F line. Finite and above 0. | Finite and above 0. |
| `index_c` | `float` | none | index at the C line. Finite and above 0, and not equal to `index_f`. | Finite and above 0; different from index_f. |

**Result:** `float`. The partial dispersion, a number without a unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.partial_dispersion(1.52668, 1.51872, 1.52238, 1.51432)
print(f"{result:.6g}")
```

```text
0.987593
```

The example indices are illustrative caller inputs, not a glass catalog entry.

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `axial_colour(focal_length: float, abbe: float) -> float`

The `axial_colour_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `float` | length | focal length, in your length unit. Finite and not 0. | Finite and not 0. |
| `abbe` | `float` | none | Abbe number of the glass. Finite and not 0. | Finite and not 0. |

**Result:** `float`. The focus shift, in your length unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.axial_colour(0.1, 64.17)
print(f"{result:.6g}")
```

```text
0.00155836
```

**Method:** The focal length divided by the Abbe number.

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `secondary_spectrum(focal_length: float, partial_1: float, abbe_1: float, partial_2: float, abbe_2: float) -> float`

The `secondary_spectrum_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focal_length` | `float` | length | focal length of the pair, in your length unit. Finite and not 0. | Finite and not 0. |
| `partial_1` | `float` | none | partial dispersion of the first glass. Finite. | Finite. |
| `abbe_1` | `float` | none | Abbe number of the first glass. Finite and not 0. | Finite and not 0. |
| `partial_2` | `float` | none | partial dispersion of the second glass. Finite. | Finite. |
| `abbe_2` | `float` | none | Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`. | Finite and not 0; different from abbe_1. |

**Result:** `float`. The focus shift that stays, in your length unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.secondary_spectrum(0.1, 0.54, 64.17, 0.57, 36.37)
print(f"{result:.6g}")
```

```text
-0.000107914
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `stop_shift_seidel(sums: SeidelSums, e: float) -> SeidelSums`

The `stop_shift_seidel_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `SeidelSums` | field units | the five Seidel sums for the first stop place. Finite. | All fields finite. |
| `e` | `float` | none | the stop shift, a number without a unit. Finite. | Finite. |

**Result:** `SeidelSums`. The five Seidel sums for the new stop place.

The [Seidel fields](#surface_seidel) are `spherical`, `coma`, `astigmatism`, `petzval` and `distortion`, all in length units.

**Errors:**

- `InvalidInputError` (`ValueError`): `e` is not finite. Supply a finite stop shift.
- `NoValueError` (`ArithmeticError`): An input sum or output sum is not finite. Supply finite sums and reduce the shift or sum sizes.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.stop_shift_seidel(rp.SeidelSums(1e-6, 2e-7, 3e-8, 4e-8, 5e-9), 0.1)
print(
    f"spherical={result.spherical:.6g}",
    f"coma={result.coma:.6g}",
    f"astigmatism={result.astigmatism:.6g}",
    f"petzval={result.petzval:.6g}",
    f"distortion={result.distortion:.6g}",
)
```

```text
spherical=1e-06 coma=3e-07 astigmatism=8e-08 petzval=4e-08 distortion=2.5e-08
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `thin_lens_seidel(power: float, lens_index: float, shape: float, position: float, height: float, lagrange: float) -> SeidelSums`

The `thin_lens_seidel_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `float` | 1/length | power of the lens, in 1 per your length unit. Finite and not 0. | Finite and not 0. |
| `lens_index` | `float` | none | index of the glass. Finite and above 1. | Finite and above 1. |
| `shape` | `float` | none | the shape factor (curvature_1 + curvature_2) / (curvature_1 - curvature_2). Finite. | Finite. |
| `position` | `float` | none | the object position factor (u + u_out) / (u - u_out). Finite. | Finite. |
| `height` | `float` | length | marginal ray height at the lens, in your length unit. Finite. | Finite. |
| `lagrange` | `float` | length | the Lagrange invariant H = n * (h * u_chief - h_chief * u), using ray heights h and slopes u. Finite. | Finite. |

**Result:** `SeidelSums`. The five Seidel sums for the lens.

The [Seidel fields](#surface_seidel) are `spherical`, `coma`, `astigmatism`, `petzval` and `distortion`, all in length units.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.thin_lens_seidel(10.0, 1.5, 0.0, -1.0, 0.002, 2e-5)
print(
    f"spherical={result.spherical:.6g}",
    f"coma={result.coma:.6g}",
    f"astigmatism={result.astigmatism:.6g}",
    f"petzval={result.petzval:.6g}",
    f"distortion={result.distortion:.6g}",
)
```

```text
spherical=5.33333e-08 coma=-1.06667e-08 astigmatism=4e-09 petzval=2.66667e-09 distortion=0
```

Here u is the marginal slope before the lens and u_out is the slope after it.
The lens is in air and the aperture stop is at the lens.
An aperture stop is the opening that limits the beam.

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `best_form_shape(lens_index: float, position: float) -> float`

The `best_form_shape_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lens_index` | `float` | none | index of the glass. Finite and above 1. | Finite and above 1. |
| `position` | `float` | none | the object position factor (u + u_out) / (u - u_out). Finite. | Finite. |

**Result:** `float`, no unit. The shape factor of the best lens.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.best_form_shape(1.5, -1.0)
print(f"{result:.6g}")
```

```text
0.714286
```

Here u is the marginal slope before the lens and u_out is the slope after it.
This result assumes a thin lens in air with its aperture stop at the lens.

**Method:** The shape that sets the spherical sum to its smallest value.

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `mode_overlap(q1: Complex, q2: Complex) -> float`

The `mode_overlap_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `Complex` | field units | the q parameter of the first beam. | Finite parts; im > 0. |
| `q2` | `Complex` | field units | the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. | Finite parts; im > 0. |

**Result:** `float`, no unit. A number from 0 to 1. A value of 1 means a perfect fit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.mode_overlap(rp.Complex(0.0, 0.5), rp.Complex(0.1, 0.5))
print(f"{result:.6g}")
```

```text
0.990099
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `system_image(m: RayMatrix, object_distance: float) -> Image`

The `system_image_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the matrix from the input plane to the output plane of the system. | All fields finite. |
| `object_distance` | `float` | length | object distance before the input plane. Positive for a real object; negative for a virtual object. | Finite. |

**Result:** `Image`. An image: its distance and its magnification.

The [image fields](#thin_lens_image) are `distance` (length) and `magnification` (no unit).

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The image is at infinity or a result is not finite. Change the object distance or system.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.system_image(rp.thin_lens(0.1), 0.2)
print(f"distance={result.distance:.6g}", f"magnification={result.magnification:.6g}")
```

```text
distance=0.2 magnification=-1
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `matrix_from_cardinal(power: float, front_principal_point: float, back_principal_point: float, index_in: float, index_out: float) -> RayMatrix`

The `matrix_from_cardinal_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `float` | 1/length | System power. Zero has no finite result. | Finite. |
| `front_principal_point` | `float` | length | place of the front principal point, in your length unit. Finite. | Finite. |
| `back_principal_point` | `float` | length | place of the back principal point, in the same unit. Finite. | Finite. |
| `index_in` | `float` | none | index in front. Finite and above 0. | Finite and above 0. |
| `index_out` | `float` | none | index behind. Finite and above 0. | Finite and above 0. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The power is zero or a result is not finite. Use nonzero power and smaller values.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.matrix_from_cardinal(10.0, 0.0, 0.0, 1.0, 1.0)
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=1 b=-0 c=-10 d=1
```

**Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `round_trip_stability(m: RayMatrix) -> float`

The `round_trip_stability_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the matrix of one full round trip. All elements are finite. | All fields finite. |

**Result:** `float`, no unit. The half trace (a + d) / 2. Its absolute value is below 1 for each successful call.

Supply a round-trip matrix with determinant 1 in one medium. The function does not check this condition.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The absolute half trace is at least 1, or b is zero. Supply a stable round-trip matrix with nonzero b.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.round_trip_stability(rp.RayMatrix(0.0, 0.2, -5.0, 0.0))
print(f"{result:.6g}")
```

```text
0
```

**Method:** Half of the sum of A and D of the round trip matrix.

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `round_trip_q(m: RayMatrix) -> Complex`

The `round_trip_q_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the matrix of one full round trip. All elements are finite. | All fields finite. |

**Result:** `Complex`. The q parameter of the repeating beam, a complex number.

The [q fields](#transform_q) are `re` and `im`, both in length units.

Supply a round-trip matrix with determinant 1 in one medium. The function does not check this condition.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The absolute half trace is at least 1, b is zero, or no finite mode with positive imaginary part exists. Change the cavity matrix.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.round_trip_q(rp.RayMatrix(0.0, 0.2, -5.0, 0.0))
print(f"re={result.re:.6g}", f"im={result.im:.6g}")
```

```text
re=0 im=0.2
```

**Method:** The q law is set equal to q, and the result is solved for q.

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `round_trip_gouy(m: RayMatrix) -> float`

The `round_trip_gouy_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix` | field units | the matrix of one full round trip. All elements are finite. | All fields finite. |

**Result:** `float`. The phase, in radians.

Supply a round-trip matrix with determinant 1 in one medium. The function does not check this condition.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The absolute half trace is at least 1, or b is zero. Supply a stable round-trip matrix with nonzero b.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.round_trip_gouy(rp.RayMatrix(0.0, 0.2, -5.0, 0.0))
print(f"{result:.6g}")
```

```text
1.5708
```

**Method:** The phase comes from the half trace, with the branch chosen by the sign of b; negative b gives 2 pi minus the principal phase.

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `mirror_spot_radii(length: float, curvature_1: float, curvature_2: float, wavelength: float) -> tuple[float, float]`

The `mirror_spot_radii_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `float` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite and above 0. |
| `curvature_1` | `float` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature_2` | `float` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `float` | length | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite and above 0. |

**Result:** `tuple[float, float]`, both in length units. Two radii: on the first mirror and on the second mirror.

Stability requires 0 < g1*g2 < 1. The symmetric confocal case g1 = g2 = 0 is also accepted.
Other boundary cases fail. Curvature is positive for a concave mirror.
For a medium with index n, give vacuum wavelength / n as `wavelength`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The cavity is unstable or the result is not finite. Change the mirror spacing or curvatures.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.mirror_spot_radii(0.2, 2.0, 2.0, 633e-9)
print(f"{result[0]:.6g}", f"{result[1]:.6g}")
```

```text
0.000224438 0.000224438
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `mode_matching_distances(waist_in: float, waist_out: float, focal_length: float, wavelength: float, index: float) -> tuple[float, float]`

The `mode_matching_distances_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waist_in` | `float` | length | radius of the first waist, in your length unit. Above 0. | Finite and above 0. |
| `waist_out` | `float` | length | radius of the wanted waist, in the same unit. Above 0. | Finite and above 0. |
| `focal_length` | `float` | length | focal length of the lens, in the same unit. Above 0. | Finite and above 0. |
| `wavelength` | `float` | length | vacuum wavelength, in the same unit. Above 0. | Finite and above 0. |
| `index` | `float` | none | refractive index. Above 0. | Finite and above 0. |

**Result:** `tuple[float, float]`, both in length units. Two distances: from the first waist to the lens, and from the lens to the new waist.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): The focal length is below pi * index * waist_in * waist_out / wavelength, or a result is not finite. Use a longer focal length or change the waists.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.mode_matching_distances(1e-4, 2e-4, 0.2, 633e-9, 1.0)
print(f"{result[0]:.6g}", f"{result[1]:.6g}")
```

```text
0.286815 0.54726
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `system_matrix(elements: Sequence[RayMatrix]) -> RayMatrix`

The `system_matrix_f32` form has the same signature and result type.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `Sequence[RayMatrix]` | field units | a list of matrices in the order that the light meets them. Each element is finite. | Finite matrix fields; an empty sequence gives the identity matrix. |

**Result:** `RayMatrix`. A ray matrix.

The [matrix fields](#propagation) give the units of `a`, `b`, `c` and `d`.

**Errors:**

- `InvalidInputError` (`ValueError`): an input breaks a limit in the table. Correct the named input.
- `NoValueError` (`ArithmeticError`): A result is not finite in the chosen number type. Check values near zero and very large values. Use the unsuffixed form for a wider range.
- The shared [error rules](#errors) also apply to argument types and unexpected failures.

**Example:** Lengths are in metres.

```python
import pyrmathparaxial as rp

result = rp.system_matrix([rp.thin_lens(0.1), rp.propagation(0.1)])
print(f"a={result.a:.6g}", f"b={result.b:.6g}", f"c={result.c:.6g}", f"d={result.d:.6g}")
```

```text
a=0 b=0.1 c=-10 d=1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

## Errors

A failed calculation raises a subclass of `ParaxialError`:

- `InvalidInputError`: an input is invalid. It is also a `ValueError`.
- `NoValueError`: the inputs have no finite result. It is also an `ArithmeticError`.
- `NullPointerError`: an internal call has a missing value.
- `PanicError`: an internal calculation stopped unexpectedly.
- `UnknownError`: the core had an unknown failure.

`ErrorKind` is an integer enum: `INVALID_INPUT=1`, `NO_VALUE=2`, `NULL_POINTER=3`, `PANIC=4`, `UNKNOWN_ERROR=5`.
Each `ParaxialError` has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
It also has `expected`, `found`, `index`, `expected_value` and `found_value`, which can be `None`.
A wrong argument type or signature can raise a standard exception, for example `TypeError`.
`LibraryNotFoundError` means that the package could not load a required component. It is an `OSError`, not a `ParaxialError`.

The three unexpected failure classes above have built-in base class `Exception`.
They are `NullPointerError`, `PanicError` and `UnknownError`.
If one occurs, report the call and the exception through the issues page.
For `TypeError`, check argument names, count and types.
For `LibraryNotFoundError`, reinstall a wheel for your Python version and platform.

```python
import pyrmathparaxial as rp

try:
    rp.thin_lens(0.0)
except rp.ParaxialError as error:
    print(error.kind_name)
    print(error.name)
    print(error.reason)
    print(f"position: {error.position}")
    print(f"expected: {error.expected}, found: {error.found}")
    print(f"index: {error.index}")
    print(f"expected_value: {error.expected_value}, found_value: {error.found_value}")
```

```text
invalid_input
focal_length
must not be 0
position: 0
expected: None, found: None
index: None
expected_value: None, found_value: None
```

`position` is the zero-based argument position when available.
`name` identifies the input field. `reason` explains the failure.
`status` is the integer error code. `kind` and `kind_name` identify the error category.
Optional comparison fields are `None` when no comparison is available.

## Number types

Give numbers as Python `float` or `int`.
The unsuffixed functions calculate in f64 (64-bit floating point).
The `_f32` functions round inputs to f32 (32-bit floating point) before calculation.
f32 has fewer digits and a smaller range than f64.
Both forms return Python floats or the same immutable dataclass types.
An immutable object has fields that you cannot change after construction.
The types are `RayMatrix`, `Ray`, `Complex`, `Waist`, `Image`, `CardinalPoints` and `SeidelSums`.
`Sequence` in a signature means an ordered collection, such as a list or tuple.
Every numeric input and every numeric field must be finite. This excludes NaN and infinity.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/validation-report.json) covers 25 functions of the Rust core.
It has 1,335 f64 rows (199 error rows) and 1,324 f32 rows (204 error rows).
The tests compare successful results with mpmath at 60 digits.
numpy float64 gives a second check for 938 f64 rows and 934 f32 rows.
The bound is |y − o| ≤ 16 eps scale, where y is the result and o is the reference.
The value of eps is 2⁻⁵² for f64 and 2⁻²³ for f32. The scale includes input sensitivity: how much the answer changes when an input changes.
The largest measured errors use 92.7 percent of that bound for f64 and 77.0 percent for f32.
They are 0.927 and 0.770 times the bound, respectively.
These are results for the tested inputs. They do not guarantee a uniform relative error.

## Release notes

### Unreleased

- Plain-language pages for the library and each function.
- Links to the languages that are under construction.

### 0.1.1 (2026-12-10)

- First PyPI release of `pyrmathparaxial`.
- Python calls the same optics functions as the core library.

Read the full [changelog](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Report a problem or ask for help on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
