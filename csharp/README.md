# paraxial for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`RiceMath.Paraxial` is the .NET assembly of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The method `Paraxial.ThinLensImage` tells you where the image forms and how big it is.

The assembly calls the C library of the same repository through source-generated P/Invoke (`LibraryImport`). It uses no other package.
It targets `net10.0`. You can use it from C#, F# and Visual Basic.

## Install

You need the .NET 10 SDK or later.

```sh
dotnet add package RiceMath.Paraxial --version 0.1.2
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-paraxial-capi`. The library is in `target/release/`.
2. Build the project: `dotnet build csharp/src/RiceMath.Paraxial.csproj`.
3. Add a reference to the project in your own project: `dotnet add reference path/to/csharp/src/RiceMath.Paraxial.csproj`.
4. Set the environment variable `RICEMATH_PARAXIAL_LIB` to the full path of the C library file (the file names are below).

The NuGet package has the C library in `runtimes/<platform>/native` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
The platform `win-arm64` is not in the package: the project does not build the C library for it.
On `win-arm64` build the C library yourself and set `RICEMATH_PARAXIAL_LIB`.

You can also add a reference to the project `csharp/src/RiceMath.Paraxial.csproj` and supply the C library `ricemath_paraxial_capi` yourself:

```sh
dotnet add reference path/to/RiceMath.Paraxial.csproj
```

The assembly looks for the C library in this order:

1. The file named by the environment variable `RICEMATH_PARAXIAL_LIB`.
2. A library next to the assembly, in `runtimes/<platform>/native` or in the same folder.
3. The system library path.

The file is `libricemath_paraxial_capi.so` on Linux, `libricemath_paraxial_capi.dylib` on macOS and `ricemath_paraxial_capi.dll` on Windows.
When none of these works, the exception names the variable `RICEMATH_PARAXIAL_LIB` and the file name that it expects.

## Quick start

This program sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres.
At the input plane, the beam is at its waist and its Rayleigh range is 1 metre.
The program prints the new q parameter in metres.

```csharp
using System.Globalization;
using RiceMath.Paraxial;

RayMatrix lens = new(1.0, 0.0, -10.0, 1.0);
Complex q = Paraxial.TransformQ(lens, new Complex(0.0, 1.0));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"TransformQ: {q.Re:G10} {q.Im:G10}"));
```

```text
TransformQ: -0.09900990099 0.009900990099
```

## How to read an error

A method throws `ParaxialException` when the C library rejects the input or has no value.
The program does not stop: you can catch the exception and go on.
The exception has these parts:

- `Kind`: the error kind, one of `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError`.
- `Field`: the name of the input that is not valid.
- `Reason`: a short text that says why.
- `ArgumentPosition`: the place of the argument in the call, counted from 0, or null.
- `Expected`, `Found`, `Index`: whole numbers that the library gives for some errors. Each one is null when the library gives none.
- `ExpectedValue`, `FoundValue`: the same for numbers with a fraction.

The assembly never gives you a status code as a number.
This program shows an error. A gap of NaN (not a number) is not valid.

```csharp
using RiceMath.Paraxial;

try
{
    Paraxial.Propagation(double.NaN);
}
catch (ParaxialException e)
{
    Console.WriteLine($"kind: {e.Kind}");
    Console.WriteLine($"field: {e.Field}; reason: {e.Reason}");
    Console.WriteLine($"position: {e.ArgumentPosition}");
    Console.WriteLine($"error: {e.Message}");
}
```

```text
kind: InvalidInput
field: distance; reason: must be finite
position: 0
error: Propagation: InvalidInput distance: must be finite
```

## F# and Visual Basic

The same assembly works from F#:

```fsharp
open RiceMath.Paraxial

let image = Paraxial.ThinLensImage(0.1, 0.3)
printfn "distance %g, magnification %g" image.Distance image.Magnification
```

And from Visual Basic:

```vb
Imports RiceMath.Paraxial

Module Example
    Sub Main()
        Dim image As Image = Paraxial.ThinLensImage(0.1, 0.3)
        Console.WriteLine("distance {0}, magnification {1}", image.Distance, image.Magnification)
    End Sub
End Module
```

Both print `distance 0.15, magnification -0.5` (up to the last digit).

## Numbers with an uncertainty

Use this section when your inputs are measured numbers with a standard deviation. Plain calls do not change: `Paraxial.ThinLensImage(0.1, 0.2)` has the same signature, the same result bits and the same errors as before.
Each of the 47 functions that accept uncertain inputs has a second method with the same name. It takes one `Measured` (a value and a standard deviation) for each real input, in the order of the plain method, and gives a `Propagated`.

| Plain call | Call with uncertainty |
| --- | --- |
| `Paraxial.ThinLensImage(a, b)` | `Paraxial.ThinLensImage(new Measured(a, ua), new Measured(b, ub))` |

`Measured.Exact(x)` is an input with no uncertainty. A standard deviation that is negative, infinite or NaN throws a `ParaxialException` with the kind `InvalidStdDev` and the field `std_dev`.
`Propagated.Warnings` lists the `near_limit` warnings (the nominal value plus or minus 2 standard deviations of an input leaves its range) and the unavailable outputs, and `ToString()` shows them. The result is still complete.
`Propagated.IsAvailable()` is `true` when the output has a value. To read an output that is unavailable throws a `ParaxialException` with the kind `UnavailableOutput` and the reason.
`Propagated.Gradient` has one row for each output and one column for each input.
To give a correlation matrix, call the `Propagate` method of `ParaxialUncertain` with the values, the standard deviations and the matrix (`null` for the identity). The methods of `ParaxialUncertain` take `ReadOnlySpan<double>` for the values and the standard deviations.

```csharp
using RiceMath.Paraxial;

Image plain = Paraxial.ThinLensImage(0.1, 0.2);
Propagated r = Paraxial.ThinLensImage(new Measured(0.1, 0.001), new Measured(0.2, 0.002));
Console.WriteLine($"plain distance: {plain.Distance:G6}");
Console.WriteLine($"uncertain distance: {r.ValueOf("distance"):G6} +- {r.StdDevOf("distance"):G3}");
Console.WriteLine($"same bits: {BitConverter.DoubleToInt64Bits(plain.Distance) == BitConverter.DoubleToInt64Bits(r.ValueOf("distance"))}");
Propagated e = Paraxial.ThinLensImage(Measured.Exact(0.1), new Measured(0.2, 0.002));
Console.WriteLine($"exact focal length: {e.StdDevOf("distance"):G3}");
double[,] correlation = { { 1.0, 0.5 }, { 0.5, 1.0 } };
Propagated c = ParaxialUncertain.ThinLensImagePropagate([0.1, 0.2], [0.001, 0.002], correlation);
Console.WriteLine($"correlated: {c.StdDevOf("distance"):G3}");
Propagated n = Paraxial.RayleighRange(Measured.Exact(1e-3), Measured.Exact(1e-6), new Measured(1.0, 0.6));
Console.WriteLine($"warnings: [{string.Join("; ", n.Warnings)}], available: {n.IsAvailable()}");
```

```text
plain distance: 0.2
uncertain distance: 0.2 +- 0.00447
same bits: True
exact focal length: 0.002
correlated: 0.00346
warnings: [near_limit: input index], available: True
```

## Functions

Each function has two forms.
The `double` form takes `double` arguments and gives `double` results.
The `float` form takes `float` arguments and gives `float` results.
Give a number with a point, such as `1.0`. A whole number such as `1` picks the `float` form.
A result with more than one number is a `readonly record struct`, such as `RayMatrix`. The `float` form has its own struct, such as `RayMatrixF32`.
A list of numbers is a `ReadOnlySpan<double>` or a `ReadOnlySpan<float>`.
No function takes a callback, so no exception has to cross a C call.
The method `Paraxial.Version()` gives the version of the C library.

Not callable from C#: `rm_paraxial_error_kind` (the package reads the error kind itself and gives it as `ParaxialException.Kind`, so a status code never reaches you), `rm_paraxial_error_kind_name` (the name of the kind is the text of the enum constant).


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

```csharp
RayMatrix Propagation(double distance)
RayMatrixF32 Propagation(float distance)
```

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### `ThinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

```csharp
RayMatrix ThinLens(double focalLength)
RayMatrixF32 ThinLens(float focalLength)
```

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

### `CurvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

```csharp
RayMatrix CurvedMirror(double curvature)
RayMatrixF32 CurvedMirror(float curvature)
```

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### `CurvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

```csharp
RayMatrix CurvedInterface(double curvature, double indexBefore, double indexAfter)
RayMatrixF32 CurvedInterface(float curvature, float indexBefore, float indexAfter)
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### `Compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

```csharp
RayMatrix Compose(RayMatrix second, RayMatrix first)
RayMatrixF32 Compose(RayMatrixF32 second, RayMatrixF32 first)
```

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `TraceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

```csharp
Ray TraceRay(RayMatrix m, Ray ray)
RayF32 TraceRay(RayMatrixF32 m, RayF32 ray)
```

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in radians. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### `Determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

```csharp
double Determinant(RayMatrix m)
float Determinant(RayMatrixF32 m)
```

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `RayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

```csharp
double RayleighRange(double waistRadius, double wavelength, double index)
float RayleighRange(float waistRadius, float wavelength, float index)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### `BeamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

```csharp
double BeamRadius(double waistRadius, double rayleighRange, double z)
float BeamRadius(float waistRadius, float rayleighRange, float z)
```

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `WavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

```csharp
double WavefrontCurvature(double rayleighRange, double z)
float WavefrontCurvature(float rayleighRange, float z)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `GouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

```csharp
double GouyPhase(double rayleighRange, double z)
float GouyPhase(float rayleighRange, float z)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `DivergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

```csharp
double DivergenceHalfAngle(double waistRadius, double wavelength, double index)
float DivergenceHalfAngle(float waistRadius, float wavelength, float index)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### `WaistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

```csharp
Waist WaistFromBeam(double beamRadius, double curvature, double wavelength, double index)
WaistF32 WaistFromBeam(float beamRadius, float curvature, float wavelength, float index)
```

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### `TransformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

```csharp
Complex TransformQ(RayMatrix m, Complex q)
ComplexF32 TransformQ(RayMatrixF32 m, ComplexF32 q)
```

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### `WaistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

```csharp
Waist WaistAfterSystem(RayMatrix m, Waist waist, double wavelength, double indexIn, double indexOut)
WaistF32 WaistAfterSystem(RayMatrixF32 m, WaistF32 waist, float wavelength, float indexIn, float indexOut)
```

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### `GParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

```csharp
double GParameter(double length, double curvature)
float GParameter(float length, float curvature)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### `CavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

```csharp
Waist CavityWaist(double length, double curvature1, double curvature2, double wavelength)
WaistF32 CavityWaist(float length, float curvature1, float curvature2, float wavelength)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### `GouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

```csharp
double GouyPhaseOnePass(double length, double curvature1, double curvature2)
float GouyPhaseOnePass(float length, float curvature1, float curvature2)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### `ThickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

```csharp
RayMatrix ThickLensMatrix(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
RayMatrixF32 ThickLensMatrix(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### `ThickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

```csharp
double ThickLensFocalLength(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
float ThickLensFocalLength(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite.

### `ThinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

```csharp
Image ThinLensImage(double focalLength, double objectDistance)
ImageF32 ThinLensImage(float focalLength, float objectDistance)
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

### `CardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

```csharp
CardinalPointsResult CardinalPoints(RayMatrix m, double indexIn, double indexOut)
CardinalPointsResultF32 CardinalPoints(RayMatrixF32 m, float indexIn, float indexOut)
```

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and nodal points.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### `SurfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

```csharp
SeidelSums SurfaceSeidel(double curvature, double indexBefore, double indexAfter, Ray marginal, Ray chief)
SeidelSumsF32 SurfaceSeidel(float curvature, float indexBefore, float indexAfter, RayF32 marginal, RayF32 chief)
```

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### `GrinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

```csharp
RayMatrix GrinMedium(double length, double gradient)
RayMatrixF32 GrinMedium(float length, float gradient)
```

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `RealRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

```csharp
Ray RealRefract(double curvature, double indexBefore, double indexAfter, Ray ray)
RayF32 RealRefract(float curvature, float indexBefore, float indexAfter, RayF32 ray)
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### `RealTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

```csharp
Ray RealTransfer(double distance, Ray ray)
RayF32 RealTransfer(float distance, RayF32 ray)
```

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `AbbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

```csharp
double AbbeNumber(double indexD, double indexF, double indexC)
float AbbeNumber(float indexD, float indexF, float indexC)
```

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `PartialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

```csharp
double PartialDispersion(double indexShort, double indexLong, double indexF, double indexC)
float PartialDispersion(float indexShort, float indexLong, float indexF, float indexC)
```

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `AxialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

```csharp
double AxialColour(double focalLength, double abbe)
float AxialColour(float focalLength, float abbe)
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### `SecondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

```csharp
double SecondarySpectrum(double focalLength, double partial1, double abbe1, double partial2, double abbe2)
float SecondarySpectrum(float focalLength, float partial1, float abbe1, float partial2, float abbe2)
```

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### `StopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

```csharp
SeidelSums StopShiftSeidel(SeidelSums sums, double e)
SeidelSumsF32 StopShiftSeidel(SeidelSumsF32 sums, float e)
```

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### `ThinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

```csharp
SeidelSums ThinLensSeidel(double power, double lensIndex, double shape, double position, double height, double lagrange)
SeidelSumsF32 ThinLensSeidel(float power, float lensIndex, float shape, float position, float height, float lagrange)
```

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### `BestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

```csharp
double BestFormShape(double lensIndex, double position)
float BestFormShape(float lensIndex, float position)
```

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

### `ModeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

```csharp
double ModeOverlap(Complex q1, Complex q2)
float ModeOverlap(ComplexF32 q1, ComplexF32 q2)
```

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### `SystemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

```csharp
Image SystemImage(RayMatrix m, double objectDistance)
ImageF32 SystemImage(RayMatrixF32 m, float objectDistance)
```

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### `MatrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

```csharp
RayMatrix MatrixFromCardinal(double power, double frontPrincipalPoint, double backPrincipalPoint, double indexIn, double indexOut)
RayMatrixF32 MatrixFromCardinal(float power, float frontPrincipalPoint, float backPrincipalPoint, float indexIn, float indexOut)
```

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### `RoundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

```csharp
double RoundTripStability(RayMatrix m)
float RoundTripStability(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### `RoundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

```csharp
Complex RoundTripQ(RayMatrix m)
ComplexF32 RoundTripQ(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `RoundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

```csharp
double RoundTripGouy(RayMatrix m)
float RoundTripGouy(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `RayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

```csharp
double RayleighRangeM2(double waistRadius, double wavelength, double index, double m2)
float RayleighRangeM2(float waistRadius, float wavelength, float index, float m2)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `DivergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

```csharp
double DivergenceHalfAngleM2(double waistRadius, double wavelength, double index, double m2)
float DivergenceHalfAngleM2(float waistRadius, float wavelength, float index, float m2)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `GouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

```csharp
double GouyPhaseHermiteGauss(double rayleighRange, double z, uint m, uint n)
float GouyPhaseHermiteGauss(float rayleighRange, float z, uint m, uint n)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `GouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

```csharp
double GouyPhaseLaguerreGauss(double rayleighRange, double z, uint p, int l)
float GouyPhaseLaguerreGauss(float rayleighRange, float z, uint p, int l)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `MatrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

```csharp
RayMatrix MatrixPower(RayMatrix m, uint n)
RayMatrixF32 MatrixPower(RayMatrixF32 m, uint n)
```

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### `MirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

```csharp
MirrorSpotRadii MirrorSpotRadii(double length, double curvature1, double curvature2, double wavelength)
MirrorSpotRadiiF32 MirrorSpotRadii(float length, float curvature1, float curvature2, float wavelength)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### `ModeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

```csharp
ModeMatchingDistances ModeMatchingDistances(double waistIn, double waistOut, double focalLength, double wavelength, double index)
ModeMatchingDistancesF32 ModeMatchingDistances(float waistIn, float waistOut, float focalLength, float wavelength, float index)
```

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### `AchromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

```csharp
AchromatPowers AchromatPowers(double power, double abbe1, double abbe2)
AchromatPowersF32 AchromatPowers(float power, float abbe1, float abbe2)
```

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### `SystemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

```csharp
SeidelSums SystemSeidel(ReadOnlySpan<double> curvatures, ReadOnlySpan<double> indices, ReadOnlySpan<double> gaps, Ray marginal, Ray chief)
SeidelSumsF32 SystemSeidel(ReadOnlySpan<float> curvatures, ReadOnlySpan<float> indices, ReadOnlySpan<float> gaps, RayF32 marginal, RayF32 chief)
```

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### `SystemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

```csharp
RayMatrix SystemMatrix(ReadOnlySpan<RayMatrix> elements)
RayMatrixF32 SystemMatrix(ReadOnlySpan<RayMatrixF32> elements)
```

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

### `HermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

```csharp
Complex HermiteGaussAmplitude(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index)
ComplexF32 HermiteGaussAmplitude(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `m`: the order along y. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The field as a complex number: `Re` is the real part and `Im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `HermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

```csharp
double HermiteGaussIntensity(uint l, uint m, double x, double y, double z, double waistRadius, double wavelength, double index)
float HermiteGaussIntensity(uint l, uint m, float x, float y, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `m`: the order along y. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `LaguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

```csharp
Complex LaguerreGaussAmplitude(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
ComplexF32 LaguerreGaussAmplitude(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `p`: the radial order. `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The field as a complex number: `Re` is the real part and `Im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `LaguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

```csharp
double LaguerreGaussIntensity(uint p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
float LaguerreGaussIntensity(uint p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `p`: the radial order. `l`: the order along x (or the azimuthal order for Laguerre-Gauss). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist. `wavelength`: vacuum wavelength. `index`: refractive index. Lengths share one unit. A waist, the wavelength and the index are finite and above 0; the other numbers are finite. An order is at most 10000.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `EllipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

```csharp
Complex EllipticalGaussAmplitude(double x, double y, double z, double waistX, double waistY, double z0X, double z0Y, double wavelength, double index)
ComplexF32 EllipticalGaussAmplitude(float x, float y, float z, float waistX, float waistY, float z0X, float z0Y, float wavelength, float index)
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

```csharp
Propagated PropagationPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ThinLensPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CurvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated CurvedMirrorPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CurvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated CurvedInterfacePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GrinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GrinMediumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RealTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RealTransferPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RealRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RealRefractPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RayleighRangePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `BeamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated BeamRadiusPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `WavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated WavefrontCurvaturePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GouyPhasePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DivergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated DivergenceHalfAnglePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `WaistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated WaistFromBeamPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RayleighRangeM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DivergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated DivergenceHalfAngleM2Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GouyPhaseHermiteGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint m, uint n)
```

### `GouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GouyPhaseLaguerreGaussPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint p, int l)
```

### `WaistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated WaistAfterSystemPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ModeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ModeMatchingDistancesPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SystemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated SystemImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated CardinalPointsPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MatrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated MatrixFromCardinalPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GParameterPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `GouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated GouyPhaseOnePassPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `CavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated CavityWaistPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated MirrorSpotRadiiPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ThickLensMatrixPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ThickLensFocalLengthPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ThinLensImagePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AbbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated AbbeNumberPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `PartialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated PartialDispersionPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AxialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated AxialColourPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `AchromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated AchromatPowersPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SecondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated SecondarySpectrumPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `SurfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated SurfaceSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `StopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated StopShiftSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ThinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ThinLensSeidelPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `BestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated BestFormShapePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ComposePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ComposePropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `TraceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated TraceRayPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `DeterminantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated DeterminantPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `MatrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated MatrixPowerPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation, uint n)
```

### `TransformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated TransformQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `ModeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated ModeOverlapPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RoundTripQPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RoundTripGouyPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

### `RoundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

```csharp
Propagated RoundTripStabilityPropagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation)
```

<!-- propagate sections end -->

## Release notes

The newest entry is first.

- **0.1.2 (2026-12-23), repository:** the C# assembly is in the repository. It has each function of the C library in the `double` and `float` forms, one exception class with the error kind and the fields of the C error detail, and a loader that reads `RICEMATH_PARAXIAL_LIB`.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).
The sources of this assembly are at [github.com/ricemath/ricemath-paraxial/tree/main/csharp](https://github.com/ricemath/ricemath-paraxial/tree/main/csharp).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

Use these relations for rays close to the optical axis and small angles.
They do not model full lens design, glass dispersion tables, or large-angle beam propagation.
Each method uses its own memory for one call. You can call the methods from many threads at once.
The tests are a console program in `csharp/tests`. It returns a non-zero exit code when a check fails.
They replay the test fixtures of the repository, check the exception, call the library from 4 threads, and check that each function of the C header has a C# method or an entry in the list above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not callable from C#: `rm_paraxial_waist_after_system_ratio`, `rm_paraxial_waist_after_system_i64`, `rm_paraxial_mode_matching_distances_ratio`, `rm_paraxial_mode_matching_distances_i64`, `rm_paraxial_cardinal_points_ratio`, `rm_paraxial_cardinal_points_i64`, `rm_paraxial_system_image_ratio`, `rm_paraxial_system_image_i64`, `rm_paraxial_matrix_from_cardinal_ratio`, `rm_paraxial_matrix_from_cardinal_i64`, `rm_paraxial_g_parameter_ratio`, `rm_paraxial_g_parameter_i64`, `rm_paraxial_cavity_waist_ratio`, `rm_paraxial_cavity_waist_i64`, `rm_paraxial_mirror_spot_radii_ratio`, `rm_paraxial_mirror_spot_radii_i64`, `rm_paraxial_gouy_phase_one_pass_ratio`, `rm_paraxial_gouy_phase_one_pass_i64`, `rm_paraxial_rayleigh_range_ratio`, `rm_paraxial_rayleigh_range_i64`, `rm_paraxial_beam_radius_ratio`, `rm_paraxial_beam_radius_i64`, `rm_paraxial_wavefront_curvature_ratio`, `rm_paraxial_wavefront_curvature_i64`, `rm_paraxial_gouy_phase_ratio`, `rm_paraxial_gouy_phase_i64`, `rm_paraxial_divergence_half_angle_ratio`, `rm_paraxial_divergence_half_angle_i64`, `rm_paraxial_waist_from_beam_ratio`, `rm_paraxial_waist_from_beam_i64`, `rm_paraxial_rayleigh_range_m2_ratio`, `rm_paraxial_rayleigh_range_m2_i64`, `rm_paraxial_divergence_half_angle_m2_ratio`, `rm_paraxial_divergence_half_angle_m2_i64`, `rm_paraxial_gouy_phase_hermite_gauss_ratio`, `rm_paraxial_gouy_phase_hermite_gauss_i64`, `rm_paraxial_gouy_phase_laguerre_gauss_ratio`, `rm_paraxial_gouy_phase_laguerre_gauss_i64`, `rm_paraxial_thick_lens_matrix_ratio`, `rm_paraxial_thick_lens_matrix_i64`, `rm_paraxial_thick_lens_focal_length_ratio`, `rm_paraxial_thick_lens_focal_length_i64`, `rm_paraxial_thin_lens_image_ratio`, `rm_paraxial_thin_lens_image_i64`, `rm_paraxial_abbe_number_ratio`, `rm_paraxial_abbe_number_i64`, `rm_paraxial_partial_dispersion_ratio`, `rm_paraxial_partial_dispersion_i64`, `rm_paraxial_axial_colour_ratio`, `rm_paraxial_axial_colour_i64`, `rm_paraxial_achromat_powers_ratio`, `rm_paraxial_achromat_powers_i64`, `rm_paraxial_secondary_spectrum_ratio`, `rm_paraxial_secondary_spectrum_i64`, `rm_paraxial_propagation_ratio`, `rm_paraxial_propagation_i64`, `rm_paraxial_thin_lens_ratio`, `rm_paraxial_thin_lens_i64`, `rm_paraxial_curved_mirror_ratio`, `rm_paraxial_curved_mirror_i64`, `rm_paraxial_curved_interface_ratio`, `rm_paraxial_curved_interface_i64`, `rm_paraxial_grin_medium_ratio`, `rm_paraxial_grin_medium_i64`, `rm_paraxial_real_refract_ratio`, `rm_paraxial_real_refract_i64`, `rm_paraxial_real_transfer_ratio`, `rm_paraxial_real_transfer_i64`, `rm_paraxial_hermite_gauss_amplitude_ratio`, `rm_paraxial_hermite_gauss_amplitude_i64`, `rm_paraxial_hermite_gauss_intensity_ratio`, `rm_paraxial_hermite_gauss_intensity_i64`, `rm_paraxial_laguerre_gauss_amplitude_ratio`, `rm_paraxial_laguerre_gauss_amplitude_i64`, `rm_paraxial_laguerre_gauss_intensity_ratio`, `rm_paraxial_laguerre_gauss_intensity_i64`, `rm_paraxial_surface_seidel_ratio`, `rm_paraxial_surface_seidel_i64`, `rm_paraxial_stop_shift_seidel_ratio`, `rm_paraxial_stop_shift_seidel_i64`, `rm_paraxial_thin_lens_seidel_ratio`, `rm_paraxial_thin_lens_seidel_i64`, `rm_paraxial_best_form_shape_ratio`, `rm_paraxial_best_form_shape_i64` — the forms of this language come with its own task.
