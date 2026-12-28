# paraxial for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`RiceMathParaxial` is the Swift package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `Paraxial.thinLensImage` tells you where the image forms and how big it is.

The package is for Swift 6 on Linux. It calls the C library of the same repository.
It has no other package. The parts for iPhone and Mac are not in this release.

## Install

The package is not in a package index. Do these steps:

1. Build the C library with cargo: `cargo build --release -p ricemath-paraxial-capi`.
   This makes `target/release/libricemath_paraxial_capi.so`.
2. Add the folder `swift/` of the repository as a path dependency in the `Package.swift` of your project, and name the library `RiceMathParaxial` in your target:

```text
dependencies: [.package(path: "../ricemath-paraxial/swift")],
targets: [.executableTarget(name: "App", dependencies: [
    .product(name: "RiceMathParaxial", package: "swift")])]
```

3. Tell the linker where the C library is. Build and run with the folder of the file from step 1 (here `LIB`):

```bash
swift build -Xlinker -L$LIB -Xlinker -rpath -Xlinker $LIB
```

The Swift part of the package does not have unsafe build flags, so you can use it as a path dependency.

## Quick start

This program does three things.
First, it sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres, and prints the new q parameter.
Second, it calls a function with a gap that is not a number, and prints the error.
Third, it calls a function with a number that has a standard deviation, and prints the result with its standard deviation and its note.

```swift
import Foundation
import RiceMathParaxial

// A beam with q parameter i metres goes through a lens with focal length 0.1 metres.
let lens = try Paraxial.thinLens(focalLength: 0.1)
let q = try Paraxial.transformQ(m: lens, q: Complex(re: 0.0, im: 1.0))
print(String(format: "transformQ: %.10g %.10g", q.re, q.im))

// A gap that is not a number is not valid. The call throws an error.
do {
    _ = try Paraxial.propagation(distance: Double.nan)
} catch let error as ParaxialError {
    print("kind: \(error.kind)")
    print("field: \(error.field); reason: \(error.reason)")
    print("position: \(error.position ?? -1)")
    print("error: \(error)")
}

// A focal length with a standard deviation gives a power with a standard deviation.
let power = try ParaxialUncertain.thinLensUncertain(
    focalLength: Measured(value: 0.1, stdDev: 0.001))
print(String(format: "c: %.6g +- %.6g note %d", power.c.value, power.c.stdDev, power.c.note))
```

```text
transformQ: -0.09900990099 0.009900990099
kind: invalidInput
field: distance; reason: must be finite
position: 0
error: invalidInput distance: must be finite
c: -10 +- 0.1 note 0
```

Each function is a static function of the enum `Paraxial`. A function has two forms with the same name: one for `Double` and one for `Float`. Swift picks the form from the type of the numbers that you give.
A result is a struct with read-only values and it is `Sendable`, so you can send it to another thread. A function with one number as result gives a `Double` or a `Float`.
You can call the functions from many threads at the same time: the library keeps no state.

## How to read an error

A function throws a `ParaxialError` when the C library rejects the input or has no value.
The error has these parts:

- `kind`: the error kind, a case of the enum `ParaxialErrorKind`: `invalidInput`, `noValue`, `nullPointer`, `panic` or `unknownError`.
- `field`: the name of the input that is not valid.
- `reason`: a short text that says why.
- `position`: the place of the argument in the C call, counted from 0, or `nil`.
- `code`: the status code of the C library.

Use `do` and `catch`, as the example above does. The function `libraryVersion()` gives the version text of the C library.

## How to read a result with a standard deviation

A function whose name ends with `Uncertain` takes numbers with a standard deviation and gives numbers with a standard deviation.
An input is a `Measured` struct: `Measured(value: 0.1, stdDev: 0.001)`. A result number is a `MeasuredOut` struct with three parts: `value`, `stdDev` and `note`. The `Float` form uses `MeasuredF32` and `MeasuredOutF32`.
These functions are in the enum `ParaxialUncertain`.

Read `note` after every call, or read the property `report`. A `note` of 0 (`report` is `nil`) means the library has nothing to report.
Any other number is a report, not an error: the call still gives a result.
A `report` has `nearLimit` (true when the input is near a limit of the method, false when no result is possible for that number) and `position` (the input that causes it, counted from 0).

A function whose name ends with `Propagate` takes the arrays `values` and `stdDev`, and an optional correlation matrix `corr` (row by row, or `nil`).
It gives a `Propagated` struct. The part `result` is the result with its standard deviation. The part `gradient` is the gradient of each output by each input, row by row.
When an array has the wrong size, the function throws an error of kind `invalidInput` with the field `values`.

## Functions

Each line lists the calls of one function. The form with a standard deviation (`Uncertain`) and the form with a correlation matrix (`Propagate`) share the line of the function. The `Float` form has the same name as the `Double` form.
Lengths share one unit. Angles are in radians. Curvature is 1 divided by the radius.

<!-- function table begin (tools/gen_swift.py) -->

| Function | Inputs | Result |
| --- | --- | --- |
| `propagation`, `propagationUncertain`, `propagationPropagate` | `distance`: length of the gap, in your length unit | A ray matrix |
| `thinLens`, `thinLensUncertain`, `thinLensPropagate` | `focalLength`: focal length, in your length unit | A ray matrix |
| `curvedMirror`, `curvedMirrorUncertain`, `curvedMirrorPropagate` | `curvature`: one divided by the mirror radius, in 1 per your length unit | A ray matrix |
| `curvedInterface`, `curvedInterfaceUncertain`, `curvedInterfacePropagate` | `curvature`: one divided by the radius, in 1 per your length unit; `indexBefore`: refractive index in front of the surface, above 0; `indexAfter`: refractive index behind the surface, above 0 | A ray matrix |
| `compose`, `composeUncertain`, `composePropagate` | `second`: the matrix of the part that light meets second; `first`: the matrix of the part that light meets first | A ray matrix |
| `traceRay`, `traceRayUncertain`, `traceRayPropagate` | `m`: the system matrix, with finite elements; `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr> | A ray with the new height and slope |
| `determinant`, `determinantUncertain`, `determinantPropagate` | `m`: a matrix with finite elements | One number |
| `rayleighRange`, `rayleighRangeUncertain`, `rayleighRangePropagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index of the medium | The Rayleigh range, in your length unit |
| `beamRadius`, `beamRadiusUncertain`, `beamRadiusPropagate` | `waistRadius`: radius at the waist, in your length unit; `rayleighRange`: the Rayleigh range, in the same unit; `z`: distance from the waist, in the same unit | The beam radius at `z`, in your length unit |
| `wavefrontCurvature`, `wavefrontCurvatureUncertain`, `wavefrontCurvaturePropagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit | The curvature, in 1 per your length unit |
| `gouyPhase`, `gouyPhaseUncertain`, `gouyPhasePropagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit | The phase, in radians |
| `divergenceHalfAngle`, `divergenceHalfAngleUncertain`, `divergenceHalfAnglePropagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | The half angle, in radians |
| `waistFromBeam`, `waistFromBeamUncertain`, `waistFromBeamPropagate` | `beamRadius`: radius at the measured place, in your length unit; `curvature`: wave front curvature there, in 1 per your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | A waist: its radius and its distance from the measured place |
| `transformQ`, `transformQUncertain`, `transformQPropagate` | `m`: the system matrix; `q`: the q parameter of the beam before the system, a complex number with finite parts | The q parameter after the system |
| `waistAfterSystem`, `waistAfterSystemUncertain`, `waistAfterSystemPropagate` | `m`: the system matrix; `waist`: the waist before the system: its radius and its position; `wavelength`: vacuum wavelength, in your length unit; `indexIn`: index before the system, above 0; `indexOut`: index after the system, above 0 | The new waist: its radius and its position |
| `gParameter`, `gParameterUncertain`, `gParameterPropagate` | `length`: distance between the mirrors, in your length unit; `curvature`: mirror curvature, in 1 per your length unit | The g number |
| `cavityWaist`, `cavityWaistUncertain`, `cavityWaistPropagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit; `wavelength`: wavelength in the cavity, in the same length unit | A waist: its radius and its distance from the first mirror |
| `gouyPhaseOnePass`, `gouyPhaseOnePassUncertain`, `gouyPhaseOnePassPropagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit | The phase, in radians |
| `thickLensMatrix`, `thickLensMatrixUncertain`, `thickLensMatrixPropagate` | `curvature1`: curvature of the first face, in 1 per your length unit; `curvature2`: curvature of the second face, in 1 per your length unit; `thickness`: thickness on the axis, in your length unit; `lensIndex`: index of the glass, above 0; `mediumIndex`: index around the lens, above 0 | A ray matrix |
| `thickLensFocalLength`, `thickLensFocalLengthUncertain`, `thickLensFocalLengthPropagate` | `curvature1`: curvature of the first face, in 1 per your length unit; `curvature2`: curvature of the second face, in 1 per your length unit; `thickness`: thickness on the axis, in your length unit; `lensIndex`: index of the glass, above 0; `mediumIndex`: index around the lens, above 0 | The focal length, in your length unit |
| `thinLensImage`, `thinLensImageUncertain`, `thinLensImagePropagate` | `focalLength`: focal length, in your length unit; `objectDistance`: distance from the object to the lens, in the same unit | An image: its distance behind the lens and its magnification |
| `cardinalPoints`, `cardinalPointsUncertain`, `cardinalPointsPropagate` | `m`: the system matrix; `indexIn`: index in front of the system; `indexOut`: index behind the system | The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr> |
| `surfaceSeidel`, `surfaceSeidelUncertain`, `surfaceSeidelPropagate` | `curvature`: curvature of the surface, in 1 per your length unit; `indexBefore`: index before the surface, above 0; `indexAfter`: index after the surface, above 0; `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope; `chief`: the chief ray (a ray through the centre of the opening), as height and slope | The five Seidel sums for the surface |
| `grinMedium`, `grinMediumUncertain`, `grinMediumPropagate` | `length`: length of the rod, in your length unit; `gradient`: strength of the index change, in 1 per your length unit | A ray matrix |
| `realRefract`, `realRefractUncertain`, `realRefractPropagate` | `curvature`: one divided by the radius, in 1 per your length unit; `indexBefore`: index before the surface, above 0; `indexAfter`: index after the surface, above 0; `ray`: the height and the tangent of the slope angle | A ray after the surface |
| `realTransfer`, `realTransferUncertain`, `realTransferPropagate` | `distance`: length of the gap, in your length unit; `ray`: the height and the tangent of the slope angle | A ray at the end of the gap |
| `abbeNumber`, `abbeNumberUncertain`, `abbeNumberPropagate` | `indexD`: index at the yellow d line; `indexF`: index at the blue F line; `indexC`: index at the red C line | The Abbe number |
| `partialDispersion`, `partialDispersionUncertain`, `partialDispersionPropagate` | `indexShort`: index at the shorter wavelength; `indexLong`: index at the longer wavelength; `indexF`: index at the F line; `indexC`: index at the C line | The partial dispersion, a number without a unit |
| `axialColour`, `axialColourUncertain`, `axialColourPropagate` | `focalLength`: focal length, in your length unit; `abbe`: Abbe number of the glass | The focus shift, in your length unit |
| `secondarySpectrum`, `secondarySpectrumUncertain`, `secondarySpectrumPropagate` | `focalLength`: focal length of the pair, in your length unit; `partial1`: partial dispersion of the first glass; `abbe1`: Abbe number of the first glass; `partial2`: partial dispersion of the second glass; `abbe2`: Abbe number of the second glass | The focus shift that stays, in your length unit |
| `stopShiftSeidel`, `stopShiftSeidelUncertain`, `stopShiftSeidelPropagate` | `sums`: the five Seidel sums for the first stop place; `e`: the stop shift, a number without a unit | The five Seidel sums for the new stop place |
| `thinLensSeidel`, `thinLensSeidelUncertain`, `thinLensSeidelPropagate` | `power`: power of the lens, in 1 per your length unit; `lensIndex`: index of the glass; `shape`: the shape factor of the lens; `position`: the object position factor; `height`: marginal ray height at the lens, in your length unit; `lagrange`: the Lagrange invariant of the system | The five Seidel sums for the lens |
| `bestFormShape`, `bestFormShapeUncertain`, `bestFormShapePropagate` | `lensIndex`: index of the glass; `position`: the object position factor | The shape factor of the best lens |
| `modeOverlap`, `modeOverlapUncertain`, `modeOverlapPropagate` | `q1`: the q parameter of the first beam; `q2`: the q parameter of the second beam | A number from 0 to 1 |
| `systemImage`, `systemImageUncertain`, `systemImagePropagate` | `m`: the system matrix, from the object plane to the image plane; `objectDistance`: distance from the front of the system to the object, in your length unit | An image: its distance and its magnification |
| `matrixFromCardinal`, `matrixFromCardinalUncertain`, `matrixFromCardinalPropagate` | `power`: the power of the system, in 1 per your length unit; `frontPrincipalPoint`: place of the front principal point, in your length unit; `backPrincipalPoint`: place of the back principal point, in the same unit; `indexIn`: index in front; `indexOut`: index behind | A ray matrix |
| `roundTripStability`, `roundTripStabilityUncertain`, `roundTripStabilityPropagate` | `m`: the matrix of one full round trip | A number |
| `roundTripQ`, `roundTripQUncertain`, `roundTripQPropagate` | `m`: the matrix of one full round trip | The q parameter of the repeating beam, a complex number |
| `roundTripGouy`, `roundTripGouyUncertain`, `roundTripGouyPropagate` | `m`: the matrix of one full round trip | The phase, in radians |
| `rayleighRangeM2`, `rayleighRangeM2Uncertain`, `rayleighRangeM2Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index; `m2`: the M squared value | The Rayleigh range, in your length unit |
| `divergenceHalfAngleM2`, `divergenceHalfAngleM2Uncertain`, `divergenceHalfAngleM2Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index; `m2`: the M squared value | The half angle, in radians |
| `gouyPhaseHermiteGauss`, `gouyPhaseHermiteGaussUncertain`, `gouyPhaseHermiteGaussPropagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit; `m`: mode number across, a whole number of 0 or more; `n`: mode number up and down, a whole number of 0 or more | The phase, in radians |
| `gouyPhaseLaguerreGauss`, `gouyPhaseLaguerreGaussUncertain`, `gouyPhaseLaguerreGaussPropagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit; `p`: ring number, a whole number of 0 or more; `l`: twist number, any whole number | The phase, in radians |
| `matrixPower`, `matrixPowerUncertain`, `matrixPowerPropagate` | `m`: the matrix of one pass, with finite elements; `n`: the number of passes, a whole number of 0 or more | A ray matrix |
| `hermiteGaussAmplitude` | `l`, `m`: whole mode orders, 0 to 10000; `x`, `y`: transverse offsets, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `hermiteGaussIntensity` | `l`, `m`: whole mode orders, 0 to 10000; `x`, `y`: transverse offsets, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | The intensity, in 1 per square length unit |
| `laguerreGaussAmplitude` | `p`: ring number, 0 to 10000; `l`: twist number, whole, size at most 10000; `r`: radius, 0 or more; `phi`: angle in radians, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `laguerreGaussIntensity` | `p`: ring number, 0 to 10000; `l`: twist number, whole, size at most 10000; `r`: radius, 0 or more; `phi`: angle in radians, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | The intensity, in 1 per square length unit |
| `ellipticalGaussAmplitude` | `x`, `y`: transverse offsets, finite; `z`: distance on the beam axis, finite; `waistX`, `waistY`: waist radii, above 0; `z0X`, `z0Y`: focus positions, finite; `wavelength`, `index`: above 0 and finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `mirrorSpotRadii`, `mirrorSpotRadiiUncertain`, `mirrorSpotRadiiPropagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit; `wavelength`: wavelength in the cavity, in the same length unit | Two radii: on the first mirror and on the second mirror |
| `modeMatchingDistances`, `modeMatchingDistancesUncertain`, `modeMatchingDistancesPropagate` | `waistIn`: radius of the first waist, in your length unit; `waistOut`: radius of the wanted waist, in the same unit; `focalLength`: focal length of the lens, in the same unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | Two distances: from the first waist to the lens, and from the lens to the new waist |
| `achromatPowers`, `achromatPowersUncertain`, `achromatPowersPropagate` | `power`: the wanted power of the pair, in 1 per your length unit; `abbe1`: Abbe number of the first glass; `abbe2`: Abbe number of the second glass | Two powers: one for each lens |
| `systemSeidel` | `curvatures`: a list with the curvature of each surface, in 1 per your length unit; `indices`: a list with the index after each surface; `gaps`: a list with the distance from each surface to the next one, in your length unit; `marginal`: the marginal ray at the first surface; `chief`: the chief ray at the first surface | The five Seidel sums for the whole system |
| `systemMatrix` | `elements`: a list of matrices in the order that the light meets them | A ray matrix |

<!-- function table end -->

<!-- function sections begin (tools/gen_swift.py) -->

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

### `thinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

### `curvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

### `curvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

### `grinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

### `matrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

### `systemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

### `traceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

### `realRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

### `realTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

### `rayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

### `beamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

### `wavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

### `gouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

### `divergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

### `waistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

### `rayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

### `divergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

### `gouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

### `gouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

### `hermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

### `hermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

### `laguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

### `laguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

### `ellipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

### `transformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

### `waistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

### `modeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

### `modeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

### `gParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

### `cavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

### `mirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

### `gouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

### `roundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

### `roundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

### `roundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

### `thickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

### `thickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

### `thinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

### `abbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

### `partialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

### `axialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

### `achromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

### `secondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

### `cardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

### `systemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

### `matrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

### `surfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

### `systemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

### `stopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

### `thinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

### `bestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

### `rayleighRangeUncertain`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result and its standard deviation. Use it when the inputs are measured.

### `rayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `beamRadiusUncertain`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result and its standard deviation. Use it when the inputs are measured.

### `beamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `wavefrontCurvatureUncertain`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result and its standard deviation. Use it when the inputs are measured.

### `wavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `gouyPhaseUncertain`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result and its standard deviation. Use it when the inputs are measured.

### `gouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `waistAfterSystemUncertain`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result and its standard deviation. Use it when the inputs are measured.

### `waistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `modeMatchingDistancesUncertain`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result and its standard deviation. Use it when the inputs are measured.

### `modeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `systemImageUncertain`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result and its standard deviation. Use it when the inputs are measured.

### `systemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `cardinalPointsUncertain`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result and its standard deviation. Use it when the inputs are measured.

### `cardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `matrixFromCardinalUncertain`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result and its standard deviation. Use it when the inputs are measured.

### `matrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `gParameterUncertain`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result and its standard deviation. Use it when the inputs are measured.

### `gParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `gouyPhaseOnePassUncertain`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result and its standard deviation. Use it when the inputs are measured.

### `gouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `cavityWaistUncertain`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result and its standard deviation. Use it when the inputs are measured.

### `cavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `mirrorSpotRadiiUncertain`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result and its standard deviation. Use it when the inputs are measured.

### `mirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

### `divergenceHalfAngleUncertain`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation. Use it when the inputs are measured.

### `divergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

### `waistFromBeamUncertain`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation. Use it when the inputs are measured.

### `waistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

### `rayleighRangeM2Uncertain`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation. Use it when the inputs are measured.

### `rayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

### `divergenceHalfAngleM2Uncertain`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation. Use it when the inputs are measured.

### `divergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

### `gouyPhaseHermiteGaussUncertain`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation. Use it when the inputs are measured.

### `gouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

### `gouyPhaseLaguerreGaussUncertain`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation. Use it when the inputs are measured.

### `gouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

### `thickLensMatrixUncertain`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation. Use it when the inputs are measured.

### `thickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

### `thickLensFocalLengthUncertain`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation. Use it when the inputs are measured.

### `thickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

### `thinLensImageUncertain`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation. Use it when the inputs are measured.

### `thinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

### `abbeNumberUncertain`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation. Use it when the inputs are measured.

### `abbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

### `partialDispersionUncertain`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation. Use it when the inputs are measured.

### `partialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

### `axialColourUncertain`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation. Use it when the inputs are measured.

### `axialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

### `achromatPowersUncertain`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation. Use it when the inputs are measured.

### `achromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

### `secondarySpectrumUncertain`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

### `secondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

### `propagationUncertain`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

### `propagationPropagate`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

### `thinLensUncertain`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

### `thinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

### `curvedMirrorUncertain`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

### `curvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

### `curvedInterfaceUncertain`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

### `curvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

### `grinMediumUncertain`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

### `grinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

### `realRefractUncertain`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

### `realRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

### `realTransferUncertain`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

### `realTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

### `surfaceSeidelUncertain`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

### `surfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

### `stopShiftSeidelUncertain`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

### `stopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

### `thinLensSeidelUncertain`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

### `thinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

### `bestFormShapeUncertain`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

### `bestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

### `composeUncertain`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation. Use it when the inputs are measured.

### `composePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

### `determinantUncertain`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation. Use it when the inputs are measured.

### `determinantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

### `matrixPowerUncertain`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation. Use it when the inputs are measured.

### `matrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

### `traceRayUncertain`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation. Use it when the inputs are measured.

### `traceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

### `transformQUncertain`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation. Use it when the inputs are measured.

### `transformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

### `modeOverlapUncertain`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation. Use it when the inputs are measured.

### `modeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

### `roundTripQUncertain`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation. Use it when the inputs are measured.

### `roundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

### `roundTripGouyUncertain`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation. Use it when the inputs are measured.

### `roundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

### `roundTripStabilityUncertain`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation. Use it when the inputs are measured.

### `roundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

Not in this language: 

<!-- function sections end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
