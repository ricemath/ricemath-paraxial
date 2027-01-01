# paraxial for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`com.ricemath.paraxial.kotlin` is the Kotlin package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `Paraxial.thinLensImage` tells you where the image forms and how big it is.

The package is a thin layer over the Java package of this repository. It adds named arguments, default values and result types with field names.
It does no calculation. The Java package calls the C library of the same repository.

## Install

You need a desktop or server JVM with Java 22 or later. The package does not run on Android.
You also need the Kotlin compiler `kotlinc`.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-paraxial-kotlin</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation("com.ricemath:ricemath-paraxial-kotlin:0.1.2")
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-paraxial-capi`. The library is in `target/release/`.
2. Compile the Java files: `javac --release 22 -d target/kotlin/java $(find java/src/main/java -name '*.java')`.
3. Compile the Kotlin files: `kotlinc -jvm-target 22 -cp target/kotlin/java -d target/kotlin/main $(find kotlin/src/main/kotlin -name '*.kt')`.
4. Compile your program with `kotlinc -jvm-target 22 -cp target/kotlin/java:target/kotlin/main -d out MyProgram.kt`.
5. Run it: `java --enable-native-access=ALL-UNNAMED -Dricemath.paraxial.lib=/absolute/path/to/libricemath_paraxial_capi.so -cp target/kotlin/java:target/kotlin/main:out:/path/to/kotlin-stdlib.jar MyProgramKt`.

The file `kotlin-stdlib.jar` is in the folder `lib` of your Kotlin compiler.

## Quick start

This program sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres.
At the input plane, the beam is at its waist and its Rayleigh range is 1 metre.
The program prints the new q parameter in metres.

```kotlin
import com.ricemath.paraxial.kotlin.Complex
import com.ricemath.paraxial.kotlin.Paraxial
import com.ricemath.paraxial.kotlin.RayMatrix

fun main() {
    val lens = RayMatrix(1.0, 0.0, -10.0, 1.0)
    val q = Paraxial.transformQ(m = lens, q = Complex(0.0, 1.0))
    println("transformQ: %.10g %.10g".format(q.re, q.im))
}
```

```text
transformQ: -0.09900990099 0.009900990099
```

A result has field names: `q.re` and `q.im`. A function has a `Double` form and a `Float` form. Give `1.0` for the `Double` form and `1.0f` for the `Float` form.
Some inputs have a default value: `index` (the refractive index) is 1.0 when you do not give it.

## How to read an error

A function throws `ParaxialException` when the C library rejects the input or has no value.
The exception is unchecked. The program does not stop: you can catch it and go on.
The exception has these parts:

- `kind()`: the error kind. The type `ErrorKind` has the values `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `INVALID_STD_DEV` and `LIBRARY_NOT_FOUND`.
- `field()`: the name of the input that is not valid.
- `reason()`: a short text that says why.
- `position()`: the place of the argument in the call, counted from 0, or -1.

This program shows an error. A gap of NaN (not a number) is not valid.

```kotlin
import com.ricemath.paraxial.kotlin.Paraxial
import com.ricemath.paraxial.kotlin.ParaxialException

fun main() {
    try {
        Paraxial.propagation(Double.NaN)
    } catch (e: ParaxialException) {
        println("kind: ${e.kind()}")
        println("field: ${e.field()}; reason: ${e.reason()}")
        println("position: ${e.position()}")
        println("error: ${e.message}")
    }
}
```

```text
kind: INVALID_INPUT
field: distance; reason: must be finite
position: 0
error: INVALID_INPUT distance: must be finite
```

## Numbers with an uncertainty

Use this section when your inputs are measured numbers with a standard deviation (the usual size of the error of a measured number).
Plain calls do not change. Each function has a second form with the same name. It takes one `Measured` (a value and a standard deviation) for each real input, in the order of the plain call, and gives a `Propagated`.
`Measured.exact(x)` is an input with no uncertainty. `Propagated.value(i)` and `Propagated.stdDev(i)` give output `i` and its standard deviation.
`Propagated.warnings()` is the note of the result: it lists the `near_limit` warnings and the outputs that have no value. `Propagated.isAvailable()` is `true` when every output has a value.
To give a correlation matrix, call the `Propagate` function of `ParaxialUncertain` with the values, the standard deviations and the matrix. The default of the matrix is `null`, the identity.

```kotlin
import com.ricemath.paraxial.kotlin.Measured
import com.ricemath.paraxial.kotlin.Paraxial
import com.ricemath.paraxial.kotlin.ParaxialUncertain

fun main() {
    val plain = Paraxial.thinLensImage(focalLength = 0.1, objectDistance = 0.2)
    val r = Paraxial.thinLensImage(Measured(0.1, 0.001), Measured(0.2, 0.002))
    println("plain distance: %.6g".format(plain.distance))
    println("uncertain distance: %.6g +- %.3g".format(r.value(0), r.stdDev(0)))
    println("same bits: ${plain.distance.toRawBits() == r.value(0).toRawBits()}")
    val correlation = arrayOf(doubleArrayOf(1.0, 0.5), doubleArrayOf(0.5, 1.0))
    val c = ParaxialUncertain.thinLensImagePropagate(
        doubleArrayOf(0.1, 0.2), doubleArrayOf(0.001, 0.002), correlation,
    )
    println("correlated: %.3g".format(c.stdDev(0)))
    println("warnings: ${r.warnings()}, available: ${r.isAvailable()}")
}
```

```text
plain distance: 0.200000
uncertain distance: 0.200000 +- 0.00447
same bits: true
correlated: 0.00346
warnings: [], available: true
```

## Functions

The table has one line for each function. The `Float` form and the `Measured` form (a value with a standard deviation) of a function have the same name as the `Double` form, so they share its line. The inputs and the result have units: a length is in your length unit, a power is the inverse of it, a slope and a magnification have no unit.
The call `Paraxial.rayleighRange(waistRadius, wavelength, index)` is an example of the call form that the table shows.

<!-- function table begin (tools/gen_kotlin.py) -->

| Function | Kotlin call | Inputs | Result |
| --- | --- | --- | --- |
| `transform_q` | `Paraxial.transformQ(m, q)` (`Float` and `Measured` forms too) | `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam. | The q parameter after the system. |
| `waist_after_system` | `Paraxial.waistAfterSystem(m, waist, wavelength, indexIn, indexOut)` (`Float` and `Measured` forms too) | `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0. | The new waist: its radius and its position. |
| `mode_overlap` | `Paraxial.modeOverlap(q1, q2)` (`Float` and `Measured` forms too) | `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. | A number from 0 to 1. A value of 1 means a perfect fit. |
| `mode_matching_distances` | `Paraxial.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)` (`Float` and `Measured` forms too) | `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0. | Two distances: from the first waist to the lens, and from the lens to the new waist. |
| `waist_after_system_propagate` | `ParaxialUncertain.waistAfterSystemPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `mode_matching_distances_propagate` | `ParaxialUncertain.modeMatchingDistancesPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `cardinal_points` | `Paraxial.cardinalPoints(m, indexIn, indexOut)` (`Float` and `Measured` forms too) | `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0. | The power and the places of the focal, principal and <abbr title="A ray directed toward the first leaves the second at the same angle.">[nodal points](https://en.wikipedia.org/wiki/Cardinal_point_(optics))</abbr>. |
| `system_image` | `Paraxial.systemImage(m, objectDistance)` (`Float` and `Measured` forms too) | `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite. | An image: its distance and its magnification. |
| `matrix_from_cardinal` | `Paraxial.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)` (`Float` and `Measured` forms too) | `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0. | A ray matrix. |
| `system_image_propagate` | `ParaxialUncertain.systemImagePropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `cardinal_points_propagate` | `ParaxialUncertain.cardinalPointsPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `matrix_from_cardinal_propagate` | `ParaxialUncertain.matrixFromCardinalPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `g_parameter_propagate` | `ParaxialUncertain.gParameterPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `g_parameter` | `Paraxial.gParameter(length, curvature)` (`Float` and `Measured` forms too) | `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite. | The g number. |
| `cavity_waist` | `Paraxial.cavityWaist(length, curvature1, curvature2, wavelength)` (`Float` and `Measured` forms too) | `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0. | A waist: its radius and its distance from the first mirror. |
| `mirror_spot_radii` | `Paraxial.mirrorSpotRadii(length, curvature1, curvature2, wavelength)` (`Float` and `Measured` forms too) | `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0. | Two radii: on the first mirror and on the second mirror. |
| `gouy_phase_one_pass` | `Paraxial.gouyPhaseOnePass(length, curvature1, curvature2)` (`Float` and `Measured` forms too) | `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. | The phase, in radians. |
| `round_trip_stability` | `Paraxial.roundTripStability(m)` (`Float` and `Measured` forms too) | `m`: the matrix of one full round trip. All elements are finite. | A number. The cavity is stable when its size is below 1. |
| `round_trip_q` | `Paraxial.roundTripQ(m)` (`Float` and `Measured` forms too) | `m`: the matrix of one full round trip. All elements are finite. | The q parameter of the repeating beam, a complex number. |
| `round_trip_gouy` | `Paraxial.roundTripGouy(m)` (`Float` and `Measured` forms too) | `m`: the matrix of one full round trip. All elements are finite. | The phase, in radians. |
| `gouy_phase_one_pass_propagate` | `ParaxialUncertain.gouyPhaseOnePassPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `cavity_waist_propagate` | `ParaxialUncertain.cavityWaistPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `mirror_spot_radii_propagate` | `ParaxialUncertain.mirrorSpotRadiiPropagate(values, stdDevs, correlation)` | As in the plain call, each with a standard deviation in the unit of the input. | The values with their standard deviations and an optional warning. |
| `rayleigh_range` | `Paraxial.rayleighRange(waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0. | The Rayleigh range, in your length unit. |
| `beam_radius` | `Paraxial.beamRadius(waistRadius, rayleighRange, z)` (`Float` and `Measured` forms too) | `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist. | The beam radius at `z`, in your length unit. |
| `wavefront_curvature` | `Paraxial.wavefrontCurvature(rayleighRange, z)` (`Float` and `Measured` forms too) | `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. | The curvature, in 1 per your length unit. It is 0 at the waist. |
| `gouy_phase` | `Paraxial.gouyPhase(rayleighRange, z)` (`Float` and `Measured` forms too) | `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. | The phase, in radians. |
| `divergence_half_angle` | `Paraxial.divergenceHalfAngle(waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. | The half angle, in radians. |
| `waist_from_beam` | `Paraxial.waistFromBeam(beamRadius, curvature, wavelength, index)` (`Float` and `Measured` forms too) | `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. | A waist: its radius and its distance from the measured place. |
| `rayleigh_range_m2` | `Paraxial.rayleighRangeM2(waistRadius, wavelength, index, m2)` (`Float` and `Measured` forms too) | `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1. | The Rayleigh range, in your length unit. |
| `divergence_half_angle_m2` | `Paraxial.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)` (`Float` and `Measured` forms too) | `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1. | The half angle, in radians. |
| `gouy_phase_hermite_gauss` | `Paraxial.gouyPhaseHermiteGauss(rayleighRange, z, m, n)` (`Float` and `Measured` forms too) | `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more. | The phase, in radians. |
| `gouy_phase_laguerre_gauss` | `Paraxial.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)` (`Float` and `Measured` forms too) | `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number. | The phase, in radians. |
| `rayleigh_range_propagate` | `ParaxialUncertain.rayleighRangePropagate(values, stdDevs, correlation)` | `waist_radius, wavelength, index`: as in the plain call, each with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning. |
| `beam_radius_propagate` | `ParaxialUncertain.beamRadiusPropagate(values, stdDevs, correlation)` | `waist_radius, rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning. |
| `wavefront_curvature_propagate` | `ParaxialUncertain.wavefrontCurvaturePropagate(values, stdDevs, correlation)` | `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning. |
| `gouy_phase_propagate` | `ParaxialUncertain.gouyPhasePropagate(values, stdDevs, correlation)` | `rayleigh_range, z`: as in the plain call, each with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning. |
| `divergence_half_angle_propagate` | `ParaxialUncertain.divergenceHalfAnglePropagate(values, stdDevs, correlation)` | `waist_radius, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `waist_from_beam_propagate` | `ParaxialUncertain.waistFromBeamPropagate(values, stdDevs, correlation)` | `beam_radius, curvature, wavelength, index`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `rayleigh_range_m2_propagate` | `ParaxialUncertain.rayleighRangeM2Propagate(values, stdDevs, correlation)` | `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `divergence_half_angle_m2_propagate` | `ParaxialUncertain.divergenceHalfAngleM2Propagate(values, stdDevs, correlation)` | `waist_radius, wavelength, index, m2`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `gouy_phase_hermite_gauss_propagate` | `ParaxialUncertain.gouyPhaseHermiteGaussPropagate(values, stdDevs, correlation)` | `rayleigh_range, z (m and n stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `gouy_phase_laguerre_gauss_propagate` | `ParaxialUncertain.gouyPhaseLaguerreGaussPropagate(values, stdDevs, correlation)` | `rayleigh_range, z (p and l stay plain integers, after the real inputs)`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `thick_lens_matrix` | `Paraxial.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)` (`Float` and `Measured` forms too) | `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0. | A ray matrix. |
| `thick_lens_focal_length` | `Paraxial.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)` (`Float` and `Measured` forms too) | `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0. | The focal length, in your length unit. |
| `thin_lens_image` | `Paraxial.thinLensImage(focalLength, objectDistance)` (`Float` and `Measured` forms too) | `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite. | An image: its distance behind the lens and its magnification. |
| `abbe_number` | `Paraxial.abbeNumber(indexD, indexF, indexC)` (`Float` and `Measured` forms too) | `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`. | The Abbe number. A high number means little colour spread. |
| `partial_dispersion` | `Paraxial.partialDispersion(indexShort, indexLong, indexF, indexC)` (`Float` and `Measured` forms too) | `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`. | The partial dispersion, a number without a unit. |
| `axial_colour` | `Paraxial.axialColour(focalLength, abbe)` (`Float` and `Measured` forms too) | `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0. | The focus shift, in your length unit. |
| `achromat_powers` | `Paraxial.achromatPowers(power, abbe1, abbe2)` (`Float` and `Measured` forms too) | `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`. | Two powers: one for each lens. |
| `secondary_spectrum` | `Paraxial.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)` (`Float` and `Measured` forms too) | `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`. | The focus shift that stays, in your length unit. |
| `thick_lens_matrix_propagate` | `ParaxialUncertain.thickLensMatrixPropagate(values, stdDevs, correlation)` | `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `thick_lens_focal_length_propagate` | `ParaxialUncertain.thickLensFocalLengthPropagate(values, stdDevs, correlation)` | `curvature_1, curvature_2, thickness, lens_index, medium_index`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `thin_lens_image_propagate` | `ParaxialUncertain.thinLensImagePropagate(values, stdDevs, correlation)` | `focal_length, object_distance`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `abbe_number_propagate` | `ParaxialUncertain.abbeNumberPropagate(values, stdDevs, correlation)` | `index_d, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `partial_dispersion_propagate` | `ParaxialUncertain.partialDispersionPropagate(values, stdDevs, correlation)` | `index_short, index_long, index_f, index_c`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `axial_colour_propagate` | `ParaxialUncertain.axialColourPropagate(values, stdDevs, correlation)` | `focal_length, abbe`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `achromat_powers_propagate` | `ParaxialUncertain.achromatPowersPropagate(values, stdDevs, correlation)` | `power, abbe_1, abbe_2`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `secondary_spectrum_propagate` | `ParaxialUncertain.secondarySpectrumPropagate(values, stdDevs, correlation)` | `focal_length, abbe_1, abbe_2, partial_1, partial_2`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `propagation` | `Paraxial.propagation(distance)` (`Float` and `Measured` forms too) | `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward. | A ray matrix. |
| `thin_lens` | `Paraxial.thinLens(focalLength)` (`Float` and `Measured` forms too) | `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens. | A ray matrix. |
| `curved_mirror` | `Paraxial.curvedMirror(curvature)` (`Float` and `Measured` forms too) | `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror. | A ray matrix. |
| `curved_interface` | `Paraxial.curvedInterface(curvature, indexBefore, indexAfter)` (`Float` and `Measured` forms too) | `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0. | A ray matrix. |
| `compose` | `Paraxial.compose(second, first)` (`Float` and `Measured` forms too) | `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite. | A ray matrix. |
| `grin_medium` | `Paraxial.grinMedium(length, gradient)` (`Float` and `Measured` forms too) | `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite. | A ray matrix. |
| `matrix_power` | `Paraxial.matrixPower(m, n)` (`Float` and `Measured` forms too) | `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more. | A ray matrix. |
| `system_matrix` | `Paraxial.systemMatrix(elements)` (`Float` and `Measured` forms too) | `elements`: a list of matrices in the order that the light meets them. Each element is finite. | A ray matrix. |
| `trace_ray` | `Paraxial.traceRay(m, ray)` (`Float` and `Measured` forms too) | `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in <abbr title="Angle unit for which a half turn is pi.">[radians](https://en.wikipedia.org/wiki/Radian)</abbr>. Both are finite. | A ray with the new height and slope. |
| `real_refract` | `Paraxial.realRefract(curvature, indexBefore, indexAfter, ray)` (`Float` and `Measured` forms too) | `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite. | A ray after the surface. |
| `real_transfer` | `Paraxial.realTransfer(distance, ray)` (`Float` and `Measured` forms too) | `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite. | A ray at the end of the gap. |
| `determinant` | `Paraxial.determinant(m)` (`Float` and `Measured` forms too) | `m`: a matrix with finite elements. | One number. |
| `compose_propagate` | `ParaxialUncertain.composePropagate(values, stdDevs, correlation)` | `second, first: each of the 4 elements of both matrices`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `determinant_propagate` | `ParaxialUncertain.determinantPropagate(values, stdDevs, correlation)` | `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `trace_ray_propagate` | `ParaxialUncertain.traceRayPropagate(values, stdDevs, correlation)` | `m, ray: each of the 4 elements and the height and the slope`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `matrix_power_propagate` | `ParaxialUncertain.matrixPowerPropagate(values, stdDevs, correlation)` | `m: each of the 4 elements; n stays an exact integer`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `propagation_propagate` | `ParaxialUncertain.propagationPropagate(values, stdDevs, correlation)` | `distance`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `thin_lens_propagate` | `ParaxialUncertain.thinLensPropagate(values, stdDevs, correlation)` | `focal_length`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `curved_mirror_propagate` | `ParaxialUncertain.curvedMirrorPropagate(values, stdDevs, correlation)` | `curvature`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `curved_interface_propagate` | `ParaxialUncertain.curvedInterfacePropagate(values, stdDevs, correlation)` | `curvature, index_1, index_2`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `grin_medium_propagate` | `ParaxialUncertain.grinMediumPropagate(values, stdDevs, correlation)` | `length, gradient`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `real_transfer_propagate` | `ParaxialUncertain.realTransferPropagate(values, stdDevs, correlation)` | `distance, ray`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `real_refract_propagate` | `ParaxialUncertain.realRefractPropagate(values, stdDevs, correlation)` | `curvature, index_1, index_2, ray`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `hermite_gauss_amplitude` | `Paraxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite. | Two numbers: the real and the imaginary part, in 1 per length unit. |
| `hermite_gauss_intensity` | `Paraxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `l`, `m`: whole mode orders, 0 to 10000. `x`, `y`: transverse offsets, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite. | The intensity, in 1 per square length unit. |
| `laguerre_gauss_amplitude` | `Paraxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite. | Two numbers: the real and the imaginary part, in 1 per length unit. |
| `laguerre_gauss_intensity` | `Paraxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `p`: ring number, 0 to 10000. `l`: twist number, whole, size at most 10000. `r`: radius, 0 or more. `phi`: angle in radians, finite. `waist_radius`, `wavelength`, `index`: the waist radius, the vacuum wavelength (one length unit) and the index; each finite and above 0. `z`: distance from the waist, finite. | The intensity, in 1 per square length unit. |
| `elliptical_gauss_amplitude` | `Paraxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)` (`Float` and `Measured` forms too) | `x`, `y`: transverse offsets, finite. `z`: distance on the beam axis, finite. `waist_x`, `waist_y`: waist radii, above 0. `z0_x`, `z0_y`: focus positions, finite. `wavelength`, `index`: above 0 and finite. | Two numbers: the real and the imaginary part, in 1 per length unit. |
| `hermite_gauss_amplitude_u` | `Paraxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`. | Two uncertain values `[re, im]`. |
| `hermite_gauss_intensity_u` | `Paraxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `l`, `m` as plain orders; measured `x`, `y`, `z`, `waist_radius`, `wavelength`, `index`. | One uncertain intensity. |
| `laguerre_gauss_amplitude_u` | `Paraxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`. | Two uncertain values `[re, im]`. |
| `laguerre_gauss_intensity_u` | `Paraxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)` (`Float` and `Measured` forms too) | `p`, `l` as plain orders; measured `r`, `phi`, `z`, `waist_radius`, `wavelength`, `index`. | One uncertain intensity. |
| `elliptical_gauss_amplitude_u` | `Paraxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)` (`Float` and `Measured` forms too) | Measured arrays `position = [x, y, z]`, `waists = [waist_x, waist_y]`, `waist_places = [z0_x, z0_y]`, then measured `wavelength` and `index`. | Two uncertain values `[re, im]`. |
| `transform_q_propagate` | `ParaxialUncertain.transformQPropagate(values, stdDevs, correlation)` | `m, q: each of the 4 elements and the real and imaginary part of q`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `mode_overlap_propagate` | `ParaxialUncertain.modeOverlapPropagate(values, stdDevs, correlation)` | `q1, q2: the real and imaginary part of each`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `round_trip_q_propagate` | `ParaxialUncertain.roundTripQPropagate(values, stdDevs, correlation)` | `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `round_trip_gouy_propagate` | `ParaxialUncertain.roundTripGouyPropagate(values, stdDevs, correlation)` | `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `round_trip_stability_propagate` | `ParaxialUncertain.roundTripStabilityPropagate(values, stdDevs, correlation)` | `m: each of the 4 elements`, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `surface_seidel` | `Paraxial.surfaceSeidel(curvature, indexBefore, indexAfter, marginal, chief)` (`Float` and `Measured` forms too) | `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite. | The five Seidel sums for the surface. |
| `system_seidel` | `Paraxial.systemSeidel(curvatures, indices, gaps, marginal, chief)` (`Float` and `Measured` forms too) | `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface. | The five Seidel sums for the whole system. |
| `stop_shift_seidel` | `Paraxial.stopShiftSeidel(sums, e)` (`Float` and `Measured` forms too) | `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite. | The five Seidel sums for the new stop place. |
| `thin_lens_seidel` | `Paraxial.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)` (`Float` and `Measured` forms too) | `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite. | The five Seidel sums for the lens. |
| `best_form_shape` | `Paraxial.bestFormShape(lensIndex, position)` (`Float` and `Measured` forms too) | `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite. | The shape factor of the best lens. |
| `surface_seidel_propagate` | `ParaxialUncertain.surfaceSeidelPropagate(values, stdDevs, correlation)` | `curvature, indices, marginal and chief rays`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `stop_shift_seidel_propagate` | `ParaxialUncertain.stopShiftSeidelPropagate(values, stdDevs, correlation)` | `the five sums and the shift`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `thin_lens_seidel_propagate` | `ParaxialUncertain.thinLensSeidelPropagate(values, stdDevs, correlation)` | `power, lens_index, shape, position, height, lagrange`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |
| `best_form_shape_propagate` | `ParaxialUncertain.bestFormShapePropagate(values, stdDevs, correlation)` | `lens_index, position`: as in the plain call, each real input with a standard deviation in the unit of the input. | The value with its standard deviation and an optional warning and the gradient. |

### transform_q

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Kotlin call:** `Paraxial.transformQ(m, q)`

### waist_after_system

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Kotlin call:** `Paraxial.waistAfterSystem(m, waist, wavelength, indexIn, indexOut)`

### mode_overlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Kotlin call:** `Paraxial.modeOverlap(q1, q2)`

### mode_matching_distances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Kotlin call:** `Paraxial.modeMatchingDistances(waistIn, waistOut, focalLength, wavelength, index)`

### waist_after_system_propagate

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.waistAfterSystemPropagate(values, stdDevs, correlation)`

### mode_matching_distances_propagate

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.modeMatchingDistancesPropagate(values, stdDevs, correlation)`

### cardinal_points

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Kotlin call:** `Paraxial.cardinalPoints(m, indexIn, indexOut)`

### system_image

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Kotlin call:** `Paraxial.systemImage(m, objectDistance)`

### matrix_from_cardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Kotlin call:** `Paraxial.matrixFromCardinal(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)`

### system_image_propagate

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.systemImagePropagate(values, stdDevs, correlation)`

### cardinal_points_propagate

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.cardinalPointsPropagate(values, stdDevs, correlation)`

### matrix_from_cardinal_propagate

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.matrixFromCardinalPropagate(values, stdDevs, correlation)`

### g_parameter_propagate

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.gParameterPropagate(values, stdDevs, correlation)`

### g_parameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Kotlin call:** `Paraxial.gParameter(length, curvature)`

### cavity_waist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Kotlin call:** `Paraxial.cavityWaist(length, curvature1, curvature2, wavelength)`

### mirror_spot_radii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Kotlin call:** `Paraxial.mirrorSpotRadii(length, curvature1, curvature2, wavelength)`

### gouy_phase_one_pass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Kotlin call:** `Paraxial.gouyPhaseOnePass(length, curvature1, curvature2)`

### round_trip_stability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Kotlin call:** `Paraxial.roundTripStability(m)`

### round_trip_q

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Kotlin call:** `Paraxial.roundTripQ(m)`

### round_trip_gouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Kotlin call:** `Paraxial.roundTripGouy(m)`

### gouy_phase_one_pass_propagate

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.gouyPhaseOnePassPropagate(values, stdDevs, correlation)`

### cavity_waist_propagate

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.cavityWaistPropagate(values, stdDevs, correlation)`

### mirror_spot_radii_propagate

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.mirrorSpotRadiiPropagate(values, stdDevs, correlation)`

### rayleigh_range

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Kotlin call:** `Paraxial.rayleighRange(waistRadius, wavelength, index)`

### beam_radius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Kotlin call:** `Paraxial.beamRadius(waistRadius, rayleighRange, z)`

### wavefront_curvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Kotlin call:** `Paraxial.wavefrontCurvature(rayleighRange, z)`

### gouy_phase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Kotlin call:** `Paraxial.gouyPhase(rayleighRange, z)`

### divergence_half_angle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Kotlin call:** `Paraxial.divergenceHalfAngle(waistRadius, wavelength, index)`

### waist_from_beam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Kotlin call:** `Paraxial.waistFromBeam(beamRadius, curvature, wavelength, index)`

### rayleigh_range_m2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Kotlin call:** `Paraxial.rayleighRangeM2(waistRadius, wavelength, index, m2)`

### divergence_half_angle_m2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Kotlin call:** `Paraxial.divergenceHalfAngleM2(waistRadius, wavelength, index, m2)`

### gouy_phase_hermite_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Kotlin call:** `Paraxial.gouyPhaseHermiteGauss(rayleighRange, z, m, n)`

### gouy_phase_laguerre_gauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Kotlin call:** `Paraxial.gouyPhaseLaguerreGauss(rayleighRange, z, p, l)`

### rayleigh_range_propagate

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.rayleighRangePropagate(values, stdDevs, correlation)`

### beam_radius_propagate

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.beamRadiusPropagate(values, stdDevs, correlation)`

### wavefront_curvature_propagate

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.wavefrontCurvaturePropagate(values, stdDevs, correlation)`

### gouy_phase_propagate

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.gouyPhasePropagate(values, stdDevs, correlation)`

### divergence_half_angle_propagate

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.divergenceHalfAnglePropagate(values, stdDevs, correlation)`

### waist_from_beam_propagate

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.waistFromBeamPropagate(values, stdDevs, correlation)`

### rayleigh_range_m2_propagate

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.rayleighRangeM2Propagate(values, stdDevs, correlation)`

### divergence_half_angle_m2_propagate

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.divergenceHalfAngleM2Propagate(values, stdDevs, correlation)`

### gouy_phase_hermite_gauss_propagate

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.gouyPhaseHermiteGaussPropagate(values, stdDevs, correlation)`

### gouy_phase_laguerre_gauss_propagate

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.gouyPhaseLaguerreGaussPropagate(values, stdDevs, correlation)`

### thick_lens_matrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Kotlin call:** `Paraxial.thickLensMatrix(curvature1, curvature2, thickness, lensIndex, mediumIndex)`

### thick_lens_focal_length

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Kotlin call:** `Paraxial.thickLensFocalLength(curvature1, curvature2, thickness, lensIndex, mediumIndex)`

### thin_lens_image

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Kotlin call:** `Paraxial.thinLensImage(focalLength, objectDistance)`

### abbe_number

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Kotlin call:** `Paraxial.abbeNumber(indexD, indexF, indexC)`

### partial_dispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Kotlin call:** `Paraxial.partialDispersion(indexShort, indexLong, indexF, indexC)`

### axial_colour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Kotlin call:** `Paraxial.axialColour(focalLength, abbe)`

### achromat_powers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Kotlin call:** `Paraxial.achromatPowers(power, abbe1, abbe2)`

### secondary_spectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Kotlin call:** `Paraxial.secondarySpectrum(focalLength, partial1, abbe1, partial2, abbe2)`

### thick_lens_matrix_propagate

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.thickLensMatrixPropagate(values, stdDevs, correlation)`

### thick_lens_focal_length_propagate

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.thickLensFocalLengthPropagate(values, stdDevs, correlation)`

### thin_lens_image_propagate

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.thinLensImagePropagate(values, stdDevs, correlation)`

### abbe_number_propagate

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.abbeNumberPropagate(values, stdDevs, correlation)`

### partial_dispersion_propagate

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.partialDispersionPropagate(values, stdDevs, correlation)`

### axial_colour_propagate

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.axialColourPropagate(values, stdDevs, correlation)`

### achromat_powers_propagate

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.achromatPowersPropagate(values, stdDevs, correlation)`

### secondary_spectrum_propagate

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.secondarySpectrumPropagate(values, stdDevs, correlation)`

### propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Kotlin call:** `Paraxial.propagation(distance)`

### thin_lens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Kotlin call:** `Paraxial.thinLens(focalLength)`

### curved_mirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Kotlin call:** `Paraxial.curvedMirror(curvature)`

### curved_interface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Kotlin call:** `Paraxial.curvedInterface(curvature, indexBefore, indexAfter)`

### compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Kotlin call:** `Paraxial.compose(second, first)`

### grin_medium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Kotlin call:** `Paraxial.grinMedium(length, gradient)`

### matrix_power

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Kotlin call:** `Paraxial.matrixPower(m, n)`

### system_matrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Kotlin call:** `Paraxial.systemMatrix(elements)`

### trace_ray

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Kotlin call:** `Paraxial.traceRay(m, ray)`

### real_refract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Kotlin call:** `Paraxial.realRefract(curvature, indexBefore, indexAfter, ray)`

### real_transfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Kotlin call:** `Paraxial.realTransfer(distance, ray)`

### determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Kotlin call:** `Paraxial.determinant(m)`

### compose_propagate

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.composePropagate(values, stdDevs, correlation)`

### determinant_propagate

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.determinantPropagate(values, stdDevs, correlation)`

### trace_ray_propagate

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.traceRayPropagate(values, stdDevs, correlation)`

### matrix_power_propagate

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.matrixPowerPropagate(values, stdDevs, correlation)`

### propagation_propagate

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.propagationPropagate(values, stdDevs, correlation)`

### thin_lens_propagate

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.thinLensPropagate(values, stdDevs, correlation)`

### curved_mirror_propagate

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.curvedMirrorPropagate(values, stdDevs, correlation)`

### curved_interface_propagate

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.curvedInterfacePropagate(values, stdDevs, correlation)`

### grin_medium_propagate

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.grinMediumPropagate(values, stdDevs, correlation)`

### real_transfer_propagate

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.realTransferPropagate(values, stdDevs, correlation)`

### real_refract_propagate

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.realRefractPropagate(values, stdDevs, correlation)`

### hermite_gauss_amplitude

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Kotlin call:** `Paraxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)`

### hermite_gauss_intensity

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Kotlin call:** `Paraxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)`

### laguerre_gauss_amplitude

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Kotlin call:** `Paraxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)`

### laguerre_gauss_intensity

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Kotlin call:** `Paraxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)`

### elliptical_gauss_amplitude

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Kotlin call:** `Paraxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)`

### hermite_gauss_amplitude_u

**In plain words:** Gives the Hermite-Gauss field and its standard deviation for independent measured inputs.

**Kotlin call:** `Paraxial.hermiteGaussAmplitude(l, m, x, y, z, waistRadius, wavelength, index)`

### hermite_gauss_intensity_u

**In plain words:** Gives the Hermite-Gauss intensity and its standard deviation for independent measured inputs.

**Kotlin call:** `Paraxial.hermiteGaussIntensity(l, m, x, y, z, waistRadius, wavelength, index)`

### laguerre_gauss_amplitude_u

**In plain words:** Gives the Laguerre-Gauss field and its standard deviation for independent measured inputs.

**Kotlin call:** `Paraxial.laguerreGaussAmplitude(p, l, r, phi, z, waistRadius, wavelength, index)`

### laguerre_gauss_intensity_u

**In plain words:** Gives the Laguerre-Gauss intensity and its standard deviation for independent measured inputs.

**Kotlin call:** `Paraxial.laguerreGaussIntensity(p, l, r, phi, z, waistRadius, wavelength, index)`

### elliptical_gauss_amplitude_u

**In plain words:** Gives the elliptical Gaussian field and its standard deviation for independent measured inputs.

**Kotlin call:** `Paraxial.ellipticalGaussAmplitude(x, y, z, waistX, waistY, z0X, z0Y, wavelength, index)`

### transform_q_propagate

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.transformQPropagate(values, stdDevs, correlation)`

### mode_overlap_propagate

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.modeOverlapPropagate(values, stdDevs, correlation)`

### round_trip_q_propagate

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.roundTripQPropagate(values, stdDevs, correlation)`

### round_trip_gouy_propagate

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.roundTripGouyPropagate(values, stdDevs, correlation)`

### round_trip_stability_propagate

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.roundTripStabilityPropagate(values, stdDevs, correlation)`

### surface_seidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Kotlin call:** `Paraxial.surfaceSeidel(curvature, indexBefore, indexAfter, marginal, chief)`

### system_seidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Kotlin call:** `Paraxial.systemSeidel(curvatures, indices, gaps, marginal, chief)`

### stop_shift_seidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Kotlin call:** `Paraxial.stopShiftSeidel(sums, e)`

### thin_lens_seidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Kotlin call:** `Paraxial.thinLensSeidel(power, lensIndex, shape, position, height, lagrange)`

### best_form_shape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Kotlin call:** `Paraxial.bestFormShape(lensIndex, position)`

### surface_seidel_propagate

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.surfaceSeidelPropagate(values, stdDevs, correlation)`

### stop_shift_seidel_propagate

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.stopShiftSeidelPropagate(values, stdDevs, correlation)`

### thin_lens_seidel_propagate

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.thinLensSeidelPropagate(values, stdDevs, correlation)`

### best_form_shape_propagate

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**Kotlin call:** `ParaxialUncertain.bestFormShapePropagate(values, stdDevs, correlation)`

Not in this language: abbe_number_u, achromat_powers_u, axial_colour_u, batch_kernel, beam_radius_u, best_form_shape_u, cardinal_points_u, cavity_waist_u, compose_u, curved_interface_u, curved_mirror_u, determinant_u, divergence_half_angle_batch, divergence_half_angle_m2_u, divergence_half_angle_u, g_parameter_u, gouy_phase_hermite_gauss_u, gouy_phase_laguerre_gauss_u, gouy_phase_one_pass_u, gouy_phase_u, grin_medium_u, matrix_from_cardinal_u, matrix_power_u, mirror_spot_radii_u, mode_matching_distances_u, mode_overlap_u, partial_dispersion_u, propagation_u, rayleigh_range_batch, rayleigh_range_m2_u, rayleigh_range_u, real_refract_u, real_transfer_u, round_trip_gouy_u, round_trip_q_u, round_trip_stability_u, secondary_spectrum_u, stop_shift_seidel_u, surface_seidel_u, system_image_u, thick_lens_focal_length_u, thick_lens_matrix_u, thin_lens_image_u, thin_lens_seidel_u, thin_lens_u, trace_ray_u, transform_q_u, waist_after_system_u, waist_from_beam_u, wavefront_curvature_u

<!-- function table end -->

## Release notes

The newest entry is first.

- **0.1.2 (2026-12-27), repository:** the Kotlin package is in the repository. It is a layer over the Java package with named and default arguments, result types with field names and KDoc. Build it from a checkout, as the Install section shows.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).
The sources of this package are at [github.com/ricemath/ricemath-paraxial/tree/main/kotlin](https://github.com/ricemath/ricemath-paraxial/tree/main/kotlin).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
