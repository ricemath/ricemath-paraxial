# ricemath_paraxial for Ada

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`ricemath_paraxial` is the Ada 2022 port of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `Thin_Lens_Image` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a result or a clear error.

The library has 42 functions in six packages, and five mode functions in the package `Modes`. It works with `Float` and with `Long_Float`.
The batch functions and the cavity functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, g_parameter, cavity_waist, mirror_spot_radii, gouy_phase_one_pass, round_trip_stability, round_trip_q, round_trip_gouy, rayleigh_range_u, rayleigh_range_propagate, beam_radius_u, beam_radius_propagate, wavefront_curvature_u, wavefront_curvature_propagate, gouy_phase_u, gouy_phase_propagate, divergence_half_angle_u, divergence_half_angle_propagate, waist_from_beam_u, waist_from_beam_propagate, rayleigh_range_m2_u, rayleigh_range_m2_propagate, divergence_half_angle_m2_u, divergence_half_angle_m2_propagate, gouy_phase_hermite_gauss_u, gouy_phase_hermite_gauss_propagate, gouy_phase_laguerre_gauss_u, gouy_phase_laguerre_gauss_propagate, thick_lens_matrix_u, thick_lens_matrix_propagate, thick_lens_focal_length_u, thick_lens_focal_length_propagate, thin_lens_image_u, thin_lens_image_propagate, abbe_number_u, abbe_number_propagate, partial_dispersion_u, partial_dispersion_propagate, axial_colour_u, axial_colour_propagate, achromat_powers_u, achromat_powers_propagate, waist_after_system_u, waist_after_system_propagate, mode_matching_distances_u, mode_matching_distances_propagate, system_image_u, system_image_propagate, cardinal_points_u, cardinal_points_propagate, matrix_from_cardinal_u, matrix_from_cardinal_propagate, g_parameter_u, g_parameter_propagate, gouy_phase_one_pass_u, gouy_phase_one_pass_propagate, cavity_waist_u, cavity_waist_propagate, mirror_spot_radii_u, mirror_spot_radii_propagate, secondary_spectrum_u, secondary_spectrum_propagate, propagation_u, propagation_propagate, thin_lens_u, thin_lens_propagate, curved_mirror_u, curved_mirror_propagate, curved_interface_u, curved_interface_propagate, grin_medium_u, grin_medium_propagate, real_refract_u, real_refract_propagate, compose_u, compose_propagate, determinant_u, determinant_propagate, matrix_power_u, matrix_power_propagate, trace_ray_u, trace_ray_propagate, transform_q_u, transform_q_propagate, mode_overlap_u, mode_overlap_propagate, round_trip_q_u, round_trip_q_propagate, round_trip_gouy_u, round_trip_gouy_propagate, round_trip_stability_u, round_trip_stability_propagate, real_transfer_u, real_transfer_propagate, surface_seidel_u, surface_seidel_propagate, stop_shift_seidel_u, stop_shift_seidel_propagate, thin_lens_seidel_u, thin_lens_seidel_propagate, best_form_shape_u, best_form_shape_propagate

## Install

The library is not in the Alire index yet. Make a copy of this repository. Then use Alire and run this command in your crate. The crate name is the name in `ada/alire.toml`. Replace `<path of the copy>` with the folder of your copy:

```sh
alr with ricemath_paraxial --use=<path of the copy>/ada
```

Or use the project file in `ada/` with GNAT and `gprbuild`:

```sh
gprbuild -P ada/ricemath_paraxial.gpr
```

Then add `with "ricemath_paraxial";` to your project file. Use Ada 2022 (`-gnat2022`).

## How to call the functions

Each package is generic. Instantiate `Real_Types` once, then each package that you need.
The ready-made instances are `Ricemath_Paraxial.Single` (for `Float`) and `Ricemath_Paraxial.Double` (for `Long_Float`).

```ada
package T renames Ricemath_Paraxial.Double;
package Lens is new Ricemath_Paraxial.Lens (Long_Float, T);
```

Write a name in Title_Case with underscores: the Rust function `thin_lens_image` is `Thin_Lens_Image`.
Records are `Ray_Matrix (A, B, C, D)`, `Ray (Height, Slope)`, `Complex (Re, Im)`, `Waist (Radius, Position)`, `Image (Distance, Magnification)`, `Cardinal_Points` and `Seidel_Sums`.

## Errors

Each function gives a `Result` record.
Read `Value` only when `Success` is `True`. Otherwise read `Failure`.
`Failure.Kind` is `Invalid_Input` or `No_Value`.
`Invalid_Input` has a `Name` field with the input name, for example `focal_length`, and a `Reason` field.
`No_Value` has a `Reason` field only.
`Display (Failure)` gives one line of text, for example `invalid input distance: must be finite`.
The functions raise no exception for a bad input.

## Example

The program in `ada/examples/paraxial_example.adb` uses six functions and one error case.
The function `Report` of the package `Paraxial_Example` gives the output.
A test of the repository keeps the code and the output below equal to these files.

<!-- source of ada/examples/paraxial_example.adb -->
```ada
with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Paraxial; use Ricemath_Paraxial;
with Ricemath_Paraxial.Beam;
with Ricemath_Paraxial.Gaussian;
with Ricemath_Paraxial.Lens;
with Ricemath_Paraxial.Matrix;
with Ricemath_Paraxial.Modes;

package body Paraxial_Example
  with SPARK_Mode => Off
is
   package T renames Double;
   package Lens is new Ricemath_Paraxial.Lens (Long_Float, T);
   package Gauss is new Ricemath_Paraxial.Gaussian (Long_Float, T);
   package Beam is new Ricemath_Paraxial.Beam (Long_Float, T);
   package Matrix is new Ricemath_Paraxial.Matrix (Long_Float, T);
   package Modes is new Ricemath_Paraxial.Modes (Long_Float, T);

   function Num (Item : Long_Float) return String;
   function Num (Item : Long_Float) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, Item, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Num;

   function Report return String is
      LF      : constant Character := Ada.Characters.Latin_1.LF;
      Image   : constant Lens.Image_Results.Result :=
        Lens.Thin_Lens_Image (0.1, 0.2);
      Range_Z : constant Gauss.Scalar_Results.Result :=
        Gauss.Rayleigh_Range (0.001, 0.000_001, 1.0);
      Mirror  : constant Matrix.Matrix_Results.Result :=
        Matrix.Thin_Lens (-0.1);
      Q       : constant Beam.Complex_Results.Result :=
        Beam.Transform_Q ((1.0, 0.0, -10.0, 1.0), (0.0, 1.0));
      Mode    : constant Modes.Complex_Results.Result :=
        Modes.Hermite_Gauss_Amplitude
          (1, 0, 0.0005, 0.0, 0.0, 0.001, 0.000_001, 1.0);
      Bad     : constant Matrix.Matrix_Results.Result :=
        Matrix.Propagation (T.NaN);
      Text    : constant String :=
        "image distance: "
        & Num (Image.Value.Distance)
        & LF
        & "magnification: "
        & Num (Image.Value.Magnification)
        & LF
        & "rayleigh range: "
        & Num (Range_Z.Value)
        & LF
        & "thin lens C: "
        & Num (Mirror.Value.C)
        & LF
        & "q: "
        & Num (Q.Value.Re)
        & " "
        & Num (Q.Value.Im)
        & LF
        & "mode field: "
        & Num (Mode.Value.Re)
        & " "
        & Num (Mode.Value.Im)
        & LF;
   begin
      if Bad.Success then
         return Text & "no error" & LF;
      end if;
      return Text & "error: " & Display (Bad.Failure) & LF;
   end Report;
end Paraxial_Example;
```

<!-- expected output of ada/examples/paraxial_example.adb -->
```text
image distance: 0.2000
magnification: -1.0000
rayleigh range: 3.1416
thin lens C: 10.0000
q: -0.0990 0.0099
mode field: 621.3931 0.0000
error: invalid input distance: must be finite
```

## Ray matrices

### Propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Ada call:** `function Propagation (Distance : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `distance` is NaN (not a number) or infinite.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Propagation
  (0.1);
```

### Thin_Lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Ada call:** `function Thin_Lens (Focal_Length : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `focal_length` is 0, NaN or infinite.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Thin_Lens
  (0.1);
```

### Curved_Mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Ada call:** `function Curved_Mirror (Curvature : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `curvature` is NaN or infinite.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Curved_Mirror
  (0.05);
```

### Curved_Interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Ada call:** `function Curved_Interface (Curvature, Index_Before, Index_After : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `curvature` is not finite, or an index is not finite or is not above 0.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Curved_Interface
  (0.02, 1.0, 1.5);
```

### Compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Ada call:** `function Compose (Second, First : Types.Ray_Matrix) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an element is not finite, or the result is too large for the number type.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Compose
  ((1.0, 0.1, 0.0, 1.0), (1.0, 0.0, -10.0, 1.0));
```

### Grin_Medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Ada call:** `function Grin_Medium (Length, Gradient : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, or the result is too large for the number type.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Grin_Medium
  (0.1, 4.0);
```

### Matrix_Power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Ada call:** `function Matrix_Power (M : Types.Ray_Matrix; N : Interfaces.Unsigned_32) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an element of `m` is not finite, or a product is too large for the number type.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.Matrix_Power
  ((1.0, 0.1, 0.0, 1.0), 3);
```

### System_Matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Ada call:** `function System_Matrix (Elements : Matrix_Array) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix. The type is `Matrix.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an element is not finite, or a product is too large for the number type.

**Example:**

```ada
R : constant Matrix.Matrix_Results.Result := Matrix.System_Matrix
  ([(1.0, 0.1, 0.0, 1.0), (1.0, 0.0, -10.0, 1.0)]);
```

### Trace_Ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Ada call:** `function Trace_Ray (M : Types.Ray_Matrix; R : Types.Ray) return Ray_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in radians. Both are finite.

**Result:** A ray with the new height and slope. The type is `Matrix.Ray_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: the matrix or the ray is not finite, or the result is too large for the number type.

**Example:**

```ada
R : constant Matrix.Ray_Results.Result := Matrix.Trace_Ray
  ((1.0, 0.0, -10.0, 1.0), (0.01, 0.0));
```

### Real_Refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Ada call:** `function Real_Refract (Curvature, Index_Before, Index_After : Real; R : Types.Ray) return Ray_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface. The type is `Matrix.Ray_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

**Example:**

```ada
R : constant Matrix.Ray_Results.Result := Matrix.Real_Refract
  (0.02, 1.0, 1.5, (0.01, 0.0));
```

### Real_Transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Ada call:** `function Real_Transfer (Distance : Real; R : Types.Ray) return Ray_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap. The type is `Matrix.Ray_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, or the result is too large for the number type.

**Example:**

```ada
R : constant Matrix.Ray_Results.Result := Matrix.Real_Transfer
  (0.1, (0.01, 0.05));
```

### Determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Ada call:** `function Determinant (M : Types.Ray_Matrix) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Matrix`.

**Inputs and units:** `m`: a matrix with finite elements.

**Result:** One number. The type is `Matrix.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an element is not finite, or the result is too large for the number type.

**Example:**

```ada
R : constant Matrix.Scalar_Results.Result := Matrix.Determinant
  ((1.0, 0.0, -10.0, 1.0));
```

## Gaussian beams

### Rayleigh_Range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Ada call:** `function Rayleigh_Range (W, Lambda, N : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0, or the result is too large for the number type.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Rayleigh_Range
  (0.001, 0.000_001, 1.0);
```

### Beam_Radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Ada call:** `function Beam_Radius (W, ZR, Z : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Beam_Radius
  (0.001, 3.14, 1.0);
```

### Wavefront_Curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Ada call:** `function Wavefront_Curvature (ZR, Z : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Wavefront_Curvature
  (3.14, 1.0);
```

### Gouy_Phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Ada call:** `function Gouy_Phase (ZR, Z : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `rayleigh_range` is not finite or not above 0, or `z` is not finite.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Gouy_Phase
  (3.14, 1.0);
```

### Divergence_Half_Angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Ada call:** `function Divergence_Half_Angle (W, Lambda, N : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Divergence_Half_Angle
  (0.001, 0.000_001, 1.0);
```

### Waist_From_Beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Ada call:** `function Waist_From_Beam (W, C, Lambda, N : Real) return Waist_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place. The type is `Gauss.Waist_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0 where it must be, or the result is too large.

**Example:**

```ada
R : constant Gauss.Waist_Results.Result := Gauss.Waist_From_Beam
  (0.002, 0.5, 0.000_001, 1.0);
```

### Rayleigh_Range_M2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Ada call:** `function Rayleigh_Range_M2 (W, Lambda, N, M2 : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0, or `m2` is below 1.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Rayleigh_Range_M2
  (0.001, 0.000_001, 1.0, 1.5);
```

### Divergence_Half_Angle_M2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Ada call:** `function Divergence_Half_Angle_M2 (W, Lambda, N, M2 : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0, or `m2` is below 1.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Divergence_Half_Angle_M2
  (0.001, 0.000_001, 1.0, 1.5);
```

### Gouy_Phase_Hermite_Gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Ada call:** `function Gouy_Phase_Hermite_Gauss (ZR, Z : Real; M, N : Interfaces.Unsigned_32) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Gouy_Phase_Hermite_Gauss
  (3.14, 1.0, 1, 2);
```

### Gouy_Phase_Laguerre_Gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Ada call:** `function Gouy_Phase_Laguerre_Gauss (ZR, Z : Real; P : Interfaces.Unsigned_32; L : Interfaces.Integer_32) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Gaussian`.

**Inputs and units:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians. The type is `Gauss.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

**Example:**

```ada
R : constant Gauss.Scalar_Results.Result := Gauss.Gouy_Phase_Laguerre_Gauss
  (3.14, 1.0, 1, -2);
```

## Cavities and round trips

These functions are in the generic package `Ricemath_Paraxial.Cavity`. Ada has no forms with an uncertainty for them yet; the other Ada functions follow in a later change. The C names `g_parameter`, `cavity_waist`, `mirror_spot_radii`, `gouy_phase_one_pass`, `round_trip_stability`, `round_trip_q` and `round_trip_gouy` are the same names in Ada with capital letters and an underscore between the words.

### G_Parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Ada call:** `function G_Parameter (Length, Curvature : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `length`: mirror distance, in your length unit. Finite and above 0. `curvature`: inverse of the mirror radius, per length unit. Finite.

**Result:** The number 1 - length * curvature, without unit.

**Errors:** `Invalid_Input` or `No_Value`. It fails when `length` is not above 0 or `curvature` is not finite.

**Example:**

```ada
R : constant Cav.Scalar_Results.Result := Cav.G_Parameter (1.0, 0.5);
--  R.Value = 5.00000000000000E-01
```

### Cavity_Waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Ada call:** `function Cavity_Waist (Length, Curvature_1, Curvature_2, Wavelength : Real) return Waist_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `length`, `wavelength`: your length unit, above 0. `curvature_1`, `curvature_2`: inverse mirror radii, finite.

**Result:** A record `Radius`, `Position` (the place is measured from mirror 1), in your length unit.

**Errors:** `Invalid_Input` or `No_Value`. `No_Value` means the cavity is not stable. It fails with `Invalid_Input` when an input is out of range.

**Example:**

```ada
R : constant Cav.Waist_Results.Result := Cav.Cavity_Waist
  (1.0, 0.0, 0.5, 1.064e-06);
--  R.Value.Radius = 5.81963674896942E-04, R.Value.Position = 0.0
```

### Mirror_Spot_Radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Ada call:** `function Mirror_Spot_Radii (Length, Curvature_1, Curvature_2, Wavelength : Real) return Spot_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** Same as `Cavity_Waist`.

**Result:** A record `Mirror_1`, `Mirror_2`, in your length unit.

**Errors:** `Invalid_Input` or `No_Value`. `No_Value` means the cavity is not stable.

**Example:**

```ada
R : constant Cav.Spot_Results.Result := Cav.Mirror_Spot_Radii
  (1.0, 0.0, 0.5, 1.064e-06);
--  R.Value.Mirror_1 = 5.81963674896942E-04
--  R.Value.Mirror_2 = 8.23020921847742E-04
```

### Gouy_Phase_One_Pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Ada call:** `function Gouy_Phase_One_Pass (Length, Curvature_1, Curvature_2 : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `length`: above 0. `curvature_1`, `curvature_2`: finite.

**Result:** The phase in radians.

**Errors:** `Invalid_Input` or `No_Value`. `No_Value` means the cavity is not stable.

**Example:**

```ada
R : constant Cav.Scalar_Results.Result := Cav.Gouy_Phase_One_Pass
  (1.0, 0.0, 0.5);
--  R.Value = 7.85398163397448E-01
```

### Round_Trip_Stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Ada call:** `function Round_Trip_Stability (M : Types.Ray_Matrix) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `m`: a ray matrix with finite elements.

**Result:** (A + D) / 2, without unit.

**Errors:** `Invalid_Input` or `No_Value`. `No_Value` when the size is 1 or more or `B` is 0.

**Example:**

```ada
R : constant Cav.Scalar_Results.Result := Cav.Round_Trip_Stability
  ((0.0, 1.0, -1.0, -1.0));
--  R.Value = -5.00000000000000E-01
```

### Round_Trip_Q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Ada call:** `function Round_Trip_Q (M : Types.Ray_Matrix) return Complex_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `m`: as for `Round_Trip_Stability`.

**Result:** A record `Re`, `Im` in your length unit; `Im` is above 0.

**Errors:** `Invalid_Input` or `No_Value`. As `Round_Trip_Stability`; also `No_Value` when `Im` is not representable.

**Example:**

```ada
R : constant Cav.Complex_Results.Result := Cav.Round_Trip_Q
  ((0.0, 1.0, -1.0, -1.0));
--  R.Value.Re = -5.00000000000000E-01, R.Value.Im = 8.66025403784439E-01
```

### Round_Trip_Gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Ada call:** `function Round_Trip_Gouy (M : Types.Ray_Matrix) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Cavity`.

**Inputs and units:** `m`: as for `Round_Trip_Stability`.

**Result:** The phase in radians, between 0 and 2 pi.

**Errors:** `Invalid_Input` or `No_Value`. As `Round_Trip_Stability`.

**Example:**

```ada
R : constant Cav.Scalar_Results.Result := Cav.Round_Trip_Gouy
  ((0.0, 1.0, -1.0, -1.0));
--  R.Value = 2.09439510239320E+00
```

## Beams through systems

### Transform_Q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Ada call:** `function Transform_Q (M : Types.Ray_Matrix; Q : Types.Complex) return Complex_Results.Result;` in the package `Ricemath_Paraxial.Beam`.

**Inputs and units:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system. The type is `Beam.Complex_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an element of `m` or a part of `q` is not finite, or the result has no finite value.

**Example:**

```ada
R : constant Beam.Complex_Results.Result := Beam.Transform_Q
  ((1.0, 0.0, -10.0, 1.0), (0.0, 1.0));
```

### Waist_After_System

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Ada call:** `function Waist_After_System (M : Types.Ray_Matrix; W : Types.Waist; Wavelength, Index_In, Index_Out : Real) return Waist_Results.Result;` in the package `Ricemath_Paraxial.Beam`.

**Inputs and units:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position. The type is `Beam.Waist_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0 where it must be, or the result has no finite value.

**Example:**

```ada
R : constant Beam.Waist_Results.Result := Beam.Waist_After_System
  ((1.0, 0.5, 0.0, 1.0), (0.001, 0.0), 0.000_001, 1.0, 1.0);
```

### Mode_Overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Ada call:** `function Mode_Overlap (Q1, Q2 : Types.Complex) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Beam`.

**Inputs and units:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit. The type is `Beam.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: `q1` or `q2` is not valid, or the result is too large.

**Example:**

```ada
R : constant Beam.Scalar_Results.Result := Beam.Mode_Overlap
  ((0.0, 1.0), (0.1, 1.2));
```

### Mode_Matching_Distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Ada call:** `function Mode_Matching_Distances (Waist_In, Waist_Out, Focal_Length, Wavelength, Index : Real) return Distance_Results.Result;` in the package `Ricemath_Paraxial.Beam`.

**Inputs and units:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist. The type is `Beam.Distance_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

**Example:**

```ada
R : constant Beam.Distance_Results.Result := Beam.Mode_Matching_Distances
  (0.001, 0.002, 0.5, 0.000_001, 1.0);
```

## Lenses

### Thick_Lens_Matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Ada call:** `function Thick_Lens_Matrix (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix. The type is `Lens.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, or an element of the result is too large.

**Example:**

```ada
R : constant Lens.Matrix_Results.Result := Lens.Thick_Lens_Matrix
  (0.02, -0.02, 0.005, 1.5, 1.0);
```

### Thick_Lens_Focal_Length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Ada call:** `function Thick_Lens_Focal_Length (Curvature_1, Curvature_2, Thickness, Lens_Index, Medium_Index : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit. The type is `Lens.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite.

**Example:**

```ada
R : constant Lens.Scalar_Results.Result := Lens.Thick_Lens_Focal_Length
  (0.02, -0.02, 0.005, 1.5, 1.0);
```

### Thin_Lens_Image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Ada call:** `function Thin_Lens_Image (Focal_Length, Object_Distance : Real) return Image_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification. The type is `Lens.Image_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

**Example:**

```ada
R : constant Lens.Image_Results.Result := Lens.Thin_Lens_Image
  (0.1, 0.2);
```

### Abbe_Number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Ada call:** `function Abbe_Number (Index_D, Index_F, Index_C : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread. The type is `Lens.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Example:**

```ada
R : constant Lens.Scalar_Results.Result := Lens.Abbe_Number
  (1.5168, 1.5224, 1.5143);
```

### Partial_Dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Ada call:** `function Partial_Dispersion (Index_Short, Index_Long, Index_F, Index_C : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit. The type is `Lens.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an index is not valid, `index_f` equals `index_c`, or the result is not finite.

**Example:**

```ada
R : constant Lens.Scalar_Results.Result := Lens.Partial_Dispersion
  (1.5224, 1.5168, 1.5224, 1.5143);
```

### Axial_Colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Ada call:** `function Axial_Colour (Focal_Length, Abbe : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit. The type is `Lens.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is 0, or the result is not finite.

**Example:**

```ada
R : constant Lens.Scalar_Results.Result := Lens.Axial_Colour
  (0.1, 64.0);
```

### Achromat_Powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Ada call:** `function Achromat_Powers (Power, Abbe_1, Abbe_2 : Real) return Power_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens. The type is `Lens.Power_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

**Example:**

```ada
R : constant Lens.Power_Results.Result := Lens.Achromat_Powers
  (10.0, 64.0, 36.0);
```

### Secondary_Spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Ada call:** `function Secondary_Spectrum (Focal_Length, Partial_1, Abbe_1, Partial_2, Abbe_2 : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Lens`.

**Inputs and units:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit. The type is `Lens.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, the two Abbe numbers are equal, or the result is not finite.

**Example:**

```ada
R : constant Lens.Scalar_Results.Result := Lens.Secondary_Spectrum
  (0.1, 0.30, 64.0, 0.28, 36.0);
```

## Laser modes

The package `Ricemath_Paraxial.Modes` has the five functions below. Each is a generic package over `Real` and `Types`, like the other packages. A field is a `Types.Complex` record with `Re` and `Im`. The field has the unit 1 per length and the total power over a plane is 1. The time factor is exp(-i k z) with the plane wave left out, so the Gouy phase is plus. Each function checks its inputs first and gives `Invalid_Input` with the input name, or `No_Value` when the result is not finite. The orders are `Interfaces.Unsigned_32` (`Interfaces.Integer_32` for `L` of a Laguerre-Gauss mode) and at most `Max_Order` = 10000. The inputs `Waist_Radius`, `Wavelength` and `Index` are finite and above 0. The calls are checked against the reference file `tests/data/modes.tsv` in the test suite. The example above calls `Hermite_Gauss_Amplitude`.

### Hermite_Gauss_Amplitude

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Ada call:** `function Hermite_Gauss_Amplitude (L, M : Interfaces.Unsigned_32; X, Y, Z, Waist_Radius, Wavelength, Index : Real) return Complex_Results.Result;`

**Result:** The real and imaginary part, in 1 per length unit.

### Hermite_Gauss_Intensity

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Ada call:** `function Hermite_Gauss_Intensity (L, M : Interfaces.Unsigned_32; X, Y, Z, Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result;`

**Result:** The intensity, in 1 per length unit squared.

### Laguerre_Gauss_Amplitude

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Ada call:** `function Laguerre_Gauss_Amplitude (P : Interfaces.Unsigned_32; L : Interfaces.Integer_32; R, Phi, Z, Waist_Radius, Wavelength, Index : Real) return Complex_Results.Result;`

**Result:** The real and imaginary part, in 1 per length unit.

### Laguerre_Gauss_Intensity

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Ada call:** `function Laguerre_Gauss_Intensity (P : Interfaces.Unsigned_32; L : Interfaces.Integer_32; R, Phi, Z, Waist_Radius, Wavelength, Index : Real) return Scalar_Results.Result;`

**Result:** The intensity, in 1 per length unit squared.

### Elliptical_Gauss_Amplitude

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Ada call:** `function Elliptical_Gauss_Amplitude (X, Y, Z, Waist_X, Waist_Y, Z0_X, Z0_Y, Wavelength, Index : Real) return Complex_Results.Result;`

**Result:** The real and imaginary part, in 1 per length unit. `Z0_X` and `Z0_Y` are the focus positions and are finite.

## Focal, principal and nodal points

### Cardinal_Points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Ada call:** `function Cardinal_Points (M : Types.Ray_Matrix; Index_In, Index_Out : Real) return Cardinal_Results.Result;` in the package `Ricemath_Paraxial.Cardinal`.

**Inputs and units:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and nodal points. The type is `Cardinal.Cardinal_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, or the system has no power (an afocal system has no finite points).

**Example:**

```ada
R : constant Cardinal.Cardinal_Results.Result := Cardinal.Cardinal_Points
  ((1.0, 0.0, -10.0, 1.0), 1.0, 1.0);
```

### System_Image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Ada call:** `function System_Image (M : Types.Ray_Matrix; Object_Distance : Real) return Image_Results.Result;` in the package `Ricemath_Paraxial.Cardinal`.

**Inputs and units:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification. The type is `Cardinal.Image_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, or the image is at infinity.

**Example:**

```ada
R : constant Cardinal.Image_Results.Result := Cardinal.System_Image
  ((1.0, 0.0, -10.0, 1.0), 0.5);
```

### Matrix_From_Cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Ada call:** `function Matrix_From_Cardinal (Power, Front_Principal_Point, Back_Principal_Point, Index_In, Index_Out : Real) return Matrix_Results.Result;` in the package `Ricemath_Paraxial.Cardinal`.

**Inputs and units:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix. The type is `Cardinal.Matrix_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, the power is 0, or a result is not finite.

**Example:**

```ada
R : constant Cardinal.Matrix_Results.Result := Cardinal.Matrix_From_Cardinal
  (10.0, 0.0, 0.0, 1.0, 1.0);
```

## Seidel aberrations

### Surface_Seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Ada call:** `function Surface_Seidel (Curvature, Index_Before, Index_After : Real; Marginal, Chief : Types.Ray) return Seidel_Results.Result;` in the package `Ricemath_Paraxial.Seidel`.

**Inputs and units:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface. The type is `Seidel.Seidel_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, an index is not above 0, or a sum is not finite.

**Example:**

```ada
R : constant Seidel.Seidel_Results.Result := Seidel.Surface_Seidel
  (0.02, 1.0, 1.5, (0.02, -0.03), (0.01, 0.04));
```

### System_Seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Ada call:** `function System_Seidel (Curvatures, Indices, Gaps : Real_Array; Marginal, Chief : Types.Ray) return Seidel_Results.Result;` in the package `Ricemath_Paraxial.Seidel`.

**Inputs and units:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system. The type is `Seidel.Seidel_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

**Example:**

```ada
R : constant Seidel.Seidel_Results.Result := Seidel.System_Seidel
  ([0.02, -0.02], [1.0, 1.5, 1.0], [0.005], (0.02, -0.03), (0.01, 0.04));
```

### Stop_Shift_Seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Ada call:** `function Stop_Shift_Seidel (Sums : Types.Seidel_Sums; E : Real) return Seidel_Results.Result;` in the package `Ricemath_Paraxial.Seidel`.

**Inputs and units:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place. The type is `Seidel.Seidel_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, or a result is not finite.

**Example:**

```ada
R : constant Seidel.Seidel_Results.Result := Seidel.Stop_Shift_Seidel
  ((0.1, 0.2, 0.3, 0.4, 0.5), 0.1);
```

### Thin_Lens_Seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Ada call:** `function Thin_Lens_Seidel (Power, Lens_Index, Shape, Position, Height, Lagrange : Real) return Seidel_Results.Result;` in the package `Ricemath_Paraxial.Seidel`.

**Inputs and units:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens. The type is `Seidel.Seidel_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not valid, or a sum is not finite.

**Example:**

```ada
R : constant Seidel.Seidel_Results.Result := Seidel.Thin_Lens_Seidel
  (10.0, 1.5, 0.0, 0.0, 0.01, 0.01);
```

### Best_Form_Shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Ada call:** `function Best_Form_Shape (Lens_Index, Position : Real) return Scalar_Results.Result;` in the package `Ricemath_Paraxial.Seidel`.

**Inputs and units:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens. The type is `Seidel.Scalar_Results.Result`.

**Errors:** `Invalid_Input` or `No_Value`. It fails when: an input is not finite, `lens_index` is not above 1, or the result is not finite.

**Example:**

```ada
R : constant Seidel.Scalar_Results.Result := Seidel.Best_Form_Shape
  (1.5, 0.0);
```

## Numbers with an uncertainty

This section is for users who want an uncertainty in each input. You can ignore it.
Plain calls do not change: same names, same types, same results, same error text.

These 47 functions have a second form with the same name: `Abbe_Number`, `Achromat_Powers`, `Axial_Colour`, `Beam_Radius`, `Best_Form_Shape`, `Cardinal_Points`, `Cavity_Waist`, `Compose`, `Curved_Interface`, `Curved_Mirror`, `Determinant`, `Divergence_Half_Angle`, `Divergence_Half_Angle_M2`, `G_Parameter`, `Gouy_Phase`, `Gouy_Phase_Hermite_Gauss`, `Gouy_Phase_Laguerre_Gauss`, `Gouy_Phase_One_Pass`, `Grin_Medium`, `Matrix_From_Cardinal`, `Matrix_Power`, `Mirror_Spot_Radii`, `Mode_Matching_Distances`, `Mode_Overlap`, `Partial_Dispersion`, `Propagation`, `Rayleigh_Range`, `Rayleigh_Range_M2`, `Real_Refract`, `Real_Transfer`, `Round_Trip_Gouy`, `Round_Trip_Q`, `Round_Trip_Stability`, `Secondary_Spectrum`, `Stop_Shift_Seidel`, `Surface_Seidel`, `System_Image`, `Thick_Lens_Focal_Length`, `Thick_Lens_Matrix`, `Thin_Lens`, `Thin_Lens_Image`, `Thin_Lens_Seidel`, `Trace_Ray`, `Transform_Q`, `Waist_After_System`, `Waist_From_Beam` and `Wavefront_Curvature`.
The second form takes one `U.Measured` value for each input, in the order of the
plain function. A `Measured` value has `Value` and `Std_Dev`. `U` is the package
`M.U` of the instance `M` of `Ricemath_Paraxial.Matrix`.

```ada
   --  Plain call and uncertain call side by side.
   Plain : constant M.Matrix_Results.Result := M.Thin_Lens (0.5);
   Meas  : constant M.U.Matrix_Output := M.Thin_Lens ((0.5, 0.01));
   --  Meas.C.Nominal = Plain.Value.C. Meas.C.Std_Dev is the standard deviation.
   --  Meas.C.Gradient holds the partial derivatives for each input.
```

Two complete programs follow. The first is a plain call. The second gives the
same input with a standard deviation. A test of the repository compiles and runs
both; each ends with exit code 0.

<!-- uncertain example: plain call -->
```ada
with Ada.Text_IO;
with Ricemath_Paraxial;
with Ricemath_Paraxial.Matrix;

procedure Plain_Call is
   package M is new Ricemath_Paraxial.Matrix (Long_Float, Ricemath_Paraxial.Double);
   Plain : constant M.Matrix_Results.Result := M.Thin_Lens (0.5);
begin
   Ada.Text_IO.Put_Line ("plain ok: " & Boolean'Image (Plain.Success));
end Plain_Call;
```

<!-- uncertain example: call with an uncertainty -->
```ada
with Ada.Text_IO;
with Ricemath_Paraxial;
with Ricemath_Paraxial.Matrix;

procedure Uncertain_Call is
   package M is new Ricemath_Paraxial.Matrix (Long_Float, Ricemath_Paraxial.Double);
   Meas : constant M.U.Matrix_Output := M.Thin_Lens ((0.5, 0.01));
begin
   Ada.Text_IO.Put_Line ("std dev of C: " & Long_Float'Image (Meas.C.Std_Dev));
end Uncertain_Call;
```

The result has one `Output` for each output value. `Std_Dev` follows
`Sum(g(i) g(j) u(i) u(j) r(i,j))`, where `g` is the gradient, `u` the standard
deviations and `r` the correlation matrix. Give `r` as the last argument; with no
`r` the inputs are independent. A `Std_Dev` of 0 is an exact input.

Each `Output` has a `Note`. `U.Image (Note)` is empty for no note, or
`near_limit: <input name>` when the nominal value plus or minus 2 standard
deviations leaves the range of that input. A `near_limit` call gives the full
result and raises no exception. `unavailable: <reason>` marks an output with no
value; `U.Value (Output)` then raises `U.Uncertain_Error`. A bad `Std_Dev`
(negative, infinite or NaN), a nominal value outside its range, and a nominal
value within 2 standard deviations of an excluded pole also raise
`U.Uncertain_Error`; the message names the reason.

## Release notes

The newest entry is first.

- **0.1.1 (2026-12-15), repository:** the Ada package is in the repository. It has ray transfer matrices, ray tracing and system matrices. It has Gaussian beam functions, the q law and mode matching. It has thick and thin lens, cardinal point and imaging functions, chromatic functions and Seidel sums. The batch and cavity functions are not in it yet. Build it from a clone, as the Install section shows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
