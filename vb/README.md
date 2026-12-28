# paraxial for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`paraxial` is a library for the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The method `Paraxial.ThinLensImage` tells you where the image forms and how big it is.

This page is for Visual Basic (VB.NET) with .NET 10 or newer.
There is no second package: a Visual Basic program calls the assembly `RiceMath.Paraxial` of the page [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md).
VBA in Office (Excel macros) is not covered here. For Excel use the page [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md).

## Install

You need the .NET 10 SDK or later and a copy of this repository. The assembly is not in a package index. Do these steps:

1. Build the C library: `cargo build --release -p ricemath-paraxial-capi`. This makes `target/release/libricemath_paraxial_capi.so` (`.dylib` on macOS, `ricemath_paraxial_capi.dll` on Windows).
2. Add a project reference to `csharp/src/RiceMath.Paraxial.csproj` in your `.vbproj` file:

```xml
<ItemGroup>
  <ProjectReference Include="path/to/ricemath-paraxial/csharp/src/RiceMath.Paraxial.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_PARAXIAL_LIB` to the full path of the C library file from step 1.

The repository has a working project in `vb/example`. Use `Option Strict On` and `Option Explicit On`, as it does.

## Quick start

This program does three things.
First, it sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres, and prints the new q parameter.
Second, it calls a method with a gap that is not a number, and prints the error.
Third, it calls a method with numbers that have a standard deviation, and prints the result with its standard deviation and its warnings.

```vb
Imports System.Globalization
Imports RiceMath.Paraxial

Module Example
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture

        ' A beam with q parameter i metres goes through a lens with focal length 0.1 metres.
        Dim lens As New RayMatrix(1.0, 0.0, -10.0, 1.0)
        Dim q As Complex = Paraxial.TransformQ(lens, New Complex(0.0, 1.0))
        Console.WriteLine(String.Format(inv, "TransformQ: {0:G10} {1:G10}", q.Re, q.Im))

        ' A gap that is not a number is not valid. The call throws an exception.
        Try
            Paraxial.Propagation(Double.NaN)
        Catch e As ParaxialException
            Console.WriteLine("kind: " & e.Kind.ToString())
            Console.WriteLine("field: " & e.Field & "; reason: " & e.Reason)
            Console.WriteLine("position: " & e.ArgumentPosition.ToString())
            Console.WriteLine("error: " & e.Message)
        End Try

        ' A focal length and a distance with a standard deviation give an image with a standard deviation.
        Dim r As Propagated = Paraxial.ThinLensImage(New Measured(0.1, 0.001), New Measured(0.2, 0.002))
        Console.WriteLine(String.Format(inv, "distance: {0:G6} +- {1:G3}", r.ValueOf("distance"), r.StdDevOf("distance")))
        Console.WriteLine("warnings: [" & String.Join("; ", r.Warnings) & "]")
    End Sub
End Module
```

```text
TransformQ: -0.09900990099 0.009900990099
kind: InvalidInput
field: distance; reason: must be finite
position: 0
error: Propagation: InvalidInput distance: must be finite
distance: 0.2 +- 0.00447
warnings: []
```

## How to read an error

A method throws `ParaxialException` when the C library rejects the input or has no value.
The program does not stop: you can catch the exception with `Try` and `Catch` and go on.
The exception has these parts:

- `Kind`: the error kind, one of `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`.
- `Field`: the name of the input that is not valid.
- `Reason`: a short text that says why.
- `ArgumentPosition`: the place of the argument in the call, counted from 0, or `Nothing`.

The assembly never gives you a status code as a number.

## How to read a result with a standard deviation

A method that takes `Measured` values gives a `Propagated` result. A `Measured` has a value and a standard deviation: `New Measured(0.1, 0.001)`. Use `Measured.Exact(x)` for a number with no standard deviation.
Read an output with `ValueOf("distance")` and `StdDevOf("distance")`.
The note of the result is the list `Warnings`. An empty list means the library has nothing to report.
A warning is a report, not an error: the call still gives a result. A `near_limit` warning says that the input is near a limit of the method.
To read an output that has no value throws a `ParaxialException` with the kind `UnavailableOutput`.
A standard deviation that is negative, infinite or NaN throws a `ParaxialException` with the kind `InvalidStdDev` and the field `std_dev`.
For a correlation matrix, call the methods `...Propagate` of `ParaxialUncertain`. They are described on the page [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md).

## Functions

Each function has two forms.
The `double` form takes `double` arguments and gives `double` results.
The `float` form takes `float` arguments and gives `float` results.
Give a number with a point, such as `1.0`. A whole number such as `1` picks the `float` form.
A result with more than one number is a structure, such as `RayMatrix`. The `float` form has its own struct, such as `RayMatrixF32`.
A list of numbers is a `ReadOnlySpan(Of Double)` or a `ReadOnlySpan(Of Single)`. Visual Basic cannot write that type name in a variable, so give an array: `New RayMatrix() {gap, lens}`.
No function takes a callback, so no exception has to cross a C call.
The method `Paraxial.Version()` gives the version of the C library.

Not callable from Visual Basic: `rm_paraxial_error_kind` (the package reads the error kind itself and gives it as `ParaxialException.Kind`, so a status code never reaches you), `rm_paraxial_error_kind_name` (the name of the kind is the text of the enum constant).


The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, propagation_u, thin_lens_u, curved_mirror_u, curved_interface_u, grin_medium_u, real_transfer_u, real_refract_u, rayleigh_range_u, beam_radius_u, wavefront_curvature_u, gouy_phase_u, divergence_half_angle_u, waist_from_beam_u, rayleigh_range_m2_u, divergence_half_angle_m2_u, gouy_phase_hermite_gauss_u, gouy_phase_laguerre_gauss_u, waist_after_system_u, mode_matching_distances_u, system_image_u, cardinal_points_u, matrix_from_cardinal_u, g_parameter_u, gouy_phase_one_pass_u, cavity_waist_u, mirror_spot_radii_u, thick_lens_matrix_u, thick_lens_focal_length_u, thin_lens_image_u, abbe_number_u, partial_dispersion_u, axial_colour_u, achromat_powers_u, secondary_spectrum_u, surface_seidel_u, stop_shift_seidel_u, thin_lens_seidel_u, best_form_shape_u, compose_u, trace_ray_u, determinant_u, matrix_power_u, transform_q_u, mode_overlap_u, round_trip_q_u, round_trip_gouy_u, round_trip_stability_u

Each name in the table links to its section.

| Name | Use |
|---|---|
| [`Propagation`](#propagation) | Gives the matrix for light that travels through free space. |
| [`ThinLens`](#thinlens) | Gives the matrix for a thin lens. |
| [`CurvedMirror`](#curvedmirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`CurvedInterface`](#curvedinterface) | Gives the matrix for one curved surface between two materials. |
| [`Compose`](#compose) | Joins two matrices into one. |
| [`TraceRay`](#traceray) | Follows one ray through a system. |
| [`Determinant`](#determinant) | Gives a check number for a matrix. |
| [`RayleighRange`](#rayleighrange) | Tells you how far a laser beam stays narrow after its waist. |
| [`BeamRadius`](#beamradius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`WavefrontCurvature`](#wavefrontcurvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`GouyPhase`](#gouyphase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`DivergenceHalfAngle`](#divergencehalfangle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`WaistFromBeam`](#waistfrombeam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`TransformQ`](#transformq) | Tells you how a lens system changes a laser beam. |
| [`WaistAfterSystem`](#waistaftersystem) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`GParameter`](#gparameter) | Gives the g number of one mirror of a cavity. |
| [`CavityWaist`](#cavitywaist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`GouyPhaseOnePass`](#gouyphaseonepass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`ThickLensMatrix`](#thicklensmatrix) | Gives the matrix for a lens that has a real thickness. |
| [`ThickLensFocalLength`](#thicklensfocallength) | Tells you the focal length of a lens that has a real thickness. |
| [`ThinLensImage`](#thinlensimage) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`CardinalPoints`](#cardinalpoints) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`SurfaceSeidel`](#surfaceseidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`GrinMedium`](#grinmedium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`RealRefract`](#realrefract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`RealTransfer`](#realtransfer) | Moves one ray straight through free space with no small-angle rule. |
| [`AbbeNumber`](#abbenumber) | Tells you how much the colour of the light changes the index of a glass. |
| [`PartialDispersion`](#partialdispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`AxialColour`](#axialcolour) | Tells you how far the focus of a single lens moves between colours. |
| [`SecondarySpectrum`](#secondaryspectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`StopShiftSeidel`](#stopshiftseidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`ThinLensSeidel`](#thinlensseidel) | Tells you the five main image errors of one thin lens. |
| [`BestFormShape`](#bestformshape) | Tells you the lens shape that gives the least spherical error. |
| [`ModeOverlap`](#modeoverlap) | Tells you how well two beams fit each other. |
| [`SystemImage`](#systemimage) | Tells you where a whole system makes the image of an object. |
| [`MatrixFromCardinal`](#matrixfromcardinal) | Builds the matrix of a system from its power and principal points. |
| [`RoundTripStability`](#roundtripstability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`RoundTripQ`](#roundtripq) | Finds the beam that repeats itself after one round trip. |
| [`RoundTripGouy`](#roundtripgouy) | Tells you the Gouy phase of one full round trip. |
| [`RayleighRangeM2`](#rayleighrangem2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`DivergenceHalfAngleM2`](#divergencehalfanglem2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`GouyPhaseHermiteGauss`](#gouyphasehermitegauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`GouyPhaseLaguerreGauss`](#gouyphaselaguerregauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`MatrixPower`](#matrixpower) | Repeats the same system many times. |
| [`MirrorSpotRadii`](#mirrorspotradii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`ModeMatchingDistances`](#modematchingdistances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [`AchromatPowers`](#achromatpowers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [`SystemSeidel`](#systemseidel) | Tells you the five main image errors of a whole system of surfaces. |
| [`SystemMatrix`](#systemmatrix) | Joins a list of parts into one matrix. |
| [`HermiteGaussAmplitude`](#hermitegaussamplitude) | Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. |
| [`HermiteGaussIntensity`](#hermitegaussintensity) | Gives the intensity of a Hermite-Gauss beam at one point. |
| [`LaguerreGaussAmplitude`](#laguerregaussamplitude) | Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. |
| [`LaguerreGaussIntensity`](#laguerregaussintensity) | Gives the intensity of a Laguerre-Gauss beam at one point. |
| [`EllipticalGaussAmplitude`](#ellipticalgaussamplitude) | Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. |

### `Propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

```vb
Function Propagation(distance As Double) As RayMatrix
Function Propagation(distance As Single) As RayMatrixF32
```

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### `ThinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

```vb
Function ThinLens(focalLength As Double) As RayMatrix
Function ThinLens(focalLength As Single) As RayMatrixF32
```

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

### `CurvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

```vb
Function CurvedMirror(curvature As Double) As RayMatrix
Function CurvedMirror(curvature As Single) As RayMatrixF32
```

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### `CurvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

```vb
Function CurvedInterface(curvature As Double, indexBefore As Double, indexAfter As Double) As RayMatrix
Function CurvedInterface(curvature As Single, indexBefore As Single, indexAfter As Single) As RayMatrixF32
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### `Compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

```vb
Function Compose(second As RayMatrix, first As RayMatrix) As RayMatrix
Function Compose(second As RayMatrixF32, first As RayMatrixF32) As RayMatrixF32
```

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `TraceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

```vb
Function TraceRay(m As RayMatrix, ray As Ray) As Ray
Function TraceRay(m As RayMatrixF32, ray As RayF32) As RayF32
```

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in radians. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### `Determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

```vb
Function Determinant(m As RayMatrix) As Double
Function Determinant(m As RayMatrixF32) As Single
```

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `RayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

```vb
Function RayleighRange(waistRadius As Double, wavelength As Double, index As Double) As Double
Function RayleighRange(waistRadius As Single, wavelength As Single, index As Single) As Single
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### `BeamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

```vb
Function BeamRadius(waistRadius As Double, rayleighRange As Double, z As Double) As Double
Function BeamRadius(waistRadius As Single, rayleighRange As Single, z As Single) As Single
```

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `WavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

```vb
Function WavefrontCurvature(rayleighRange As Double, z As Double) As Double
Function WavefrontCurvature(rayleighRange As Single, z As Single) As Single
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `GouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

```vb
Function GouyPhase(rayleighRange As Double, z As Double) As Double
Function GouyPhase(rayleighRange As Single, z As Single) As Single
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `DivergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

```vb
Function DivergenceHalfAngle(waistRadius As Double, wavelength As Double, index As Double) As Double
Function DivergenceHalfAngle(waistRadius As Single, wavelength As Single, index As Single) As Single
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### `WaistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

```vb
Function WaistFromBeam(beamRadius As Double, curvature As Double, wavelength As Double, index As Double) As Waist
Function WaistFromBeam(beamRadius As Single, curvature As Single, wavelength As Single, index As Single) As WaistF32
```

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### `TransformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

```vb
Function TransformQ(m As RayMatrix, q As Complex) As Complex
Function TransformQ(m As RayMatrixF32, q As ComplexF32) As ComplexF32
```

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### `WaistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

```vb
Function WaistAfterSystem(m As RayMatrix, waist As Waist, wavelength As Double, indexIn As Double, indexOut As Double) As Waist
Function WaistAfterSystem(m As RayMatrixF32, waist As WaistF32, wavelength As Single, indexIn As Single, indexOut As Single) As WaistF32
```

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### `GParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

```vb
Function GParameter(length As Double, curvature As Double) As Double
Function GParameter(length As Single, curvature As Single) As Single
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### `CavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

```vb
Function CavityWaist(length As Double, curvature1 As Double, curvature2 As Double, wavelength As Double) As Waist
Function CavityWaist(length As Single, curvature1 As Single, curvature2 As Single, wavelength As Single) As WaistF32
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### `GouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

```vb
Function GouyPhaseOnePass(length As Double, curvature1 As Double, curvature2 As Double) As Double
Function GouyPhaseOnePass(length As Single, curvature1 As Single, curvature2 As Single) As Single
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### `ThickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

```vb
Function ThickLensMatrix(curvature1 As Double, curvature2 As Double, thickness As Double, lensIndex As Double, mediumIndex As Double) As RayMatrix
Function ThickLensMatrix(curvature1 As Single, curvature2 As Single, thickness As Single, lensIndex As Single, mediumIndex As Single) As RayMatrixF32
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### `ThickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

```vb
Function ThickLensFocalLength(curvature1 As Double, curvature2 As Double, thickness As Double, lensIndex As Double, mediumIndex As Double) As Double
Function ThickLensFocalLength(curvature1 As Single, curvature2 As Single, thickness As Single, lensIndex As Single, mediumIndex As Single) As Single
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite.

### `ThinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

```vb
Function ThinLensImage(focalLength As Double, objectDistance As Double) As Image
Function ThinLensImage(focalLength As Single, objectDistance As Single) As ImageF32
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

### `CardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

```vb
Function CardinalPoints(m As RayMatrix, indexIn As Double, indexOut As Double) As CardinalPointsResult
Function CardinalPoints(m As RayMatrixF32, indexIn As Single, indexOut As Single) As CardinalPointsResultF32
```

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and nodal points.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### `SurfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

```vb
Function SurfaceSeidel(curvature As Double, indexBefore As Double, indexAfter As Double, marginal As Ray, chief As Ray) As SeidelSums
Function SurfaceSeidel(curvature As Single, indexBefore As Single, indexAfter As Single, marginal As RayF32, chief As RayF32) As SeidelSumsF32
```

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### `GrinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

```vb
Function GrinMedium(length As Double, gradient As Double) As RayMatrix
Function GrinMedium(length As Single, gradient As Single) As RayMatrixF32
```

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `RealRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

```vb
Function RealRefract(curvature As Double, indexBefore As Double, indexAfter As Double, ray As Ray) As Ray
Function RealRefract(curvature As Single, indexBefore As Single, indexAfter As Single, ray As RayF32) As RayF32
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### `RealTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

```vb
Function RealTransfer(distance As Double, ray As Ray) As Ray
Function RealTransfer(distance As Single, ray As RayF32) As RayF32
```

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `AbbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

```vb
Function AbbeNumber(indexD As Double, indexF As Double, indexC As Double) As Double
Function AbbeNumber(indexD As Single, indexF As Single, indexC As Single) As Single
```

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `PartialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

```vb
Function PartialDispersion(indexShort As Double, indexLong As Double, indexF As Double, indexC As Double) As Double
Function PartialDispersion(indexShort As Single, indexLong As Single, indexF As Single, indexC As Single) As Single
```

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `AxialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

```vb
Function AxialColour(focalLength As Double, abbe As Double) As Double
Function AxialColour(focalLength As Single, abbe As Single) As Single
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### `SecondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

```vb
Function SecondarySpectrum(focalLength As Double, partial1 As Double, abbe1 As Double, partial2 As Double, abbe2 As Double) As Double
Function SecondarySpectrum(focalLength As Single, partial1 As Single, abbe1 As Single, partial2 As Single, abbe2 As Single) As Single
```

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### `StopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

```vb
Function StopShiftSeidel(sums As SeidelSums, e As Double) As SeidelSums
Function StopShiftSeidel(sums As SeidelSumsF32, e As Single) As SeidelSumsF32
```

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### `ThinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

```vb
Function ThinLensSeidel(power As Double, lensIndex As Double, shape As Double, position As Double, height As Double, lagrange As Double) As SeidelSums
Function ThinLensSeidel(power As Single, lensIndex As Single, shape As Single, position As Single, height As Single, lagrange As Single) As SeidelSumsF32
```

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### `BestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

```vb
Function BestFormShape(lensIndex As Double, position As Double) As Double
Function BestFormShape(lensIndex As Single, position As Single) As Single
```

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

### `ModeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

```vb
Function ModeOverlap(q1 As Complex, q2 As Complex) As Double
Function ModeOverlap(q1 As ComplexF32, q2 As ComplexF32) As Single
```

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### `SystemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

```vb
Function SystemImage(m As RayMatrix, objectDistance As Double) As Image
Function SystemImage(m As RayMatrixF32, objectDistance As Single) As ImageF32
```

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### `MatrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

```vb
Function MatrixFromCardinal(power As Double, frontPrincipalPoint As Double, backPrincipalPoint As Double, indexIn As Double, indexOut As Double) As RayMatrix
Function MatrixFromCardinal(power As Single, frontPrincipalPoint As Single, backPrincipalPoint As Single, indexIn As Single, indexOut As Single) As RayMatrixF32
```

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### `RoundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

```vb
Function RoundTripStability(m As RayMatrix) As Double
Function RoundTripStability(m As RayMatrixF32) As Single
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### `RoundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

```vb
Function RoundTripQ(m As RayMatrix) As Complex
Function RoundTripQ(m As RayMatrixF32) As ComplexF32
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `RoundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

```vb
Function RoundTripGouy(m As RayMatrix) As Double
Function RoundTripGouy(m As RayMatrixF32) As Single
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `RayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

```vb
Function RayleighRangeM2(waistRadius As Double, wavelength As Double, index As Double, m2 As Double) As Double
Function RayleighRangeM2(waistRadius As Single, wavelength As Single, index As Single, m2 As Single) As Single
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `DivergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

```vb
Function DivergenceHalfAngleM2(waistRadius As Double, wavelength As Double, index As Double, m2 As Double) As Double
Function DivergenceHalfAngleM2(waistRadius As Single, wavelength As Single, index As Single, m2 As Single) As Single
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `GouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

```vb
Function GouyPhaseHermiteGauss(rayleighRange As Double, z As Double, m As UInteger, n As UInteger) As Double
Function GouyPhaseHermiteGauss(rayleighRange As Single, z As Single, m As UInteger, n As UInteger) As Single
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `GouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

```vb
Function GouyPhaseLaguerreGauss(rayleighRange As Double, z As Double, p As UInteger, l As Integer) As Double
Function GouyPhaseLaguerreGauss(rayleighRange As Single, z As Single, p As UInteger, l As Integer) As Single
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `MatrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

```vb
Function MatrixPower(m As RayMatrix, n As UInteger) As RayMatrix
Function MatrixPower(m As RayMatrixF32, n As UInteger) As RayMatrixF32
```

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### `MirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

```vb
Function MirrorSpotRadii(length As Double, curvature1 As Double, curvature2 As Double, wavelength As Double) As MirrorSpotRadii
Function MirrorSpotRadii(length As Single, curvature1 As Single, curvature2 As Single, wavelength As Single) As MirrorSpotRadiiF32
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### `ModeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

```vb
Function ModeMatchingDistances(waistIn As Double, waistOut As Double, focalLength As Double, wavelength As Double, index As Double) As ModeMatchingDistances
Function ModeMatchingDistances(waistIn As Single, waistOut As Single, focalLength As Single, wavelength As Single, index As Single) As ModeMatchingDistancesF32
```

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### `AchromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

```vb
Function AchromatPowers(power As Double, abbe1 As Double, abbe2 As Double) As AchromatPowers
Function AchromatPowers(power As Single, abbe1 As Single, abbe2 As Single) As AchromatPowersF32
```

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### `SystemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

```vb
Function SystemSeidel(curvatures As ReadOnlySpan(Of Double), indices As ReadOnlySpan(Of Double), gaps As ReadOnlySpan(Of Double), marginal As Ray, chief As Ray) As SeidelSums
Function SystemSeidel(curvatures As ReadOnlySpan(Of Single), indices As ReadOnlySpan(Of Single), gaps As ReadOnlySpan(Of Single), marginal As RayF32, chief As RayF32) As SeidelSumsF32
```

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### `SystemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

```vb
Function SystemMatrix(elements As ReadOnlySpan(Of RayMatrix)) As RayMatrix
Function SystemMatrix(elements As ReadOnlySpan(Of RayMatrixF32)) As RayMatrixF32
```

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

### `HermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

```vb
Function HermiteGaussAmplitude(l As UInteger, m As UInteger, x As Double, y As Double, z As Double, waistRadius As Double, wavelength As Double, index As Double) As Complex
Function HermiteGaussAmplitude(l As UInteger, m As UInteger, x As Single, y As Single, z As Single, waistRadius As Single, wavelength As Single, index As Single) As ComplexF32
```

**Inputs:** `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `m`: the order along y. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The field as a complex number: `Re` is the real part and `Im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `HermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

```vb
Function HermiteGaussIntensity(l As UInteger, m As UInteger, x As Double, y As Double, z As Double, waistRadius As Double, wavelength As Double, index As Double) As Double
Function HermiteGaussIntensity(l As UInteger, m As UInteger, x As Single, y As Single, z As Single, waistRadius As Single, wavelength As Single, index As Single) As Single
```

**Inputs:** `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `m`: the order along y. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `LaguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

```vb
Function LaguerreGaussAmplitude(p As UInteger, l As Integer, r As Double, phi As Double, z As Double, waistRadius As Double, wavelength As Double, index As Double) As Complex
Function LaguerreGaussAmplitude(p As UInteger, l As Integer, r As Single, phi As Single, z As Single, waistRadius As Single, wavelength As Single, index As Single) As ComplexF32
```

**Inputs:** `p`: the radial order. `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The field as a complex number: `Re` is the real part and `Im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `LaguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

```vb
Function LaguerreGaussIntensity(p As UInteger, l As Integer, r As Double, phi As Double, z As Double, waistRadius As Double, wavelength As Double, index As Double) As Double
Function LaguerreGaussIntensity(p As UInteger, l As Integer, r As Single, phi As Single, z As Single, waistRadius As Single, wavelength As Single, index As Single) As Single
```

**Inputs:** `p`: the radial order. `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `EllipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

```vb
Function EllipticalGaussAmplitude(x As Double, y As Double, z As Double, waistX As Double, waistY As Double, z0X As Double, z0Y As Double, wavelength As Double, index As Double) As Complex
Function EllipticalGaussAmplitude(x As Single, y As Single, z As Single, waistX As Single, waistY As Single, z0X As Single, z0Y As Single, wavelength As Single, index As Single) As ComplexF32
```

**Inputs:** `x`: position along x. `y`: position along y. `z`: position along the axis. `waistX`: waist radius along x. `waistY`: waist radius along y. `z0X`: waist position along x. `z0Y`: waist position along y. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The field as a complex number: `Re` is the real part and `Im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

<!-- propagate sections begin (tools/csharp/gen_uncertain.py) -->

## Functions with uncertain inputs

Each method of `ParaxialUncertain` takes the values and the standard deviations as spans,
and a correlation matrix (`null` for the identity). It gives a `Propagated` with the
values, the standard deviations, the gradient and the warnings.
The overloads of `Paraxial` that take `Measured` call these methods.

### `PropagationPropagate`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated PropagationPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ThinLensPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CurvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated CurvedMirrorPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CurvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated CurvedInterfacePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GrinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GrinMediumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RealTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RealTransferPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RealRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RealRefractPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RayleighRangePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `BeamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated BeamRadiusPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `WavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated WavefrontCurvaturePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GouyPhasePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DivergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated DivergenceHalfAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `WaistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated WaistFromBeamPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RayleighRangeM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DivergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated DivergenceHalfAngleM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GouyPhaseHermiteGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint m, uint n)
```

### `GouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GouyPhaseLaguerreGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint p, int l)
```

### `WaistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated WaistAfterSystemPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ModeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ModeMatchingDistancesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SystemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated SystemImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated CardinalPointsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MatrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated MatrixFromCardinalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GParameterPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated GouyPhaseOnePassPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated CavityWaistPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated MirrorSpotRadiiPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ThickLensMatrixPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ThickLensFocalLengthPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ThinLensImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AbbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated AbbeNumberPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `PartialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated PartialDispersionPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AxialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated AxialColourPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AchromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated AchromatPowersPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SecondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated SecondarySpectrumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SurfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated SurfaceSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `StopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated StopShiftSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ThinLensSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `BestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated BestFormShapePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ComposePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ComposePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `TraceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated TraceRayPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DeterminantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated DeterminantPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MatrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated MatrixPowerPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint n)
```

### `TransformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated TransformQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ModeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated ModeOverlapPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RoundTripQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RoundTripGouyPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

```vb
Propagated RoundTripStabilityPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

<!-- propagate sections end -->

## Release notes

The newest entry is first.

- **0.1.2 (repository):** the Visual Basic example, the tests and this page. Visual Basic calls the C# assembly `RiceMath.Paraxial`.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
