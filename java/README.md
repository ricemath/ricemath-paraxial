# paraxial for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-paraxial/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-paraxial/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-paraxial/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-paraxial/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-paraxial/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-paraxial/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-paraxial/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-paraxial/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-paraxial/blob/main/cobol/README.md)

`com.ricemath.paraxial` is the Java package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The method `Paraxial.thinLensImage` tells you where the image forms and how big it is.

The package calls the C library of the same repository. It uses the Foreign Function and Memory API of Java (`java.lang.foreign`).
It has no JNI code and no other package.

## Install

You need Java 22 or later.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-paraxial</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation("com.ricemath:ricemath-paraxial:0.1.2")
```

If the registry does not have this version, build it from the source:

1. Build the C library: `cargo build --release -p ricemath-paraxial-capi`. The library is in `target/release/`.
2. Compile the Java files: `javac --release 22 -d target/java/classes $(find java/src/main/java -name '*.java')`.
3. Make the jar: `jar --create --file ricemath-paraxial.jar -C target/java/classes .`.
4. Run your program with the jar and the system property that names the C library: `java --enable-native-access=ALL-UNNAMED -Dricemath.paraxial.lib=/absolute/path/to/library -cp ricemath-paraxial.jar:. MyProgram`.

The release jar includes the C library and supports Linux x86_64 and aarch64, macOS x86_64 and aarch64, and Windows x86_64.
Windows aarch64 is not included in the current C release matrix.
Enable native access when running your program:

```sh
java --enable-native-access=ALL-UNNAMED -cp ricemath-paraxial-0.1.2.jar:. MyProgram
```

The loader extracts `native/<os>-<arch>/<file>` into a private temporary directory for the process.
It unloads and removes the extracted file and directory at normal process shutdown.
A forced process termination can leave the temporary directory behind.
To use your own C library, set `-Dricemath.paraxial.lib=/absolute/path/to/library`.

The package looks for the C library in this order:

1. The file named by the system property `ricemath.paraxial.lib`.
2. The file named by the environment variable `RICEMATH_PARAXIAL_LIB`.
3. A library packed in the jar.
4. The system library path.

The file is `libricemath_paraxial_capi.so` on Linux, `libricemath_paraxial_capi.dylib` on macOS and `ricemath_paraxial_capi.dll` on Windows.
When none of these works, the exception names the property and the file name that it expects.

Each method uses its own memory for one call and frees it at the end of the call.
You can call the methods from many threads at once.

## Quick start

This program sends a beam with q parameter `i` metres through a lens with focal length 0.1 metres.
At the input plane, the beam is at its waist and its Rayleigh range is 1 metre.
The program prints the new q parameter in metres.

```java
import com.ricemath.paraxial.Paraxial;

public class Example {
    public static void main(String[] args) {
        Paraxial.RayMatrix lens = new Paraxial.RayMatrix(1.0, 0.0, -10.0, 1.0);
        Paraxial.Complex q = Paraxial.transformQ(lens, new Paraxial.Complex(0.0, 1.0));
        System.out.printf("transformQ: %.10g %.10g%n", q.re(), q.im());
    }
}
```

```text
transformQ: -0.09900990099 0.009900990099
```

## How to read an error

A method throws `ParaxialException` when the C library rejects the input or has no value.
The exception is unchecked. The program does not stop: you can catch it and go on.
The exception has these parts:

- `kind()`: the error kind, one of `INVALID_INPUT`, `NO_VALUE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `LIBRARY_NOT_FOUND`.
- `field()`: the name of the input that is not valid.
- `reason()`: a short text that says why.
- `position()`: the place of the argument in the call, counted from 0, or -1.
- `expected()`, `found()`, `index()`: whole numbers that the library gives for some errors. Each one is empty when the library gives none.
- `expectedValue()`, `foundValue()`: the same for numbers with a fraction.

The package never gives you a status code as a number.
This program shows an error. A gap of NaN (not a number) is not valid.

```java
import com.ricemath.paraxial.Paraxial;
import com.ricemath.paraxial.ParaxialException;

public class ErrorExample {
    public static void main(String[] args) {
        try {
            Paraxial.propagation(Double.NaN);
        } catch (ParaxialException e) {
            System.out.printf("kind: %s%n", e.kind());
            System.out.printf("field: %s; reason: %s%n", e.field(), e.reason());
            System.out.printf("position: %d%n", e.position());
            System.out.printf("error: %s%n", e.getMessage());
        }
    }
}
```

```text
kind: INVALID_INPUT
field: distance; reason: must be finite
position: 0
error: INVALID_INPUT distance: must be finite
```

## Functions

Each function has two forms.
The `double` form takes `double` arguments and gives `double` results.
The `float` form takes `float` arguments and gives `float` results.
Give a number with a point, such as `1.0`. A whole number such as `1` picks the `float` form.
A result with more than one number is a `record`, such as `Paraxial.RayMatrix`. The `float` form has its own record, such as `Paraxial.RayMatrixF32`.
A list of numbers is a `double[]` or a `float[]`.
No function takes a callback, so no exception has to cross a C call.
The method `Paraxial.version()` gives the version of the C library.

Not callable from Java: `rm_paraxial_error_kind` (the package reads the error kind itself and gives it as `ParaxialException.kind()`, so a status code never reaches you), `rm_paraxial_error_kind_name` (the name of the kind is the text of the enum constant).


The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel, rayleigh_range_u, beam_radius_u, wavefront_curvature_u, gouy_phase_u, divergence_half_angle_u, waist_from_beam_u, rayleigh_range_m2_u, divergence_half_angle_m2_u, gouy_phase_hermite_gauss_u, gouy_phase_laguerre_gauss_u, thick_lens_matrix_u, thick_lens_focal_length_u, thin_lens_image_u, abbe_number_u, partial_dispersion_u, axial_colour_u, achromat_powers_u, waist_after_system_u, mode_matching_distances_u, system_image_u, cardinal_points_u, matrix_from_cardinal_u, g_parameter_u, gouy_phase_one_pass_u, cavity_waist_u, mirror_spot_radii_u, secondary_spectrum_u, propagation_u, thin_lens_u, curved_mirror_u, curved_interface_u, grin_medium_u, real_refract_u, compose_u, determinant_u, matrix_power_u, trace_ray_u, transform_q_u, mode_overlap_u, round_trip_q_u, round_trip_gouy_u, round_trip_stability_u, real_transfer_u, surface_seidel_u, stop_shift_seidel_u, thin_lens_seidel_u, best_form_shape_u

Each name in the table links to its section.

| Name | Use |
|---|---|
| [`propagation`](#propagation) | Gives the matrix for light that travels through free space. |
| [`thinLens`](#thinlens) | Gives the matrix for a thin lens. |
| [`curvedMirror`](#curvedmirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [`curvedInterface`](#curvedinterface) | Gives the matrix for one curved surface between two materials. |
| [`compose`](#compose) | Joins two matrices into one. |
| [`traceRay`](#traceray) | Follows one ray through a system. |
| [`determinant`](#determinant) | Gives a check number for a matrix. |
| [`rayleighRange`](#rayleighrange) | Tells you how far a laser beam stays narrow after its waist. |
| [`beamRadius`](#beamradius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [`wavefrontCurvature`](#wavefrontcurvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [`gouyPhase`](#gouyphase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [`divergenceHalfAngle`](#divergencehalfangle) | Tells you how fast a laser beam spreads out far from its waist. |
| [`waistFromBeam`](#waistfrombeam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [`transformQ`](#transformq) | Tells you how a lens system changes a laser beam. |
| [`waistAfterSystem`](#waistaftersystem) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [`gParameter`](#gparameter) | Gives the g number of one mirror of a cavity. |
| [`cavityWaist`](#cavitywaist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [`gouyPhaseOnePass`](#gouyphaseonepass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [`thickLensMatrix`](#thicklensmatrix) | Gives the matrix for a lens that has a real thickness. |
| [`thickLensFocalLength`](#thicklensfocallength) | Tells you the focal length of a lens that has a real thickness. |
| [`thinLensImage`](#thinlensimage) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [`cardinalPoints`](#cardinalpoints) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [`surfaceSeidel`](#surfaceseidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [`grinMedium`](#grinmedium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [`realRefract`](#realrefract) | Bends one ray at a curved surface with the exact law of refraction. |
| [`realTransfer`](#realtransfer) | Moves one ray straight through free space with no small-angle rule. |
| [`abbeNumber`](#abbenumber) | Tells you how much the colour of the light changes the index of a glass. |
| [`partialDispersion`](#partialdispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [`axialColour`](#axialcolour) | Tells you how far the focus of a single lens moves between colours. |
| [`secondarySpectrum`](#secondaryspectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [`stopShiftSeidel`](#stopshiftseidel) | Tells you how the five image errors change when you move the aperture stop. |
| [`thinLensSeidel`](#thinlensseidel) | Tells you the five main image errors of one thin lens. |
| [`bestFormShape`](#bestformshape) | Tells you the lens shape that gives the least spherical error. |
| [`modeOverlap`](#modeoverlap) | Tells you how well two beams fit each other. |
| [`systemImage`](#systemimage) | Tells you where a whole system makes the image of an object. |
| [`matrixFromCardinal`](#matrixfromcardinal) | Builds the matrix of a system from its power and principal points. |
| [`roundTripStability`](#roundtripstability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [`roundTripQ`](#roundtripq) | Finds the beam that repeats itself after one round trip. |
| [`roundTripGouy`](#roundtripgouy) | Tells you the Gouy phase of one full round trip. |
| [`rayleighRangeM2`](#rayleighrangem2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [`divergenceHalfAngleM2`](#divergencehalfanglem2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [`gouyPhaseHermiteGauss`](#gouyphasehermitegauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [`gouyPhaseLaguerreGauss`](#gouyphaselaguerregauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [`matrixPower`](#matrixpower) | Repeats the same system many times. |
| [`mirrorSpotRadii`](#mirrorspotradii) | Tells you how wide the beam is on each mirror of a cavity. |
| [`modeMatchingDistances`](#modematchingdistances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [`achromatPowers`](#achromatpowers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [`systemSeidel`](#systemseidel) | Tells you the five main image errors of a whole system of surfaces. |
| [`systemMatrix`](#systemmatrix) | Joins a list of parts into one matrix. |
| [`hermiteGaussAmplitude`](#hermitegaussamplitude) | Gives the field of a Hermite-Gauss beam at one point: the real and the imaginary part. |
| [`hermiteGaussIntensity`](#hermitegaussintensity) | Gives the intensity of a Hermite-Gauss beam at one point. |
| [`laguerreGaussAmplitude`](#laguerregaussamplitude) | Gives the field of a Laguerre-Gauss beam at one point: the real and the imaginary part. |
| [`laguerreGaussIntensity`](#laguerregaussintensity) | Gives the intensity of a Laguerre-Gauss beam at one point. |
| [`ellipticalGaussAmplitude`](#ellipticalgaussamplitude) | Gives the field of an elliptical Gaussian beam at one point: the real and the imaginary part. |

### `propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Java:**

```java
public static RayMatrix propagation(double distance)
public static RayMatrixF32 propagation(float distance)
```

**Inputs:** `distance`: length of the gap, in your length unit. Any finite number. A negative number moves the ray backward.

**Result:** A ray matrix.

**It fails when:** `distance` is NaN (not a number) or infinite.

### `thinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Java:**

```java
public static RayMatrix thinLens(double focalLength)
public static RayMatrixF32 thinLens(float focalLength)
```

**Inputs:** `focal_length`: focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens.

**Result:** A ray matrix.

**It fails when:** `focal_length` is 0, NaN or infinite.

### `curvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Java:**

```java
public static RayMatrix curvedMirror(double curvature)
public static RayMatrixF32 curvedMirror(float curvature)
```

**Inputs:** `curvature`: one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror.

**Result:** A ray matrix.

**It fails when:** `curvature` is NaN or infinite.

### `curvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Java:**

```java
public static RayMatrix curvedInterface(double curvature, double indexBefore, double indexAfter)
public static RayMatrixF32 curvedInterface(float curvature, float indexBefore, float indexAfter)
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. `index_before`: refractive index in front of the surface, above 0. `index_after`: refractive index behind the surface, above 0.

**Result:** A ray matrix.

**It fails when:** `curvature` is not finite, or an index is not finite or is not above 0.

### `compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Java:**

```java
public static RayMatrix compose(RayMatrix second, RayMatrix first)
public static RayMatrixF32 compose(RayMatrixF32 second, RayMatrixF32 first)
```

**Inputs:** `second`: the matrix of the part that light meets second. `first`: the matrix of the part that light meets first. All elements are finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `traceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Java:**

```java
public static Ray traceRay(RayMatrix m, Ray ray)
public static RayF32 traceRay(RayMatrixF32 m, RayF32 ray)
```

**Inputs:** `m`: the system matrix, with finite elements. `ray`: the start height, in your length unit, and the start slope, in radians. Both are finite.

**Result:** A ray with the new height and slope.

**It fails when:** the matrix or the ray is not finite, or the result is too large for the number type.

### `determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Java:**

```java
public static double determinant(RayMatrix m)
public static float determinant(RayMatrixF32 m)
```

**Inputs:** `m`: a matrix with finite elements.

**Result:** One number.

**It fails when:** an element is not finite, or the result is too large for the number type.

### `rayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Java:**

```java
public static double rayleighRange(double waistRadius, double wavelength, double index)
public static float rayleighRange(float waistRadius, float wavelength, float index)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index of the medium. Finite and above 0.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or the result is too large for the number type.

### `beamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Java:**

```java
public static double beamRadius(double waistRadius, double rayleighRange, double z)
public static float beamRadius(float waistRadius, float rayleighRange, float z)
```

**Inputs:** `waist_radius`: radius at the waist, in your length unit. Finite and above 0. `rayleigh_range`: the Rayleigh range, in the same unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. Positive is after the waist.

**Result:** The beam radius at `z`, in your length unit.

**It fails when:** `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `wavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Java:**

```java
public static double wavefrontCurvature(double rayleighRange, double z)
public static float wavefrontCurvature(float rayleighRange, float z)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The curvature, in 1 per your length unit. It is 0 at the waist.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `gouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Java:**

```java
public static double gouyPhase(double rayleighRange, double z)
public static float gouyPhase(float rayleighRange, float z)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, or `z` is not finite.

### `divergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Java:**

```java
public static double divergenceHalfAngle(double waistRadius, double wavelength, double index)
public static float divergenceHalfAngle(float waistRadius, float wavelength, float index)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0.

### `waistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Java:**

```java
public static Waist waistFromBeam(double beamRadius, double curvature, double wavelength, double index)
public static WaistF32 waistFromBeam(float beamRadius, float curvature, float wavelength, float index)
```

**Inputs:** `beam_radius`: radius at the measured place, in your length unit. Finite and above 0. `curvature`: wave front curvature there, in 1 per your length unit. Finite. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0.

**Result:** A waist: its radius and its distance from the measured place.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result is too large.

### `transformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Java:**

```java
public static Complex transformQ(RayMatrix m, Complex q)
public static ComplexF32 transformQ(RayMatrixF32 m, ComplexF32 q)
```

**Inputs:** `m`: the system matrix. All elements are finite. `q`: the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam.

**Result:** The q parameter after the system.

**It fails when:** an element of `m` or a part of `q` is not finite, or the result has no finite value.

### `waistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Java:**

```java
public static Waist waistAfterSystem(RayMatrix m, Waist waist, double wavelength, double indexIn, double indexOut)
public static WaistF32 waistAfterSystem(RayMatrixF32 m, WaistF32 waist, float wavelength, float indexIn, float indexOut)
```

**Inputs:** `m`: the system matrix. All elements are finite. `waist`: the waist before the system: its radius and its position. `wavelength`: vacuum wavelength, in your length unit. Finite and above 0. `index_in`: index before the system, above 0. `index_out`: index after the system, above 0.

**Result:** The new waist: its radius and its position.

**It fails when:** an input is not finite or is not above 0 where it must be, or the result has no finite value.

### `gParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Java:**

```java
public static double gParameter(double length, double curvature)
public static float gParameter(float length, float curvature)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature`: mirror curvature, in 1 per your length unit. Finite.

**Result:** The g number.

**It fails when:** `length` is not finite or not above 0, or `curvature` is not finite.

### `cavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Java:**

```java
public static Waist cavityWaist(double length, double curvature1, double curvature2, double wavelength)
public static WaistF32 cavityWaist(float length, float curvature1, float curvature2, float wavelength)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** A waist: its radius and its distance from the first mirror.

**It fails when:** an input is not valid, or the cavity is not stable and has no steady beam.

### `gouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Java:**

```java
public static double gouyPhaseOnePass(double length, double curvature1, double curvature2)
public static float gouyPhaseOnePass(float length, float curvature1, float curvature2)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite.

**Result:** The phase, in radians.

**It fails when:** an input is not valid, or the cavity is not stable.

### `thickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Java:**

```java
public static RayMatrix thickLensMatrix(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
public static RayMatrixF32 thickLensMatrix(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, or an element of the result is too large.

### `thickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Java:**

```java
public static double thickLensFocalLength(double curvature1, double curvature2, double thickness, double lensIndex, double mediumIndex)
public static float thickLensFocalLength(float curvature1, float curvature2, float thickness, float lensIndex, float mediumIndex)
```

**Inputs:** `curvature_1`: curvature of the first face, in 1 per your length unit. Finite. `curvature_2`: curvature of the second face, in 1 per your length unit. Finite. `thickness`: thickness on the axis, in your length unit. Finite. `lens_index`: index of the glass, above 0. `medium_index`: index around the lens, above 0.

**Result:** The focal length, in your length unit.

**It fails when:** an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite.

### `thinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Java:**

```java
public static Image thinLensImage(double focalLength, double objectDistance)
public static ImageF32 thinLensImage(float focalLength, float objectDistance)
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `object_distance`: distance from the object to the lens, in the same unit. Finite.

**Result:** An image: its distance behind the lens and its magnification.

**It fails when:** an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity.

### `cardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Java:**

```java
public static CardinalPoints cardinalPoints(RayMatrix m, double indexIn, double indexOut)
public static CardinalPointsF32 cardinalPoints(RayMatrixF32 m, float indexIn, float indexOut)
```

**Inputs:** `m`: the system matrix. All elements are finite. `index_in`: index in front of the system. Finite and above 0. `index_out`: index behind the system. Finite and above 0.

**Result:** The power and the places of the focal, principal and nodal points.

**It fails when:** an input is not valid, or the system has no power (an afocal system has no finite points).

### `surfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Java:**

```java
public static SeidelSums surfaceSeidel(double curvature, double indexBefore, double indexAfter, Ray marginal, Ray chief)
public static SeidelSumsF32 surfaceSeidel(float curvature, float indexBefore, float indexAfter, RayF32 marginal, RayF32 chief)
```

**Inputs:** `curvature`: curvature of the surface, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `marginal`: the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. `chief`: the chief ray (a ray through the centre of the opening), as height and slope. Finite.

**Result:** The five Seidel sums for the surface.

**It fails when:** an input is not finite, an index is not above 0, or a sum is not finite.

### `grinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Java:**

```java
public static RayMatrix grinMedium(double length, double gradient)
public static RayMatrixF32 grinMedium(float length, float gradient)
```

**Inputs:** `length`: length of the rod, in your length unit. Finite. `gradient`: strength of the index change, in 1 per your length unit. Finite.

**Result:** A ray matrix.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `realRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Java:**

```java
public static Ray realRefract(double curvature, double indexBefore, double indexAfter, Ray ray)
public static RayF32 realRefract(float curvature, float indexBefore, float indexAfter, RayF32 ray)
```

**Inputs:** `curvature`: one divided by the radius, in 1 per your length unit. Finite. `index_before`: index before the surface, above 0. `index_after`: index after the surface, above 0. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray after the surface.

**It fails when:** an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection).

### `realTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Java:**

```java
public static Ray realTransfer(double distance, Ray ray)
public static RayF32 realTransfer(float distance, RayF32 ray)
```

**Inputs:** `distance`: length of the gap, in your length unit. Finite. `ray`: the height and the tangent of the slope angle. Both are finite.

**Result:** A ray at the end of the gap.

**It fails when:** an input is not finite, or the result is too large for the number type.

### `abbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Java:**

```java
public static double abbeNumber(double indexD, double indexF, double indexC)
public static float abbeNumber(float indexD, float indexF, float indexC)
```

**Inputs:** `index_d`: index at the yellow d line. Finite and above 0. `index_f`: index at the blue F line. Finite and above 0. `index_c`: index at the red C line. Finite and above 0, and not equal to `index_f`.

**Result:** The Abbe number. A high number means little colour spread.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `partialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Java:**

```java
public static double partialDispersion(double indexShort, double indexLong, double indexF, double indexC)
public static float partialDispersion(float indexShort, float indexLong, float indexF, float indexC)
```

**Inputs:** `index_short`: index at the shorter wavelength. Finite and above 0. `index_long`: index at the longer wavelength. Finite and above 0. `index_f`: index at the F line. Finite and above 0. `index_c`: index at the C line. Finite and above 0, and not equal to `index_f`.

**Result:** The partial dispersion, a number without a unit.

**It fails when:** an index is not valid, `index_f` equals `index_c`, or the result is not finite.

### `axialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Java:**

```java
public static double axialColour(double focalLength, double abbe)
public static float axialColour(float focalLength, float abbe)
```

**Inputs:** `focal_length`: focal length, in your length unit. Finite and not 0. `abbe`: Abbe number of the glass. Finite and not 0.

**Result:** The focus shift, in your length unit.

**It fails when:** an input is not finite or is 0, or the result is not finite.

### `secondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Java:**

```java
public static double secondarySpectrum(double focalLength, double partial1, double abbe1, double partial2, double abbe2)
public static float secondarySpectrum(float focalLength, float partial1, float abbe1, float partial2, float abbe2)
```

**Inputs:** `focal_length`: focal length of the pair, in your length unit. Finite and not 0. `partial_1`: partial dispersion of the first glass. Finite. `abbe_1`: Abbe number of the first glass. Finite and not 0. `partial_2`: partial dispersion of the second glass. Finite. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** The focus shift that stays, in your length unit.

**It fails when:** an input is not valid, the two Abbe numbers are equal, or the result is not finite.

### `stopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Java:**

```java
public static SeidelSums stopShiftSeidel(SeidelSums sums, double e)
public static SeidelSumsF32 stopShiftSeidel(SeidelSumsF32 sums, float e)
```

**Inputs:** `sums`: the five Seidel sums for the first stop place. Finite. `e`: the stop shift, a number without a unit. Finite.

**Result:** The five Seidel sums for the new stop place.

**It fails when:** an input is not finite, or a result is not finite.

### `thinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Java:**

```java
public static SeidelSums thinLensSeidel(double power, double lensIndex, double shape, double position, double height, double lagrange)
public static SeidelSumsF32 thinLensSeidel(float power, float lensIndex, float shape, float position, float height, float lagrange)
```

**Inputs:** `power`: power of the lens, in 1 per your length unit. Finite and not 0. `lens_index`: index of the glass. Finite and above 1. `shape`: the shape factor of the lens. Finite. `position`: the object position factor. Finite. `height`: marginal ray height at the lens, in your length unit. Finite. `lagrange`: the Lagrange invariant of the system. Finite.

**Result:** The five Seidel sums for the lens.

**It fails when:** an input is not valid, or a sum is not finite.

### `bestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Java:**

```java
public static double bestFormShape(double lensIndex, double position)
public static float bestFormShape(float lensIndex, float position)
```

**Inputs:** `lens_index`: index of the glass. Finite and above 1. `position`: the object position factor. Finite.

**Result:** The shape factor of the best lens.

**It fails when:** an input is not finite, `lens_index` is not above 1, or the result is not finite.

### `modeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Java:**

```java
public static double modeOverlap(Complex q1, Complex q2)
public static float modeOverlap(ComplexF32 q1, ComplexF32 q2)
```

**Inputs:** `q1`: the q parameter of the first beam. `q2`: the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit.

**Result:** A number from 0 to 1. A value of 1 means a perfect fit.

**It fails when:** `q1` or `q2` is not valid, or the result is too large.

### `systemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Java:**

```java
public static Image systemImage(RayMatrix m, double objectDistance)
public static ImageF32 systemImage(RayMatrixF32 m, float objectDistance)
```

**Inputs:** `m`: the system matrix, from the object plane to the image plane. All elements are finite. `object_distance`: distance from the front of the system to the object, in your length unit. Finite.

**Result:** An image: its distance and its magnification.

**It fails when:** an input is not finite, or the image is at infinity.

### `matrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Java:**

```java
public static RayMatrix matrixFromCardinal(double power, double frontPrincipalPoint, double backPrincipalPoint, double indexIn, double indexOut)
public static RayMatrixF32 matrixFromCardinal(float power, float frontPrincipalPoint, float backPrincipalPoint, float indexIn, float indexOut)
```

**Inputs:** `power`: the power of the system, in 1 per your length unit. Finite and not 0. `front_principal_point`: place of the front principal point, in your length unit. Finite. `back_principal_point`: place of the back principal point, in the same unit. Finite. `index_in`: index in front. Finite and above 0. `index_out`: index behind. Finite and above 0.

**Result:** A ray matrix.

**It fails when:** an input is not valid, the power is 0, or a result is not finite.

### `roundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Java:**

```java
public static double roundTripStability(RayMatrix m)
public static float roundTripStability(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** A number. The cavity is stable when its size is below 1.

**It fails when:** an element of `m` is not finite, or the result is too large.

### `roundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Java:**

```java
public static Complex roundTripQ(RayMatrix m)
public static ComplexF32 roundTripQ(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The q parameter of the repeating beam, a complex number.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `roundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Java:**

```java
public static double roundTripGouy(RayMatrix m)
public static float roundTripGouy(RayMatrixF32 m)
```

**Inputs:** `m`: the matrix of one full round trip. All elements are finite.

**Result:** The phase, in radians.

**It fails when:** an element of `m` is not finite, or the cavity is not stable.

### `rayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Java:**

```java
public static double rayleighRangeM2(double waistRadius, double wavelength, double index, double m2)
public static float rayleighRangeM2(float waistRadius, float wavelength, float index, float m2)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The Rayleigh range, in your length unit.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `divergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Java:**

```java
public static double divergenceHalfAngleM2(double waistRadius, double wavelength, double index, double m2)
public static float divergenceHalfAngleM2(float waistRadius, float wavelength, float index, float m2)
```

**Inputs:** `waist_radius`: radius of the waist, in your length unit. Finite and above 0. `wavelength`: vacuum wavelength, in the same unit. Finite and above 0. `index`: refractive index. Finite and above 0. `m2`: the M squared value. Finite and at least 1.

**Result:** The half angle, in radians.

**It fails when:** an input is not finite or is not above 0, or `m2` is below 1.

### `gouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Java:**

```java
public static double gouyPhaseHermiteGauss(double rayleighRange, double z, int m, int n)
public static float gouyPhaseHermiteGauss(float rayleighRange, float z, int m, int n)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `m`: mode number across, a whole number of 0 or more. `n`: mode number up and down, a whole number of 0 or more.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `gouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Java:**

```java
public static double gouyPhaseLaguerreGauss(double rayleighRange, double z, int p, int l)
public static float gouyPhaseLaguerreGauss(float rayleighRange, float z, int p, int l)
```

**Inputs:** `rayleigh_range`: the Rayleigh range, in your length unit. Finite and above 0. `z`: distance from the waist, in the same unit. Finite. `p`: ring number, a whole number of 0 or more. `l`: twist number, any whole number.

**Result:** The phase, in radians.

**It fails when:** `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large.

### `matrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Java:**

```java
public static RayMatrix matrixPower(RayMatrix m, int n)
public static RayMatrixF32 matrixPower(RayMatrixF32 m, int n)
```

**Inputs:** `m`: the matrix of one pass, with finite elements. `n`: the number of passes, a whole number of 0 or more.

**Result:** A ray matrix.

**It fails when:** an element of `m` is not finite, or a product is too large for the number type.

### `mirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Java:**

```java
public static MirrorSpotRadii mirrorSpotRadii(double length, double curvature1, double curvature2, double wavelength)
public static MirrorSpotRadiiF32 mirrorSpotRadii(float length, float curvature1, float curvature2, float wavelength)
```

**Inputs:** `length`: distance between the mirrors, in your length unit. Finite and above 0. `curvature_1`: curvature of the first mirror, in 1 per your length unit. Finite. `curvature_2`: curvature of the second mirror, in 1 per your length unit. Finite. `wavelength`: wavelength in the cavity, in the same length unit. Finite and above 0.

**Result:** Two radii: on the first mirror and on the second mirror.

**It fails when:** an input is not valid, or the cavity is not stable.

### `modeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Java:**

```java
public static ModeMatchingDistances modeMatchingDistances(double waistIn, double waistOut, double focalLength, double wavelength, double index)
public static ModeMatchingDistancesF32 modeMatchingDistances(float waistIn, float waistOut, float focalLength, float wavelength, float index)
```

**Inputs:** `waist_in`: radius of the first waist, in your length unit. Above 0. `waist_out`: radius of the wanted waist, in the same unit. Above 0. `focal_length`: focal length of the lens, in the same unit. Above 0. `wavelength`: vacuum wavelength, in the same unit. Above 0. `index`: refractive index. Above 0.

**Result:** Two distances: from the first waist to the lens, and from the lens to the new waist.

**It fails when:** an input is not finite or is not above 0, or the focal length is too short for this pair of waists.

### `achromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Java:**

```java
public static AchromatPowers achromatPowers(double power, double abbe1, double abbe2)
public static AchromatPowersF32 achromatPowers(float power, float abbe1, float abbe2)
```

**Inputs:** `power`: the wanted power of the pair, in 1 per your length unit. Finite and not 0. `abbe_1`: Abbe number of the first glass. Finite and not 0. `abbe_2`: Abbe number of the second glass. Finite, not 0 and not equal to `abbe_1`.

**Result:** Two powers: one for each lens.

**It fails when:** an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite.

### `systemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Java:**

```java
public static SeidelSums systemSeidel(double[] curvatures, double[] indices, double[] gaps, Ray marginal, Ray chief)
public static SeidelSumsF32 systemSeidel(float[] curvatures, float[] indices, float[] gaps, RayF32 marginal, RayF32 chief)
```

**Inputs:** `curvatures`: a list with the curvature of each surface, in 1 per your length unit. Finite. `indices`: a list with the index after each surface. Above 0. `gaps`: a list with the distance from each surface to the next one, in your length unit. Finite. `marginal`: the marginal ray at the first surface. `chief`: the chief ray at the first surface.

**Result:** The five Seidel sums for the whole system.

**It fails when:** the lists have lengths that do not fit, an input is not valid, or a sum is not finite.

### `systemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Java:**

```java
public static RayMatrix systemMatrix(RayMatrix[] elements)
public static RayMatrixF32 systemMatrix(RayMatrixF32[] elements)
```

**Inputs:** `elements`: a list of matrices in the order that the light meets them. Each element is finite.

**Result:** A ray matrix.

**It fails when:** an element is not finite, or a product is too large for the number type.

### `hermiteGaussAmplitude`

**In plain words:** Tells you the complex light field of a Hermite-Gauss laser mode at one point. Use it to compute overlaps and profiles.

**Java:**

```java
public static Complex hermiteGaussAmplitude(int l, int m, double x, double y, double z, double waistRadius, double wavelength, double index)
public static ComplexF32 hermiteGaussAmplitude(int l, int m, float x, float y, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `l`: the order along x (the azimuthal order for Laguerre-Gauss), a whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). `m`: the order along y, a whole number from 0 to 10000. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist, finite and above 0. `wavelength`: vacuum wavelength, finite and above 0. `index`: refractive index, finite and above 0. Lengths share one unit. Positions are finite.

**Result:** The field as a complex number: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `hermiteGaussIntensity`

**In plain words:** Tells you how bright a Hermite-Gauss laser mode is at one point. Use it to plot a profile.

**Java:**

```java
public static double hermiteGaussIntensity(int l, int m, double x, double y, double z, double waistRadius, double wavelength, double index)
public static float hermiteGaussIntensity(int l, int m, float x, float y, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `l`: the order along x (the azimuthal order for Laguerre-Gauss), a whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). `m`: the order along y, a whole number from 0 to 10000. `x`: position along x. `y`: position along y. `z`: position along the axis. `waistRadius`: radius of the waist, finite and above 0. `wavelength`: vacuum wavelength, finite and above 0. `index`: refractive index, finite and above 0. Lengths share one unit. Positions are finite.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `laguerreGaussAmplitude`

**In plain words:** Tells you the complex light field of a Laguerre-Gauss laser mode, a beam with rings and a twist, at one point.

**Java:**

```java
public static Complex laguerreGaussAmplitude(int p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
public static ComplexF32 laguerreGaussAmplitude(int p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `p`: the radial order, a whole number from 0 to 10000. `l`: the order along x (the azimuthal order for Laguerre-Gauss), a whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist, finite and above 0. `wavelength`: vacuum wavelength, finite and above 0. `index`: refractive index, finite and above 0. Lengths share one unit. Positions are finite.

**Result:** The field as a complex number: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `laguerreGaussIntensity`

**In plain words:** Tells you how bright a Laguerre-Gauss laser mode is at one point.

**Java:**

```java
public static double laguerreGaussIntensity(int p, int l, double r, double phi, double z, double waistRadius, double wavelength, double index)
public static float laguerreGaussIntensity(int p, int l, float r, float phi, float z, float waistRadius, float wavelength, float index)
```

**Inputs:** `p`: the radial order, a whole number from 0 to 10000. `l`: the order along x (the azimuthal order for Laguerre-Gauss), a whole number from 0 to 10000 (for Laguerre-Gauss, from -10000 to 10000). `r`: distance from the axis, not below 0. `phi`: angle around the axis, in radians. `z`: position along the axis. `waistRadius`: radius of the waist, finite and above 0. `wavelength`: vacuum wavelength, finite and above 0. `index`: refractive index, finite and above 0. Lengths share one unit. Positions are finite.

**Result:** The intensity, in 1/length squared.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.

### `ellipticalGaussAmplitude`

**In plain words:** Tells you the complex light field of a beam that is wider in one direction than the other, with its own waist and focus on each axis.

**Java:**

```java
public static Complex ellipticalGaussAmplitude(double x, double y, double z, double waistX, double waistY, double z0X, double z0Y, double wavelength, double index)
public static ComplexF32 ellipticalGaussAmplitude(float x, float y, float z, float waistX, float waistY, float z0X, float z0Y, float wavelength, float index)
```

**Inputs:** `x`: position along x. `y`: position along y. `z`: position along the axis. `waistX`: waist radius along x, finite and above 0. `waistY`: waist radius along y, finite and above 0. `z0X`: position of the waist along x. `z0Y`: position of the waist along y. `wavelength`: vacuum wavelength, finite and above 0. `index`: refractive index, finite and above 0. Lengths share one unit. Positions are finite.

**Result:** The field as a complex number: `re` is the real part and `im` is the imaginary part. The total power is 1, so the unit is 1/length.

**It fails when:** an order is above 10000, a waist, the wavelength or the index is not above 0, or a number is not finite.


## Numbers with an uncertainty

Use this section when your inputs are measured numbers with a standard deviation. Plain calls do not change: `Paraxial.thinLensImage(0.1, 0.2)` gives the same bits as before.
Each function has a second method with the same name. It takes one `Measured` (a value and a standard deviation) for each real input, in the order of the plain method, and gives a `Propagated`.

| Plain call | Call with uncertainty |
| --- | --- |
| `Paraxial.thinLensImage(a, b)` | `Paraxial.thinLensImage(new Measured(a, ua), new Measured(b, ub))` |

`Measured.exact(x)` is an input with no uncertainty. `Propagated.warnings()` lists the `near_limit` warnings and the unavailable outputs. `Propagated.isAvailable()` is `true` when every output has a value.
To give a correlation matrix, call the `Propagate` method of `ParaxialUncertain` with the values, the standard deviations and the matrix (`null` for the identity).

```java
import com.ricemath.paraxial.Measured;
import com.ricemath.paraxial.Paraxial;
import com.ricemath.paraxial.ParaxialUncertain;
import com.ricemath.paraxial.Propagated;

public class Uncertain {
    public static void main(String[] args) {
        Paraxial.Image plain = Paraxial.thinLensImage(0.1, 0.2);
        Propagated r = Paraxial.thinLensImage(new Measured(0.1, 0.001), new Measured(0.2, 0.002));
        System.out.printf("plain distance: %.6g%n", plain.distance());
        System.out.printf("uncertain distance: %.6g +- %.3g%n", r.value(0), r.stdDev(0));
        System.out.printf("same bits: %b%n", Double.doubleToLongBits(plain.distance()) == Double.doubleToLongBits(r.value(0)));
        Propagated e = Paraxial.thinLensImage(Measured.exact(0.1), new Measured(0.2, 0.002));
        System.out.printf("exact focal length: %.3g%n", e.stdDev(0));
        double[][] correlation = {{1.0, 0.5}, {0.5, 1.0}};
        Propagated c = ParaxialUncertain.thinLensImagePropagate(new double[] {0.1, 0.2}, new double[] {0.001, 0.002}, correlation);
        System.out.printf("correlated: %.3g%n", c.stdDev(0));
        System.out.printf("warnings: %s, available: %b%n", r.warnings(), r.isAvailable());
    }
}
```

```text
plain distance: 0.200000
uncertain distance: 0.200000 +- 0.00447
same bits: true
exact focal length: 0.00200
correlated: 0.00346
warnings: [], available: true
```

<!-- propagate sections begin (tools/java/gen_uncertain.py) -->

## Functions with uncertain inputs

Each method takes the values, the standard deviations and a correlation matrix (`null` for the identity). It gives a `Propagated` with the values, the standard deviations, the gradient and the warnings.

### `propagationPropagate`

**In plain words:** The uncertain form of [`propagation`](#propagation); it gives the ray matrix of free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated propagationPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `thinLensPropagate`

**In plain words:** The uncertain form of [`thin_lens`](#thin_lens); it gives the ray matrix of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated thinLensPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `curvedMirrorPropagate`

**In plain words:** The uncertain form of [`curved_mirror`](#curved_mirror); it gives the ray matrix of a curved mirror and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated curvedMirrorPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `curvedInterfacePropagate`

**In plain words:** The uncertain form of [`curved_interface`](#curved_interface); it gives the ray matrix of a curved interface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated curvedInterfacePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `grinMediumPropagate`

**In plain words:** The uncertain form of [`grin_medium`](#grin_medium); it gives the ray matrix of a gradient-index medium and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated grinMediumPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `realTransferPropagate`

**In plain words:** The uncertain form of [`real_transfer`](#real_transfer); it gives the ray after a straight step through free space and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated realTransferPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `realRefractPropagate`

**In plain words:** The uncertain form of [`real_refract`](#real_refract); it gives the refracted ray at a curved surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated realRefractPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `rayleighRangePropagate`

**In plain words:** The uncertain form of [`rayleigh_range`](#rayleigh_range); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated rayleighRangePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `beamRadiusPropagate`

**In plain words:** The uncertain form of [`beam_radius`](#beam_radius); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated beamRadiusPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `wavefrontCurvaturePropagate`

**In plain words:** The uncertain form of [`wavefront_curvature`](#wavefront_curvature); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated wavefrontCurvaturePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `gouyPhasePropagate`

**In plain words:** The uncertain form of [`gouy_phase`](#gouy_phase); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated gouyPhasePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `divergenceHalfAnglePropagate`

**In plain words:** The uncertain form of [`divergence_half_angle`](#divergence_half_angle); it gives the half angle of the beam spread and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated divergenceHalfAnglePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `waistFromBeamPropagate`

**In plain words:** The uncertain form of [`waist_from_beam`](#waist_from_beam); it gives the waist radius and its position, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated waistFromBeamPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `rayleighRangeM2Propagate`

**In plain words:** The uncertain form of [`rayleigh_range_m2`](#rayleigh_range_m2); it gives the Rayleigh range of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated rayleighRangeM2Propagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `divergenceHalfAngleM2Propagate`

**In plain words:** The uncertain form of [`divergence_half_angle_m2`](#divergence_half_angle_m2); it gives the half angle of a real beam and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated divergenceHalfAngleM2Propagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `gouyPhaseHermiteGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_hermite_gauss`](#gouy_phase_hermite_gauss); it gives the Gouy phase of a Hermite-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated gouyPhaseHermiteGaussPropagate(double[] values, double[] stdDevs, double[][] correlation, int m, int n)
```

### `gouyPhaseLaguerreGaussPropagate`

**In plain words:** The uncertain form of [`gouy_phase_laguerre_gauss`](#gouy_phase_laguerre_gauss); it gives the Gouy phase of a Laguerre-Gauss mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated gouyPhaseLaguerreGaussPropagate(double[] values, double[] stdDevs, double[][] correlation, int p, int l)
```

### `waistAfterSystemPropagate`

**In plain words:** The uncertain form of [`waist_after_system`](#waist_after_system); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated waistAfterSystemPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `modeMatchingDistancesPropagate`

**In plain words:** The uncertain form of [`mode_matching_distances`](#mode_matching_distances); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated modeMatchingDistancesPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `systemImagePropagate`

**In plain words:** The uncertain form of [`system_image`](#system_image); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated systemImagePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `cardinalPointsPropagate`

**In plain words:** The uncertain form of [`cardinal_points`](#cardinal_points); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated cardinalPointsPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `matrixFromCardinalPropagate`

**In plain words:** The uncertain form of [`matrix_from_cardinal`](#matrix_from_cardinal); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated matrixFromCardinalPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `gParameterPropagate`

**In plain words:** The uncertain form of [`g_parameter`](#g_parameter); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated gParameterPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `gouyPhaseOnePassPropagate`

**In plain words:** The uncertain form of [`gouy_phase_one_pass`](#gouy_phase_one_pass); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated gouyPhaseOnePassPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `cavityWaistPropagate`

**In plain words:** The uncertain form of [`cavity_waist`](#cavity_waist); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated cavityWaistPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `mirrorSpotRadiiPropagate`

**In plain words:** The uncertain form of [`mirror_spot_radii`](#mirror_spot_radii); it gives the result, its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated mirrorSpotRadiiPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `thickLensMatrixPropagate`

**In plain words:** The uncertain form of [`thick_lens_matrix`](#thick_lens_matrix); it gives the four matrix elements, as four outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated thickLensMatrixPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `thickLensFocalLengthPropagate`

**In plain words:** The uncertain form of [`thick_lens_focal_length`](#thick_lens_focal_length); it gives the focal length of a thick lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated thickLensFocalLengthPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `thinLensImagePropagate`

**In plain words:** The uncertain form of [`thin_lens_image`](#thin_lens_image); it gives the image distance and the magnification, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated thinLensImagePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `abbeNumberPropagate`

**In plain words:** The uncertain form of [`abbe_number`](#abbe_number); it gives the Abbe number and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated abbeNumberPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `partialDispersionPropagate`

**In plain words:** The uncertain form of [`partial_dispersion`](#partial_dispersion); it gives the partial dispersion and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated partialDispersionPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `axialColourPropagate`

**In plain words:** The uncertain form of [`axial_colour`](#axial_colour); it gives the axial colour and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated axialColourPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `achromatPowersPropagate`

**In plain words:** The uncertain form of [`achromat_powers`](#achromat_powers); it gives the two powers of the pair, as two outputs and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated achromatPowersPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `secondarySpectrumPropagate`

**In plain words:** The uncertain form of [`secondary_spectrum`](#secondary_spectrum); it gives the secondary spectrum of a lens pair and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated secondarySpectrumPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `surfaceSeidelPropagate`

**In plain words:** The uncertain form of [`surface_seidel`](#surface_seidel); it gives the Seidel sums of one surface and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated surfaceSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `stopShiftSeidelPropagate`

**In plain words:** The uncertain form of [`stop_shift_seidel`](#stop_shift_seidel); it gives the Seidel sums after a shift of the stop and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated stopShiftSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `thinLensSeidelPropagate`

**In plain words:** The uncertain form of [`thin_lens_seidel`](#thin_lens_seidel); it gives the Seidel sums of a thin lens and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated thinLensSeidelPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `bestFormShapePropagate`

**In plain words:** The uncertain form of [`best_form_shape`](#best_form_shape); it gives the lens shape of least spherical aberration and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated bestFormShapePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `composePropagate`

**In plain words:** The uncertain form of [`compose`](#compose); it gives the product of two ray matrices and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated composePropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `traceRayPropagate`

**In plain words:** The uncertain form of [`trace_ray`](#trace_ray); it gives the ray after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated traceRayPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `determinantPropagate`

**In plain words:** The uncertain form of [`determinant`](#determinant); it gives the determinant of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated determinantPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `matrixPowerPropagate`

**In plain words:** The uncertain form of [`matrix_power`](#matrix_power); it gives the n-th power of a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated matrixPowerPropagate(double[] values, double[] stdDevs, double[][] correlation, int n)
```

### `transformQPropagate`

**In plain words:** The uncertain form of [`transform_q`](#transform_q); it gives the new complex beam parameter after a ray matrix and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated transformQPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `modeOverlapPropagate`

**In plain words:** The uncertain form of [`mode_overlap`](#mode_overlap); it gives the power overlap of two beams and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated modeOverlapPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `roundTripQPropagate`

**In plain words:** The uncertain form of [`round_trip_q`](#round_trip_q); it gives the complex beam parameter of the cavity mode and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated roundTripQPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `roundTripGouyPropagate`

**In plain words:** The uncertain form of [`round_trip_gouy`](#round_trip_gouy); it gives the round-trip Gouy phase and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated roundTripGouyPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

### `roundTripStabilityPropagate`

**In plain words:** The uncertain form of [`round_trip_stability`](#round_trip_stability); it gives the round-trip stability parameter and its standard deviation and the full gradient. Use it when the inputs are measured.

**Java:**

```java
public static Propagated roundTripStabilityPropagate(double[] values, double[] stdDevs, double[][] correlation)
```

<!-- propagate sections end -->

## Release notes

The newest entry is first.

- **0.1.2 (2026-12-22), repository:** the Java package is in the repository. It has all 49 functions of the C library in the `double` and `float` forms, one exception class with the error kind and the error fields, and a loader for the C library. Build it from a checkout, as the Install section shows.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).
The sources of this package are at [github.com/ricemath/ricemath-paraxial/tree/main/java](https://github.com/ricemath/ricemath-paraxial/tree/main/java).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

Use these relations for rays close to the optical axis and small angles.
They do not model full lens design, glass dispersion tables, or large-angle beam propagation.
The tests are plain Java programs in `java/src/test/java`. Run them with `--enable-native-access=ALL-UNNAMED`.
They replay the test fixtures of the repository, check the exception, call the library from 4 threads, and check that each function of the C header has a Java method or an entry in the list above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Not callable from Java: `rm_paraxial_waist_after_system_ratio`, `rm_paraxial_waist_after_system_i64`, `rm_paraxial_mode_matching_distances_ratio`, `rm_paraxial_mode_matching_distances_i64`, `rm_paraxial_cardinal_points_ratio`, `rm_paraxial_cardinal_points_i64`, `rm_paraxial_system_image_ratio`, `rm_paraxial_system_image_i64`, `rm_paraxial_matrix_from_cardinal_ratio`, `rm_paraxial_matrix_from_cardinal_i64`, `rm_paraxial_g_parameter_ratio`, `rm_paraxial_g_parameter_i64`, `rm_paraxial_cavity_waist_ratio`, `rm_paraxial_cavity_waist_i64`, `rm_paraxial_mirror_spot_radii_ratio`, `rm_paraxial_mirror_spot_radii_i64`, `rm_paraxial_gouy_phase_one_pass_ratio`, `rm_paraxial_gouy_phase_one_pass_i64`, `rm_paraxial_rayleigh_range_ratio`, `rm_paraxial_rayleigh_range_i64`, `rm_paraxial_beam_radius_ratio`, `rm_paraxial_beam_radius_i64`, `rm_paraxial_wavefront_curvature_ratio`, `rm_paraxial_wavefront_curvature_i64`, `rm_paraxial_gouy_phase_ratio`, `rm_paraxial_gouy_phase_i64`, `rm_paraxial_divergence_half_angle_ratio`, `rm_paraxial_divergence_half_angle_i64`, `rm_paraxial_waist_from_beam_ratio`, `rm_paraxial_waist_from_beam_i64`, `rm_paraxial_rayleigh_range_m2_ratio`, `rm_paraxial_rayleigh_range_m2_i64`, `rm_paraxial_divergence_half_angle_m2_ratio`, `rm_paraxial_divergence_half_angle_m2_i64`, `rm_paraxial_gouy_phase_hermite_gauss_ratio`, `rm_paraxial_gouy_phase_hermite_gauss_i64`, `rm_paraxial_gouy_phase_laguerre_gauss_ratio`, `rm_paraxial_gouy_phase_laguerre_gauss_i64`, `rm_paraxial_thick_lens_matrix_ratio`, `rm_paraxial_thick_lens_matrix_i64`, `rm_paraxial_thick_lens_focal_length_ratio`, `rm_paraxial_thick_lens_focal_length_i64`, `rm_paraxial_thin_lens_image_ratio`, `rm_paraxial_thin_lens_image_i64`, `rm_paraxial_abbe_number_ratio`, `rm_paraxial_abbe_number_i64`, `rm_paraxial_partial_dispersion_ratio`, `rm_paraxial_partial_dispersion_i64`, `rm_paraxial_axial_colour_ratio`, `rm_paraxial_axial_colour_i64`, `rm_paraxial_achromat_powers_ratio`, `rm_paraxial_achromat_powers_i64`, `rm_paraxial_secondary_spectrum_ratio`, `rm_paraxial_secondary_spectrum_i64`, `rm_paraxial_propagation_ratio`, `rm_paraxial_propagation_i64`, `rm_paraxial_thin_lens_ratio`, `rm_paraxial_thin_lens_i64`, `rm_paraxial_curved_mirror_ratio`, `rm_paraxial_curved_mirror_i64`, `rm_paraxial_curved_interface_ratio`, `rm_paraxial_curved_interface_i64`, `rm_paraxial_grin_medium_ratio`, `rm_paraxial_grin_medium_i64`, `rm_paraxial_real_refract_ratio`, `rm_paraxial_real_refract_i64`, `rm_paraxial_real_transfer_ratio`, `rm_paraxial_real_transfer_i64`, `rm_paraxial_hermite_gauss_amplitude_ratio`, `rm_paraxial_hermite_gauss_amplitude_i64`, `rm_paraxial_hermite_gauss_intensity_ratio`, `rm_paraxial_hermite_gauss_intensity_i64`, `rm_paraxial_laguerre_gauss_amplitude_ratio`, `rm_paraxial_laguerre_gauss_amplitude_i64`, `rm_paraxial_laguerre_gauss_intensity_ratio`, `rm_paraxial_laguerre_gauss_intensity_i64`, `rm_paraxial_surface_seidel_ratio`, `rm_paraxial_surface_seidel_i64`, `rm_paraxial_stop_shift_seidel_ratio`, `rm_paraxial_stop_shift_seidel_i64`, `rm_paraxial_thin_lens_seidel_ratio`, `rm_paraxial_thin_lens_seidel_i64`, `rm_paraxial_best_form_shape_ratio`, `rm_paraxial_best_form_shape_i64` — the forms of this language come with its own task.
