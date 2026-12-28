# paraxial for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`RiceMath\Paraxial` is the PHP package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The method `Paraxial::thinLensImage` tells you where the image forms and how big it is.

The package calls the C library of the same repository with the FFI extension of PHP.
It needs PHP 8.2 or later and `ext-ffi`. It has no other package.

## Install

The package is not in a package index. Do these steps:

1. Copy the folder `php/` of the repository to your project.
2. Build the C library with cargo: `cargo build --release -p ricemath-paraxial-capi`.
   This makes `target/release/libricemath_paraxial_capi.so` (the name is `.dylib` on macOS and `.dll` on Windows).
3. Add the folder as a Composer path repository in your `composer.json`, then require the package by name `ricemath/paraxial`:

```json
{
    "repositories": [{"type": "path", "url": "php"}],
    "require": {"ricemath/paraxial": "*"}
}
```

4. Tell the package where the library is. The package looks in this order:
   1. The environment variable `RICEMATH_PARAXIAL_LIB`: the full path of the library file.
   2. The folder `php/lib/`: put the library file there.
   3. The system search of your computer (for example `LD_LIBRARY_PATH`).

   When no place works, the package throws a `ParaxialException` of kind `LibraryNotFound`. The message lists what it tried.

### The setting `ffi.enable`

PHP allows FFI in a command line program only when `ffi.enable` is `1` or `true`. Run a program like this:

```text
php -d ffi.enable=1 program.php
```

For a web server (PHP-FPM or Apache), the default value `preload` allows FFI only in a preload script.
You have two choices:

- Set `ffi.enable=1` in `php.ini`. This allows FFI in every script of that server. Do this only when you trust all the scripts.
- Keep `ffi.enable=preload`, and name a preload script in `opcache.preload`. The script loads the library one time when the server starts. For example, it has these lines: `require '/path/to/php/src/autoload.php';` and `RiceMath\Paraxial\Paraxial::version();`.
  Opcache must be on. The preload script runs as the server user, and the library file must be readable by it.

## Quick start

This program sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres.
At the input plane, the beam is at its waist and its Rayleigh range is 1 metre.
The program prints the new q parameter in metres.

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Paraxial\Complex;
use RiceMath\Paraxial\Paraxial;
use RiceMath\Paraxial\RayMatrix;

$lens = new RayMatrix(1.0, 0.0, -10.0, 1.0);
$q = Paraxial::transformQ($lens, new Complex(0.0, 1.0));
printf("transformQ: %.10g %.10g\n", $q->re, $q->im);
```

```text
transformQ: -0.09900990099 0.009900990099
```

Each function is a static method of the class `Paraxial`. A method that has a `float` form has the same name with `F32` at the end.
A result is a read-only object. A method with one number as result gives a PHP `float`.

## How to read an error

A method throws `ParaxialException` when the C library rejects the input or has no value.
The exception has these parts:

- `kind`: the error kind, a case of the enum `ErrorKind`: `InvalidInput`, `NoValue`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`.
- `field`: the name of the input that is not valid.
- `reason`: a short text that says why.
- `position`: the place of the argument in the call, counted from 0, or `null`.
- `expected`, `found`, `index`: whole numbers that the library gives for some errors. Each one is `null` when the library gives none.
- `expectedValue`, `foundValue`: the same for numbers with a fraction.

The package never gives you a status code as a number.
This program shows an error. A gap of NaN (not a number) is not valid.

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Paraxial\Paraxial;
use RiceMath\Paraxial\ParaxialException;

try {
    Paraxial::propagation(NAN);
} catch (ParaxialException $e) {
    printf("kind: %s\n", $e->kind->value);
    printf("field: %s; reason: %s\n", $e->field, $e->reason);
    printf("position: %d\n", $e->position);
    printf("error: %s\n", $e->getMessage());
}
```

```text
kind: INVALID_INPUT
field: distance; reason: must be finite
position: 0
error: INVALID_INPUT distance: must be finite
```

## How to read a result with a standard deviation

A call whose name ends with `U` takes numbers with a standard deviation and gives numbers with a standard deviation.
An input is a `Measured` object: `new Measured($value, $stdDev)`. A result number is a `MeasuredOut` object with three parts: `value`, `stdDev` and `note`.

Read `note` after every call. A `note` of 0 means the library has nothing to report.
Any other number is a report, not an error: the call still gives a result.
`ParaxialUncertain::noteText($note)` gives the text of the report.

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Paraxial\Measured;
use RiceMath\Paraxial\ParaxialUncertain;

$m = ParaxialUncertain::thinLensU(new Measured(0.1, 0.001));
printf("c: %.6g +- %.6g note %d\n", $m->c->value, $m->c->stdDev, $m->c->note);
```

```text
c: -10 +- 0.1 note 0
```

A call whose name ends with `Propagate` takes the lists `$values` and `$stdDev`, and an optional correlation matrix `$corr` (a list of rows, or `null`).
When you pass a variable as the last argument, the call writes the gradient of each output by each input into it, as a list of rows.

## Functions

Each line lists the calls of one function. The forms `F32` (numbers of type `float`), `U` (with a standard deviation) and `Propagate` (with correlation) share the line of the function.
Lengths share one unit. Angles are in radians. Curvature is 1 divided by the radius.

<!-- function table begin (tools/gen_php.py) -->

| Function | Inputs | Result |
| --- | --- | --- |
| `propagation`, `propagationF32`, `propagationU`, `propagationPropagate`, `propagationF32U`, `propagationF32Propagate` | `distance`: length of the gap, in your length unit | A ray matrix |
| `thinLens`, `thinLensF32`, `thinLensU`, `thinLensPropagate`, `thinLensF32U`, `thinLensF32Propagate` | `focalLength`: focal length, in your length unit | A ray matrix |
| `curvedMirror`, `curvedMirrorF32`, `curvedMirrorU`, `curvedMirrorPropagate`, `curvedMirrorF32U`, `curvedMirrorF32Propagate` | `curvature`: one divided by the mirror radius, in 1 per your length unit | A ray matrix |
| `curvedInterface`, `curvedInterfaceF32`, `curvedInterfaceU`, `curvedInterfacePropagate`, `curvedInterfaceF32U`, `curvedInterfaceF32Propagate` | `curvature`: one divided by the radius, in 1 per your length unit; `indexBefore`: refractive index in front of the surface, above 0; `indexAfter`: refractive index behind the surface, above 0 | A ray matrix |
| `compose`, `composeF32`, `composeU`, `composePropagate`, `composeF32U`, `composeF32Propagate` | `second`: the matrix of the part that light meets second; `first`: the matrix of the part that light meets first | A ray matrix |
| `traceRay`, `traceRayF32`, `traceRayU`, `traceRayPropagate`, `traceRayF32U`, `traceRayF32Propagate` | `m`: the system matrix, with finite elements; `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr> | A ray with the new height and slope |
| `determinant`, `determinantF32`, `determinantU`, `determinantPropagate`, `determinantF32U`, `determinantF32Propagate` | `m`: a matrix with finite elements | One number |
| `rayleighRange`, `rayleighRangeF32`, `rayleighRangeU`, `rayleighRangePropagate`, `rayleighRangeF32U`, `rayleighRangeF32Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index of the medium | The Rayleigh range, in your length unit |
| `beamRadius`, `beamRadiusF32`, `beamRadiusU`, `beamRadiusPropagate`, `beamRadiusF32U`, `beamRadiusF32Propagate` | `waistRadius`: radius at the waist, in your length unit; `rayleighRange`: the Rayleigh range, in the same unit; `z`: distance from the waist, in the same unit | The beam radius at `z`, in your length unit |
| `wavefrontCurvature`, `wavefrontCurvatureF32`, `wavefrontCurvatureU`, `wavefrontCurvaturePropagate`, `wavefrontCurvatureF32U`, `wavefrontCurvatureF32Propagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit | The curvature, in 1 per your length unit |
| `gouyPhase`, `gouyPhaseF32`, `gouyPhaseU`, `gouyPhasePropagate`, `gouyPhaseF32U`, `gouyPhaseF32Propagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit | The phase, in radians |
| `divergenceHalfAngle`, `divergenceHalfAngleF32`, `divergenceHalfAngleU`, `divergenceHalfAnglePropagate`, `divergenceHalfAngleF32U`, `divergenceHalfAngleF32Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | The half angle, in radians |
| `waistFromBeam`, `waistFromBeamF32`, `waistFromBeamU`, `waistFromBeamPropagate`, `waistFromBeamF32U`, `waistFromBeamF32Propagate` | `beamRadius`: radius at the measured place, in your length unit; `curvature`: wave front curvature there, in 1 per your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | A waist: its radius and its distance from the measured place |
| `transformQ`, `transformQF32`, `transformQU`, `transformQPropagate`, `transformQF32U`, `transformQF32Propagate` | `m`: the system matrix; `q`: the q parameter of the beam before the system, a complex number with finite parts | The q parameter after the system |
| `waistAfterSystem`, `waistAfterSystemF32`, `waistAfterSystemU`, `waistAfterSystemPropagate`, `waistAfterSystemF32U`, `waistAfterSystemF32Propagate` | `m`: the system matrix; `waist`: the waist before the system: its radius and its position; `wavelength`: vacuum wavelength, in your length unit; `indexIn`: index before the system, above 0; `indexOut`: index after the system, above 0 | The new waist: its radius and its position |
| `gParameter`, `gParameterF32`, `gParameterU`, `gParameterPropagate`, `gParameterF32U`, `gParameterF32Propagate` | `length`: distance between the mirrors, in your length unit; `curvature`: mirror curvature, in 1 per your length unit | The g number |
| `cavityWaist`, `cavityWaistF32`, `cavityWaistU`, `cavityWaistPropagate`, `cavityWaistF32U`, `cavityWaistF32Propagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit; `wavelength`: wavelength in the cavity, in the same length unit | A waist: its radius and its distance from the first mirror |
| `gouyPhaseOnePass`, `gouyPhaseOnePassF32`, `gouyPhaseOnePassU`, `gouyPhaseOnePassPropagate`, `gouyPhaseOnePassF32U`, `gouyPhaseOnePassF32Propagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit | The phase, in radians |
| `thickLensMatrix`, `thickLensMatrixF32`, `thickLensMatrixU`, `thickLensMatrixPropagate`, `thickLensMatrixF32U`, `thickLensMatrixF32Propagate` | `curvature1`: curvature of the first face, in 1 per your length unit; `curvature2`: curvature of the second face, in 1 per your length unit; `thickness`: thickness on the axis, in your length unit; `lensIndex`: index of the glass, above 0; `mediumIndex`: index around the lens, above 0 | A ray matrix |
| `thickLensFocalLength`, `thickLensFocalLengthF32`, `thickLensFocalLengthU`, `thickLensFocalLengthPropagate`, `thickLensFocalLengthF32U`, `thickLensFocalLengthF32Propagate` | `curvature1`: curvature of the first face, in 1 per your length unit; `curvature2`: curvature of the second face, in 1 per your length unit; `thickness`: thickness on the axis, in your length unit; `lensIndex`: index of the glass, above 0; `mediumIndex`: index around the lens, above 0 | The focal length, in your length unit |
| `thinLensImage`, `thinLensImageF32`, `thinLensImageU`, `thinLensImagePropagate`, `thinLensImageF32U`, `thinLensImageF32Propagate` | `focalLength`: focal length, in your length unit; `objectDistance`: distance from the object to the lens, in the same unit | An image: its distance behind the lens and its magnification |
| `cardinalPoints`, `cardinalPointsF32`, `cardinalPointsU`, `cardinalPointsPropagate`, `cardinalPointsF32U`, `cardinalPointsF32Propagate` | `m`: the system matrix; `indexIn`: index in front of the system; `indexOut`: index behind the system | The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr> |
| `surfaceSeidel`, `surfaceSeidelF32`, `surfaceSeidelU`, `surfaceSeidelPropagate`, `surfaceSeidelF32U`, `surfaceSeidelF32Propagate` | `curvature`: curvature of the surface, in 1 per your length unit; `indexBefore`: index before the surface, above 0; `indexAfter`: index after the surface, above 0; `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope; `chief`: the chief ray (a ray through the centre of the opening), as height and slope | The five Seidel sums for the surface |
| `grinMedium`, `grinMediumF32`, `grinMediumU`, `grinMediumPropagate`, `grinMediumF32U`, `grinMediumF32Propagate` | `length`: length of the rod, in your length unit; `gradient`: strength of the index change, in 1 per your length unit | A ray matrix |
| `realRefract`, `realRefractF32`, `realRefractU`, `realRefractPropagate`, `realRefractF32U`, `realRefractF32Propagate` | `curvature`: one divided by the radius, in 1 per your length unit; `indexBefore`: index before the surface, above 0; `indexAfter`: index after the surface, above 0; `ray`: the height and the tangent of the slope angle | A ray after the surface |
| `realTransfer`, `realTransferF32`, `realTransferU`, `realTransferPropagate`, `realTransferF32U`, `realTransferF32Propagate` | `distance`: length of the gap, in your length unit; `ray`: the height and the tangent of the slope angle | A ray at the end of the gap |
| `abbeNumber`, `abbeNumberF32`, `abbeNumberU`, `abbeNumberPropagate`, `abbeNumberF32U`, `abbeNumberF32Propagate` | `indexD`: index at the yellow d line; `indexF`: index at the blue F line; `indexC`: index at the red C line | The Abbe number |
| `partialDispersion`, `partialDispersionF32`, `partialDispersionU`, `partialDispersionPropagate`, `partialDispersionF32U`, `partialDispersionF32Propagate` | `indexShort`: index at the shorter wavelength; `indexLong`: index at the longer wavelength; `indexF`: index at the F line; `indexC`: index at the C line | The partial dispersion, a number without a unit |
| `axialColour`, `axialColourF32`, `axialColourU`, `axialColourPropagate`, `axialColourF32U`, `axialColourF32Propagate` | `focalLength`: focal length, in your length unit; `abbe`: Abbe number of the glass | The focus shift, in your length unit |
| `secondarySpectrum`, `secondarySpectrumF32`, `secondarySpectrumU`, `secondarySpectrumPropagate`, `secondarySpectrumF32U`, `secondarySpectrumF32Propagate` | `focalLength`: focal length of the pair, in your length unit; `partial1`: partial dispersion of the first glass; `abbe1`: Abbe number of the first glass; `partial2`: partial dispersion of the second glass; `abbe2`: Abbe number of the second glass | The focus shift that stays, in your length unit |
| `stopShiftSeidel`, `stopShiftSeidelF32`, `stopShiftSeidelU`, `stopShiftSeidelPropagate`, `stopShiftSeidelF32U`, `stopShiftSeidelF32Propagate` | `sums`: the five Seidel sums for the first stop place; `e`: the stop shift, a number without a unit | The five Seidel sums for the new stop place |
| `thinLensSeidel`, `thinLensSeidelF32`, `thinLensSeidelU`, `thinLensSeidelPropagate`, `thinLensSeidelF32U`, `thinLensSeidelF32Propagate` | `power`: power of the lens, in 1 per your length unit; `lensIndex`: index of the glass; `shape`: the shape factor of the lens; `position`: the object position factor; `height`: marginal ray height at the lens, in your length unit; `lagrange`: the Lagrange invariant of the system | The five Seidel sums for the lens |
| `bestFormShape`, `bestFormShapeF32`, `bestFormShapeU`, `bestFormShapePropagate`, `bestFormShapeF32U`, `bestFormShapeF32Propagate` | `lensIndex`: index of the glass; `position`: the object position factor | The shape factor of the best lens |
| `modeOverlap`, `modeOverlapF32`, `modeOverlapU`, `modeOverlapPropagate`, `modeOverlapF32U`, `modeOverlapF32Propagate` | `q1`: the q parameter of the first beam; `q2`: the q parameter of the second beam | A number from 0 to 1 |
| `systemImage`, `systemImageF32`, `systemImageU`, `systemImagePropagate`, `systemImageF32U`, `systemImageF32Propagate` | `m`: the system matrix, from the object plane to the image plane; `objectDistance`: distance from the front of the system to the object, in your length unit | An image: its distance and its magnification |
| `matrixFromCardinal`, `matrixFromCardinalF32`, `matrixFromCardinalU`, `matrixFromCardinalPropagate`, `matrixFromCardinalF32U`, `matrixFromCardinalF32Propagate` | `power`: the power of the system, in 1 per your length unit; `frontPrincipalPoint`: place of the front principal point, in your length unit; `backPrincipalPoint`: place of the back principal point, in the same unit; `indexIn`: index in front; `indexOut`: index behind | A ray matrix |
| `roundTripStability`, `roundTripStabilityF32`, `roundTripStabilityU`, `roundTripStabilityPropagate`, `roundTripStabilityF32U`, `roundTripStabilityF32Propagate` | `m`: the matrix of one full round trip | A number |
| `roundTripQ`, `roundTripQF32`, `roundTripQU`, `roundTripQPropagate`, `roundTripQF32U`, `roundTripQF32Propagate` | `m`: the matrix of one full round trip | The q parameter of the repeating beam, a complex number |
| `roundTripGouy`, `roundTripGouyF32`, `roundTripGouyU`, `roundTripGouyPropagate`, `roundTripGouyF32U`, `roundTripGouyF32Propagate` | `m`: the matrix of one full round trip | The phase, in radians |
| `rayleighRangeM2`, `rayleighRangeM2F32`, `rayleighRangeM2U`, `rayleighRangeM2Propagate`, `rayleighRangeM2F32U`, `rayleighRangeM2F32Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index; `m2`: the M squared value | The Rayleigh range, in your length unit |
| `divergenceHalfAngleM2`, `divergenceHalfAngleM2F32`, `divergenceHalfAngleM2U`, `divergenceHalfAngleM2Propagate`, `divergenceHalfAngleM2F32U`, `divergenceHalfAngleM2F32Propagate` | `waistRadius`: radius of the waist, in your length unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index; `m2`: the M squared value | The half angle, in radians |
| `gouyPhaseHermiteGauss`, `gouyPhaseHermiteGaussF32`, `gouyPhaseHermiteGaussU`, `gouyPhaseHermiteGaussPropagate`, `gouyPhaseHermiteGaussF32U`, `gouyPhaseHermiteGaussF32Propagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit; `m`: mode number across, a whole number of 0 or more; `n`: mode number up and down, a whole number of 0 or more | The phase, in radians |
| `gouyPhaseLaguerreGauss`, `gouyPhaseLaguerreGaussF32`, `gouyPhaseLaguerreGaussU`, `gouyPhaseLaguerreGaussPropagate`, `gouyPhaseLaguerreGaussF32U`, `gouyPhaseLaguerreGaussF32Propagate` | `rayleighRange`: the Rayleigh range, in your length unit; `z`: distance from the waist, in the same unit; `p`: ring number, a whole number of 0 or more; `l`: twist number, any whole number | The phase, in radians |
| `matrixPower`, `matrixPowerF32`, `matrixPowerU`, `matrixPowerPropagate`, `matrixPowerF32U`, `matrixPowerF32Propagate` | `m`: the matrix of one pass, with finite elements; `n`: the number of passes, a whole number of 0 or more | A ray matrix |
| `hermiteGaussAmplitude`, `hermiteGaussAmplitudeF32` | `l`, `m`: whole mode orders, 0 to 10000; `x`, `y`: transverse offsets, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `hermiteGaussIntensity`, `hermiteGaussIntensityF32` | `l`, `m`: whole mode orders, 0 to 10000; `x`, `y`: transverse offsets, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | The intensity, in 1 per square length unit |
| `laguerreGaussAmplitude`, `laguerreGaussAmplitudeF32` | `p`: ring number, 0 to 10000; `l`: twist number, whole, size at most 10000; `r`: radius, 0 or more; `phi`: angle in radians, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `laguerreGaussIntensity`, `laguerreGaussIntensityF32` | `p`: ring number, 0 to 10000; `l`: twist number, whole, size at most 10000; `r`: radius, 0 or more; `phi`: angle in radians, finite; `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0; `z`: distance from the waist, finite | The intensity, in 1 per square length unit |
| `ellipticalGaussAmplitude`, `ellipticalGaussAmplitudeF32` | `x`, `y`: transverse offsets, finite; `z`: distance on the beam axis, finite; `waistX`, `waistY`: waist radii, above 0; `z0X`, `z0Y`: focus positions, finite; `wavelength`, `index`: above 0 and finite | Two numbers: the real and the imaginary part, in 1 per length unit |
| `mirrorSpotRadii`, `mirrorSpotRadiiF32`, `mirrorSpotRadiiU`, `mirrorSpotRadiiPropagate`, `mirrorSpotRadiiF32U`, `mirrorSpotRadiiF32Propagate` | `length`: distance between the mirrors, in your length unit; `curvature1`: curvature of the first mirror, in 1 per your length unit; `curvature2`: curvature of the second mirror, in 1 per your length unit; `wavelength`: wavelength in the cavity, in the same length unit | Two radii: on the first mirror and on the second mirror |
| `modeMatchingDistances`, `modeMatchingDistancesF32`, `modeMatchingDistancesU`, `modeMatchingDistancesPropagate`, `modeMatchingDistancesF32U`, `modeMatchingDistancesF32Propagate` | `waistIn`: radius of the first waist, in your length unit; `waistOut`: radius of the wanted waist, in the same unit; `focalLength`: focal length of the lens, in the same unit; `wavelength`: vacuum wavelength, in the same unit; `index`: refractive index | Two distances: from the first waist to the lens, and from the lens to the new waist |
| `achromatPowers`, `achromatPowersF32`, `achromatPowersU`, `achromatPowersPropagate`, `achromatPowersF32U`, `achromatPowersF32Propagate` | `power`: the wanted power of the pair, in 1 per your length unit; `abbe1`: Abbe number of the first glass; `abbe2`: Abbe number of the second glass | Two powers: one for each lens |
| `systemSeidel`, `systemSeidelF32` | `curvatures`: a list with the curvature of each surface, in 1 per your length unit; `indices`: a list with the index after each surface; `gaps`: a list with the distance from each surface to the next one, in your length unit; `marginal`: the marginal ray at the first surface; `chief`: the chief ray at the first surface | The five Seidel sums for the whole system |
| `systemMatrix`, `systemMatrixF32` | `elements`: a list of matrices in the order that the light meets them | A ray matrix |
| `errorKind` | see the signature | text or whole number |
| `errorKindName` | see the signature | text or whole number |
| `version` | see the signature | text or whole number |
| `noteText` | see the signature | text or whole number |

<!-- function table end -->

<!-- function sections begin (tools/gen_php.py) -->

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**PHP:**

```php
public static function propagation(float $distance): RayMatrix
public static function propagationF32(float $distance): RayMatrix
```

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### `thinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**PHP:**

```php
public static function thinLens(float $focalLength): RayMatrix
public static function thinLensF32(float $focalLength): RayMatrix
```

**Inputs:** `focalLength`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focalLength` is 0, NaN or infinite.

### `curvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**PHP:**

```php
public static function curvedMirror(float $curvature): RayMatrix
public static function curvedMirrorF32(float $curvature): RayMatrix
```

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### `curvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**PHP:**

```php
public static function curvedInterface(float $curvature, float $indexBefore, float $indexAfter): RayMatrix
public static function curvedInterfaceF32(float $curvature, float $indexBefore, float $indexAfter): RayMatrix
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `indexBefore`: refractive index in front of the surface, above 0. `indexAfter`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**PHP:**

```php
public static function compose(RayMatrix $second, RayMatrix $first): RayMatrix
public static function composeF32(RayMatrix $second, RayMatrix $first): RayMatrix
```

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `grinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**PHP:**

```php
public static function grinMedium(float $length, float $gradient): RayMatrix
public static function grinMediumF32(float $length, float $gradient): RayMatrix
```

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `matrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**PHP:**

```php
public static function matrixPower(RayMatrix $m, int $n): RayMatrix
public static function matrixPowerF32(RayMatrix $m, int $n): RayMatrix
```

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### `systemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**PHP:**

```php
public static function systemMatrix(array $elements): RayMatrix
public static function systemMatrixF32(array $elements): RayMatrix
```

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

### `traceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**PHP:**

```php
public static function traceRay(RayMatrix $m, Ray $ray): Ray
public static function traceRayF32(RayMatrix $m, Ray $ray): Ray
```

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr>. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### `realRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**PHP:**

```php
public static function realRefract(float $curvature, float $indexBefore, float $indexAfter, Ray $ray): Ray
public static function realRefractF32(float $curvature, float $indexBefore, float $indexAfter, Ray $ray): Ray
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `indexBefore`: index before the surface, above 0. `indexAfter`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### `realTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**PHP:**

```php
public static function realTransfer(float $distance, Ray $ray): Ray
public static function realTransferF32(float $distance, Ray $ray): Ray
```

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**PHP:**

```php
public static function determinant(RayMatrix $m): float
public static function determinantF32(RayMatrix $m): float
```

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `rayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**PHP:**

```php
public static function rayleighRange(float $waistRadius, float $wavelength, float $index): float
public static function rayleighRangeF32(float $waistRadius, float $wavelength, float $index): float
```

**Inputs:** `waistRadius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### `beamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**PHP:**

```php
public static function beamRadius(float $waistRadius, float $rayleighRange, float $z): float
public static function beamRadiusF32(float $waistRadius, float $rayleighRange, float $z): float
```

**Inputs:** `waistRadius`: radius at the waist, in your length unit. Finite and above 0. `rayleighRange`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waistRadius` or `rayleighRange` is not finite or not above 0, `z` is not finite, or the result is too large.

### `wavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**PHP:**

```php
public static function wavefrontCurvature(float $rayleighRange, float $z): float
public static function wavefrontCurvatureF32(float $rayleighRange, float $z): float
```

**Inputs:** `rayleighRange`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleighRange` is not finite or not above 0, or `z` is not finite.

### `gouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**PHP:**

```php
public static function gouyPhase(float $rayleighRange, float $z): float
public static function gouyPhaseF32(float $rayleighRange, float $z): float
```

**Inputs:** `rayleighRange`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleighRange` is not finite or not above 0, or `z` is not finite.

### `divergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**PHP:**

```php
public static function divergenceHalfAngle(float $waistRadius, float $wavelength, float $index): float
public static function divergenceHalfAngleF32(float $waistRadius, float $wavelength, float $index): float
```

**Inputs:** `waistRadius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### `waistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**PHP:**

```php
public static function waistFromBeam(float $beamRadius, float $curvature, float $wavelength, float $index): Waist
public static function waistFromBeamF32(float $beamRadius, float $curvature, float $wavelength, float $index): Waist
```

**Inputs:** `beamRadius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### `rayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**PHP:**

```php
public static function rayleighRangeM2(float $waistRadius, float $wavelength, float $index, float $m2): float
public static function rayleighRangeM2F32(float $waistRadius, float $wavelength, float $index, float $m2): float
```

**Inputs:** `waistRadius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `divergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**PHP:**

```php
public static function divergenceHalfAngleM2(float $waistRadius, float $wavelength, float $index, float $m2): float
public static function divergenceHalfAngleM2F32(float $waistRadius, float $wavelength, float $index, float $m2): float
```

**Inputs:** `waistRadius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `gouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**PHP:**

```php
public static function gouyPhaseHermiteGauss(float $rayleighRange, float $z, int $m, int $n): float
public static function gouyPhaseHermiteGaussF32(float $rayleighRange, float $z, int $m, int $n): float
```

**Inputs:** `rayleighRange`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleighRange` is not finite or not above 0, `z` is not finite, or the result is too large.

### `gouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**PHP:**

```php
public static function gouyPhaseLaguerreGauss(float $rayleighRange, float $z, int $p, int $l): float
public static function gouyPhaseLaguerreGaussF32(float $rayleighRange, float $z, int $p, int $l): float
```

**Inputs:** `rayleighRange`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleighRange` is not finite or not above 0, `z` is not finite, or the result is too large.

### `hermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**PHP:**

```php
public static function hermiteGaussAmplitude(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): Complex
public static function hermiteGaussAmplitudeF32(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): Complex
```

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `hermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**PHP:**

```php
public static function hermiteGaussIntensity(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): float
public static function hermiteGaussIntensityF32(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): float
```

**Inputs:** `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `laguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**PHP:**

```php
public static function laguerreGaussAmplitude(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): Complex
public static function laguerreGaussAmplitudeF32(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): Complex
```

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `laguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**PHP:**

```php
public static function laguerreGaussIntensity(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): float
public static function laguerreGaussIntensityF32(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): float
```

**Inputs:** `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waistRadius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite.

**Result:** The intensity, in 1 per square length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `ellipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**PHP:**

```php
public static function ellipticalGaussAmplitude(float $x, float $y, float $z, float $waistX, float $waistY, float $z0X, float $z0Y, float $wavelength, float $index): Complex
public static function ellipticalGaussAmplitudeF32(float $x, float $y, float $z, float $waistX, float $waistY, float $z0X, float $z0Y, float $wavelength, float $index): Complex
```

**Inputs:** `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waistX`, `waistY`: waist radii, above 0. `z0X`, `z0Y`: focus positions, finite. `wavelength`, `index`: above 0 and finite.

**Result:** Two numbers: the real and the imaginary part, in 1 per length unit.

**It fails when:** an input is not finite, a limit above is broken, or the result is too large. The error names the input.

### `transformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**PHP:**

```php
public static function transformQ(RayMatrix $m, Complex $q): Complex
public static function transformQF32(RayMatrix $m, Complex $q): Complex
```

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### `waistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**PHP:**

```php
public static function waistAfterSystem(RayMatrix $m, Waist $waist, float $wavelength, float $indexIn, float $indexOut): Waist
public static function waistAfterSystemF32(RayMatrix $m, Waist $waist, float $wavelength, float $indexIn, float $indexOut): Waist
```

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `indexIn`: index before the system, above 0. `indexOut`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### `modeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**PHP:**

```php
public static function modeOverlap(Complex $q1, Complex $q2): float
public static function modeOverlapF32(Complex $q1, Complex $q2): float
```

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### `modeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**PHP:**

```php
public static function modeMatchingDistances(float $waistIn, float $waistOut, float $focalLength, float $wavelength, float $index): ModeMatchingDistancesResult
public static function modeMatchingDistancesF32(float $waistIn, float $waistOut, float $focalLength, float $wavelength, float $index): ModeMatchingDistancesResult
```

**Inputs:** `waistIn`: radius of the first waist, in your length unit. Above 0. `waistOut`: radius of the wanted waist, in the same unit. Above 0. `focalLength`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### `gParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**PHP:**

```php
public static function gParameter(float $length, float $curvature): float
public static function gParameterF32(float $length, float $curvature): float
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### `cavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**PHP:**

```php
public static function cavityWaist(float $length, float $curvature1, float $curvature2, float $wavelength): Waist
public static function cavityWaistF32(float $length, float $curvature1, float $curvature2, float $wavelength): Waist
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### `mirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**PHP:**

```php
public static function mirrorSpotRadii(float $length, float $curvature1, float $curvature2, float $wavelength): MirrorSpotRadiiResult
public static function mirrorSpotRadiiF32(float $length, float $curvature1, float $curvature2, float $wavelength): MirrorSpotRadiiResult
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### `gouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**PHP:**

```php
public static function gouyPhaseOnePass(float $length, float $curvature1, float $curvature2): float
public static function gouyPhaseOnePassF32(float $length, float $curvature1, float $curvature2): float
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### `roundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**PHP:**

```php
public static function roundTripStability(RayMatrix $m): float
public static function roundTripStabilityF32(RayMatrix $m): float
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### `roundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**PHP:**

```php
public static function roundTripQ(RayMatrix $m): Complex
public static function roundTripQF32(RayMatrix $m): Complex
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `roundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**PHP:**

```php
public static function roundTripGouy(RayMatrix $m): float
public static function roundTripGouyF32(RayMatrix $m): float
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `thickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**PHP:**

```php
public static function thickLensMatrix(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): RayMatrix
public static function thickLensMatrixF32(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): RayMatrix
```

**Inputs:** `curvature1`: curvature of the first face, in 1 per your length unit. Finite. `curvature2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lensIndex`: index of the glass, above 0. `mediumIndex`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### `thickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**PHP:**

```php
public static function thickLensFocalLength(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): float
public static function thickLensFocalLengthF32(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): float
```

**Inputs:** `curvature1`: curvature of the first face, in 1 per your length unit. Finite. `curvature2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lensIndex`: index of the glass, above 0. `mediumIndex`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is <abbr title="A system with zero focusing power and no finite axial focal points.">[afocal](https://en.wikipedia.org/wiki/Afocal_system)</abbr>) so the focal length is infinite.

### `thinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**PHP:**

```php
public static function thinLensImage(float $focalLength, float $objectDistance): Image
public static function thinLensImageF32(float $focalLength, float $objectDistance): Image
```

**Inputs:** `focalLength`: focal length, in your length unit. Finite and not 0. `objectDistance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focalLength` is 0, or the object is in the focal plane so the image is at infinity.

### `abbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**PHP:**

```php
public static function abbeNumber(float $indexD, float $indexF, float $indexC): float
public static function abbeNumberF32(float $indexD, float $indexF, float $indexC): float
```

**Inputs:** `indexD`: index at the yellow d line. Finite and above 0. `indexF`: index at the blue F line. Finite and above 0. `indexC`: index at the red C line. Finite and above 0, and not equal to `indexF`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `indexF` equals `indexC`, or the result is not finite.

### `partialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**PHP:**

```php
public static function partialDispersion(float $indexShort, float $indexLong, float $indexF, float $indexC): float
public static function partialDispersionF32(float $indexShort, float $indexLong, float $indexF, float $indexC): float
```

**Inputs:** `indexShort`: index at the shorter wavelength. Finite and above 0. `indexLong`: index at the longer wavelength. Finite and above 0. `indexF`: index at the F line. Finite and above 0. `indexC`: index at the C line. Finite and above 0, and not equal to `indexF`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `indexF` equals `indexC`, or the result is not finite.

### `axialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**PHP:**

```php
public static function axialColour(float $focalLength, float $abbe): float
public static function axialColourF32(float $focalLength, float $abbe): float
```

**Inputs:** `focalLength`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### `achromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**PHP:**

```php
public static function achromatPowers(float $power, float $abbe1, float $abbe2): AchromatPowersResult
public static function achromatPowersF32(float $power, float $abbe1, float $abbe2): AchromatPowersResult
```

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe1`: Abbe number of the first glass. Finite and not 0. `abbe2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### `secondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**PHP:**

```php
public static function secondarySpectrum(float $focalLength, float $partial1, float $abbe1, float $partial2, float $abbe2): float
public static function secondarySpectrumF32(float $focalLength, float $partial1, float $abbe1, float $partial2, float $abbe2): float
```

**Inputs:** `focalLength`: focal length of the pair, in your length unit. Finite and not 0. `partial1`: partial dispersion of the first glass. Finite. `abbe1`: Abbe number of the first glass. Finite and not 0. `partial2`: partial dispersion of the second glass. Finite. `abbe2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### `cardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**PHP:**

```php
public static function cardinalPoints(RayMatrix $m, float $indexIn, float $indexOut): CardinalPointsResult
public static function cardinalPointsF32(RayMatrix $m, float $indexIn, float $indexOut): CardinalPointsResult
```

**Inputs:** `m`: the system matrix. All elements are finite. `indexIn`: index in front of the system. Finite and above 0. `indexOut`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr>.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### `systemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**PHP:**

```php
public static function systemImage(RayMatrix $m, float $objectDistance): Image
public static function systemImageF32(RayMatrix $m, float $objectDistance): Image
```

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `objectDistance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### `matrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**PHP:**

```php
public static function matrixFromCardinal(float $power, float $frontPrincipalPoint, float $backPrincipalPoint, float $indexIn, float $indexOut): RayMatrix
public static function matrixFromCardinalF32(float $power, float $frontPrincipalPoint, float $backPrincipalPoint, float $indexIn, float $indexOut): RayMatrix
```

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `frontPrincipalPoint`: place of the front principal point, in your length unit. Finite. `backPrincipalPoint`: place of the back principal point, in the same unit. Finite. `indexIn`: index in front. Finite and above 0. `indexOut`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### `surfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**PHP:**

```php
public static function surfaceSeidel(float $curvature, float $indexBefore, float $indexAfter, Ray $marginal, Ray $chief): SeidelSums
public static function surfaceSeidelF32(float $curvature, float $indexBefore, float $indexAfter, Ray $marginal, Ray $chief): SeidelSums
```

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `indexBefore`: index before the surface, above 0. `indexAfter`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### `systemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**PHP:**

```php
public static function systemSeidel(array $curvatures, array $indices, array $gaps, Ray $marginal, Ray $chief): SeidelSums
public static function systemSeidelF32(array $curvatures, array $indices, array $gaps, Ray $marginal, Ray $chief): SeidelSums
```

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### `stopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**PHP:**

```php
public static function stopShiftSeidel(SeidelSums $sums, float $e): SeidelSums
public static function stopShiftSeidelF32(SeidelSums $sums, float $e): SeidelSums
```

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### `thinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**PHP:**

```php
public static function thinLensSeidel(float $power, float $lensIndex, float $shape, float $position, float $height, float $lagrange): SeidelSums
public static function thinLensSeidelF32(float $power, float $lensIndex, float $shape, float $position, float $height, float $lagrange): SeidelSums
```

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lensIndex`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### `bestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**PHP:**

```php
public static function bestFormShape(float $lensIndex, float $position): float
public static function bestFormShapeF32(float $lensIndex, float $position): float
```

**Inputs:** `lensIndex`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lensIndex` is not above 1, or the result is not finite.

### `rayleighRangeU`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function rayleighRangeU(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
public static function rayleighRangeF32U(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `rayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function rayleighRangePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function rayleighRangeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `beamRadiusU`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function beamRadiusU(Measured $waistRadius, Measured $rayleighRange, Measured $z): MeasuredOut
public static function beamRadiusF32U(Measured $waistRadius, Measured $rayleighRange, Measured $z): MeasuredOut
```

**Inputs:** `waist_radius, rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `beamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function beamRadiusPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function beamRadiusF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `waist_radius, rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `wavefrontCurvatureU`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function wavefrontCurvatureU(Measured $rayleighRange, Measured $z): MeasuredOut
public static function wavefrontCurvatureF32U(Measured $rayleighRange, Measured $z): MeasuredOut
```

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `wavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function wavefrontCurvaturePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function wavefrontCurvatureF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `gouyPhaseU`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseU(Measured $rayleighRange, Measured $z): MeasuredOut
public static function gouyPhaseF32U(Measured $rayleighRange, Measured $z): MeasuredOut
```

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `gouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhasePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function gouyPhaseF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or a derivative is not finite.

### `waistAfterSystemU`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function waistAfterSystemU(MeasuredRayMatrix $m, MeasuredWaist $waist, Measured $wavelength, Measured $indexIn, Measured $indexOut): MeasuredOutWaist
public static function waistAfterSystemF32U(MeasuredRayMatrix $m, MeasuredWaist $waist, Measured $wavelength, Measured $indexIn, Measured $indexOut): MeasuredOutWaist
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `waistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function waistAfterSystemPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
public static function waistAfterSystemF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `modeMatchingDistancesU`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function modeMatchingDistancesU(Measured $waistIn, Measured $waistOut, Measured $focalLength, Measured $wavelength, Measured $index): ModeMatchingDistancesUResult
public static function modeMatchingDistancesF32U(Measured $waistIn, Measured $waistOut, Measured $focalLength, Measured $wavelength, Measured $index): ModeMatchingDistancesUResult
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `modeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function modeMatchingDistancesPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): ModeMatchingDistancesPropagateResult
public static function modeMatchingDistancesF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): ModeMatchingDistancesPropagateResult
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `systemImageU`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function systemImageU(MeasuredRayMatrix $m, Measured $objectDistance): MeasuredOutImage
public static function systemImageF32U(MeasuredRayMatrix $m, Measured $objectDistance): MeasuredOutImage
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `systemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function systemImagePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
public static function systemImageF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `cardinalPointsU`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function cardinalPointsU(MeasuredRayMatrix $m, Measured $indexIn, Measured $indexOut): MeasuredOutCardinalPoints
public static function cardinalPointsF32U(MeasuredRayMatrix $m, Measured $indexIn, Measured $indexOut): MeasuredOutCardinalPoints
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `cardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function cardinalPointsPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutCardinalPoints
public static function cardinalPointsF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutCardinalPoints
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `matrixFromCardinalU`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function matrixFromCardinalU(Measured $power, Measured $frontPrincipalPoint, Measured $backPrincipalPoint, Measured $indexIn, Measured $indexOut): MeasuredOutRayMatrix
public static function matrixFromCardinalF32U(Measured $power, Measured $frontPrincipalPoint, Measured $backPrincipalPoint, Measured $indexIn, Measured $indexOut): MeasuredOutRayMatrix
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `matrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function matrixFromCardinalPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function matrixFromCardinalF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `gParameterU`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function gParameterU(Measured $length, Measured $curvature): MeasuredOut
public static function gParameterF32U(Measured $length, Measured $curvature): MeasuredOut
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `gParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function gParameterPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function gParameterF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `gouyPhaseOnePassU`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseOnePassU(Measured $length, Measured $curvature1, Measured $curvature2): MeasuredOut
public static function gouyPhaseOnePassF32U(Measured $length, Measured $curvature1, Measured $curvature2): MeasuredOut
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `gouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseOnePassPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function gouyPhaseOnePassF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `cavityWaistU`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function cavityWaistU(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MeasuredOutWaist
public static function cavityWaistF32U(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MeasuredOutWaist
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `cavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function cavityWaistPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
public static function cavityWaistF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `mirrorSpotRadiiU`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function mirrorSpotRadiiU(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MirrorSpotRadiiUResult
public static function mirrorSpotRadiiF32U(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MirrorSpotRadiiUResult
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `mirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function mirrorSpotRadiiPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MirrorSpotRadiiPropagateResult
public static function mirrorSpotRadiiF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MirrorSpotRadiiPropagateResult
```

**Inputs:** As in the plain call, each with a standard deviation in the unit of the input.

**Result:** The values with their standard deviations and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is left.

### `divergenceHalfAngleU`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function divergenceHalfAngleU(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
public static function divergenceHalfAngleF32U(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `divergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function divergenceHalfAnglePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function divergenceHalfAngleF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `waistFromBeamU`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function waistFromBeamU(Measured $beamRadius, Measured $curvature, Measured $wavelength, Measured $index): MeasuredOutWaist
public static function waistFromBeamF32U(Measured $beamRadius, Measured $curvature, Measured $wavelength, Measured $index): MeasuredOutWaist
```

**Inputs:** `beam_radius, curvature, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `waistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function waistFromBeamPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
public static function waistFromBeamF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
```

**Inputs:** `beam_radius, curvature, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `rayleighRangeM2U`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function rayleighRangeM2U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
public static function rayleighRangeM2F32U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `rayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function rayleighRangeM2Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function rayleighRangeM2F32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `divergenceHalfAngleM2U`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function divergenceHalfAngleM2U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
public static function divergenceHalfAngleM2F32U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `divergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function divergenceHalfAngleM2Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function divergenceHalfAngleM2F32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `gouyPhaseHermiteGaussU`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseHermiteGaussU(Measured $rayleighRange, Measured $z, int $m, int $n): MeasuredOut
public static function gouyPhaseHermiteGaussF32U(Measured $rayleighRange, Measured $z, int $m, int $n): MeasuredOut
```

**Inputs:** `rayleigh_range, z (m and n stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `gouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseHermiteGaussPropagate(array $values, array $stdDev, int $m, int $n, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function gouyPhaseHermiteGaussF32Propagate(array $values, array $stdDev, int $m, int $n, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `rayleigh_range, z (m and n stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `gouyPhaseLaguerreGaussU`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseLaguerreGaussU(Measured $rayleighRange, Measured $z, int $p, int $l): MeasuredOut
public static function gouyPhaseLaguerreGaussF32U(Measured $rayleighRange, Measured $z, int $p, int $l): MeasuredOut
```

**Inputs:** `rayleigh_range, z (p and l stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `gouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function gouyPhaseLaguerreGaussPropagate(array $values, array $stdDev, int $p, int $l, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function gouyPhaseLaguerreGaussF32Propagate(array $values, array $stdDev, int $p, int $l, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `rayleigh_range, z (p and l stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thickLensMatrixU`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function thickLensMatrixU(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOutRayMatrix
public static function thickLensMatrixF32U(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOutRayMatrix
```

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function thickLensMatrixPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function thickLensMatrixF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thickLensFocalLengthU`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function thickLensFocalLengthU(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOut
public static function thickLensFocalLengthF32U(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOut
```

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function thickLensFocalLengthPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function thickLensFocalLengthF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensImageU`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensImageU(Measured $focalLength, Measured $objectDistance): MeasuredOutImage
public static function thinLensImageF32U(Measured $focalLength, Measured $objectDistance): MeasuredOutImage
```

**Inputs:** `focal_length, object_distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensImagePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
public static function thinLensImageF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
```

**Inputs:** `focal_length, object_distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `abbeNumberU`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function abbeNumberU(Measured $indexD, Measured $indexF, Measured $indexC): MeasuredOut
public static function abbeNumberF32U(Measured $indexD, Measured $indexF, Measured $indexC): MeasuredOut
```

**Inputs:** `index_d, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `abbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function abbeNumberPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function abbeNumberF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `index_d, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `partialDispersionU`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function partialDispersionU(Measured $indexShort, Measured $indexLong, Measured $indexF, Measured $indexC): MeasuredOut
public static function partialDispersionF32U(Measured $indexShort, Measured $indexLong, Measured $indexF, Measured $indexC): MeasuredOut
```

**Inputs:** `index_short, index_long, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `partialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function partialDispersionPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function partialDispersionF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `index_short, index_long, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `axialColourU`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function axialColourU(Measured $focalLength, Measured $abbe): MeasuredOut
public static function axialColourF32U(Measured $focalLength, Measured $abbe): MeasuredOut
```

**Inputs:** `focal_length, abbe`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `axialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function axialColourPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function axialColourF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `focal_length, abbe`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `achromatPowersU`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function achromatPowersU(Measured $power, Measured $abbe1, Measured $abbe2): AchromatPowersUResult
public static function achromatPowersF32U(Measured $power, Measured $abbe1, Measured $abbe2): AchromatPowersUResult
```

**Inputs:** `power, abbe_1, abbe_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `achromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function achromatPowersPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): AchromatPowersPropagateResult
public static function achromatPowersF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): AchromatPowersPropagateResult
```

**Inputs:** `power, abbe_1, abbe_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `secondarySpectrumU`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function secondarySpectrumU(Measured $focalLength, Measured $partial1, Measured $abbe1, Measured $partial2, Measured $abbe2): MeasuredOut
public static function secondarySpectrumF32U(Measured $focalLength, Measured $partial1, Measured $abbe1, Measured $partial2, Measured $abbe2): MeasuredOut
```

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `secondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function secondarySpectrumPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function secondarySpectrumF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `propagationU`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function propagationU(Measured $distance): MeasuredOutRayMatrix
public static function propagationF32U(Measured $distance): MeasuredOutRayMatrix
```

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `propagationPropagate`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function propagationPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function propagationF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `distance`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensU`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensU(Measured $focalLength): MeasuredOutRayMatrix
public static function thinLensF32U(Measured $focalLength): MeasuredOutRayMatrix
```

**Inputs:** `focalLength`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function thinLensF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `focalLength`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `curvedMirrorU`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function curvedMirrorU(Measured $curvature): MeasuredOutRayMatrix
public static function curvedMirrorF32U(Measured $curvature): MeasuredOutRayMatrix
```

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `curvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function curvedMirrorPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function curvedMirrorF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `curvedInterfaceU`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function curvedInterfaceU(Measured $curvature, Measured $indexBefore, Measured $indexAfter): MeasuredOutRayMatrix
public static function curvedInterfaceF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter): MeasuredOutRayMatrix
```

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `curvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function curvedInterfacePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function curvedInterfaceF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `grinMediumU`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function grinMediumU(Measured $length, Measured $gradient): MeasuredOutRayMatrix
public static function grinMediumF32U(Measured $length, Measured $gradient): MeasuredOutRayMatrix
```

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `grinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function grinMediumPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function grinMediumF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `realRefractU`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function realRefractU(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $ray): MeasuredOutRay
public static function realRefractF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $ray): MeasuredOutRay
```

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `realRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function realRefractPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
public static function realRefractF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
```

**Inputs:** `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `realTransferU`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function realTransferU(Measured $distance, MeasuredRay $ray): MeasuredOutRay
public static function realTransferF32U(Measured $distance, MeasuredRay $ray): MeasuredOutRay
```

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `realTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function realTransferPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
public static function realTransferF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
```

**Inputs:** `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `surfaceSeidelU`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function surfaceSeidelU(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $marginal, MeasuredRay $chief): MeasuredOutSeidelSums
public static function surfaceSeidelF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $marginal, MeasuredRay $chief): MeasuredOutSeidelSums
```

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `surfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function surfaceSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
public static function surfaceSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
```

**Inputs:** `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `stopShiftSeidelU`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function stopShiftSeidelU(MeasuredSeidelSums $sums, Measured $e): MeasuredOutSeidelSums
public static function stopShiftSeidelF32U(MeasuredSeidelSums $sums, Measured $e): MeasuredOutSeidelSums
```

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `stopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function stopShiftSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
public static function stopShiftSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
```

**Inputs:** `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensSeidelU`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensSeidelU(Measured $power, Measured $lensIndex, Measured $shape, Measured $position, Measured $height, Measured $lagrange): MeasuredOutSeidelSums
public static function thinLensSeidelF32U(Measured $power, Measured $lensIndex, Measured $shape, Measured $position, Measured $height, Measured $lagrange): MeasuredOutSeidelSums
```

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `thinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function thinLensSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
public static function thinLensSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
```

**Inputs:** `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `bestFormShapeU`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function bestFormShapeU(Measured $lensIndex, Measured $position): MeasuredOut
public static function bestFormShapeF32U(Measured $lensIndex, Measured $position): MeasuredOut
```

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `bestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function bestFormShapePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function bestFormShapeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `composeU`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function composeU(MeasuredRayMatrix $second, MeasuredRayMatrix $first): MeasuredOutRayMatrix
public static function composeF32U(MeasuredRayMatrix $second, MeasuredRayMatrix $first): MeasuredOutRayMatrix
```

**Inputs:** `second, first: each of the 4 elements of both matrices`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `composePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function composePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function composeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `second, first: each of the 4 elements of both matrices`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `determinantU`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function determinantU(MeasuredRayMatrix $m): MeasuredOut
public static function determinantF32U(MeasuredRayMatrix $m): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `determinantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function determinantPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function determinantF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `matrixPowerU`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function matrixPowerU(MeasuredRayMatrix $m, int $n): MeasuredOutRayMatrix
public static function matrixPowerF32U(MeasuredRayMatrix $m, int $n): MeasuredOutRayMatrix
```

**Inputs:** `m: each of the 4 elements; n stays an exact integer`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `matrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function matrixPowerPropagate(array $values, array $stdDev, int $n, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
public static function matrixPowerF32Propagate(array $values, array $stdDev, int $n, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
```

**Inputs:** `m: each of the 4 elements; n stays an exact integer`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `traceRayU`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function traceRayU(MeasuredRayMatrix $m, MeasuredRay $ray): MeasuredOutRay
public static function traceRayF32U(MeasuredRayMatrix $m, MeasuredRay $ray): MeasuredOutRay
```

**Inputs:** `m, ray: each of the 4 elements and the height and the slope`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `traceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function traceRayPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
public static function traceRayF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
```

**Inputs:** `m, ray: each of the 4 elements and the height and the slope`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `transformQU`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function transformQU(MeasuredRayMatrix $m, MeasuredComplex $q): MeasuredOutComplex
public static function transformQF32U(MeasuredRayMatrix $m, MeasuredComplex $q): MeasuredOutComplex
```

**Inputs:** `m, q: each of the 4 elements and the real and imaginary part of q`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `transformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function transformQPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
public static function transformQF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
```

**Inputs:** `m, q: each of the 4 elements and the real and imaginary part of q`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `modeOverlapU`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function modeOverlapU(MeasuredComplex $q1, MeasuredComplex $q2): MeasuredOut
public static function modeOverlapF32U(MeasuredComplex $q1, MeasuredComplex $q2): MeasuredOut
```

**Inputs:** `q1, q2: the real and imaginary part of each`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `modeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function modeOverlapPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function modeOverlapF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `q1, q2: the real and imaginary part of each`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripQU`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripQU(MeasuredRayMatrix $m): MeasuredOutComplex
public static function roundTripQF32U(MeasuredRayMatrix $m): MeasuredOutComplex
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripQPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
public static function roundTripQF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripGouyU`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripGouyU(MeasuredRayMatrix $m): MeasuredOut
public static function roundTripGouyF32U(MeasuredRayMatrix $m): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripGouyPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function roundTripGouyF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripStabilityU`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripStabilityU(MeasuredRayMatrix $m): MeasuredOut
public static function roundTripStabilityF32U(MeasuredRayMatrix $m): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

### `roundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

**PHP:**

```php
public static function roundTripStabilityPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
public static function roundTripStabilityF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
```

**Inputs:** `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input.

**Result:** The value with its standard deviation and an optional warning and the gradient.

**It fails when:** An input is refused by the plain call, a standard deviation is negative, infinite or NaN, or no output is available.

Not in this language: 

<!-- function sections end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
