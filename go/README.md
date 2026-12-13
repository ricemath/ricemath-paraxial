# paraxial, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

This library does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `ThinLensImage` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a number or a clear error.


## Install

Use Go 1.24 or later. This module is available from a checkout.
It has no registry release as of 2026-12-13, so `go get` does not work yet.
The pure Go package uses only the standard library. It needs no C compiler or Rust build.

From a checkout of this repository:

```sh
cd go
go build ./...
go test ./...
```

To use it in a separate program, set up a local workspace.
Run these commands from the repository root:

```sh
mkdir -p /tmp/paraxial-example
cd /tmp/paraxial-example
go mod init example.com/beam
```

Return to the repository root, then run:

```sh
go work init ./go /tmp/paraxial-example
```

Save a quick-start program as `/tmp/paraxial-example/main.go`.
Run it from the repository root with `go run /tmp/paraxial-example`.
The workspace file is for your local build. Do not add it to your module.
Import the package with `import paraxial "ricemath.com/paraxial"`.

The pure Go package builds for Linux/arm64, macOS/arm64, Windows/amd64,
JavaScript/WebAssembly and Linux/s390x. Tests also run on Linux/amd64.
An optional C package needs cgo, a C compiler and the Rust static library.
See Technical notes for its limits.

## Quick start

This complete program sends a beam through a lens matrix.
The numbers use metres. A q parameter holds the beam position and Rayleigh range.
Its real part is position. Its positive imaginary part is the Rayleigh range.

```go
package main

import (
	"fmt"

	paraxial "ricemath.com/paraxial"
)

func main() {
	m := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
	q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
	if err != nil {
		panic(err)
	}
	fmt.Printf("transform_q: %.10g %.10g\n", q.Re, q.Im)
}
```

```text
transform_q: -0.09900990099 0.009900990099
```

This complete program shows how to test an error and read its details:

```go
package main

import (
	"errors"
	"fmt"
	"math"

	paraxial "ricemath.com/paraxial"
)

func main() {
	_, err := paraxial.Propagation(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, paraxial.ErrInvalidInput))
	var detail *paraxial.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
}
```

```text
invalid input: true
field: distance; reason: must be finite
error: invalid input distance: must be finite
```

## Functions

Use one length unit for the whole calculation. The examples use metres.
Light travels along increasing z. Curvature is 1/R; it is zero for a flat surface.
A positive refracting curvature has its centre after the surface. A concave cavity mirror has positive curvature.
Mirror matrices use an unfolded path: light continues along increasing z.
Paraxial results require small angles. They do not describe large-angle rays.
`RealRefract` and `RealTransfer` use the exact ray angle through its tangent.

The signatures below use `T Float`. Choose `float64`, `float32`, or a named type of either.
A unit of 1 in a table means dimensionless: the value has no unit.
The same inputs, units, errors and result fields apply to single precision (`float32`).
Replace numeric arguments with `float32` values to choose it.
Use an explicit type argument for an empty slice or the identity, such as `RayMatrixIdentity[float32]()`.

| Name | Use |
|---|---|
| [Propagation](#propagation) | Gives the matrix for light that travels through free space. |
| [ThinLens](#thinlens) | Gives the matrix for a thin lens. |
| [CurvedMirror](#curvedmirror) | Gives the matrix for a curved mirror, drawn as if the light goes straight on. |
| [CurvedInterface](#curvedinterface) | Gives the matrix for one curved surface between two materials. |
| [Compose](#compose) | Joins two matrices into one. |
| [GrinMedium](#grinmedium) | Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. |
| [MatrixPower](#matrixpower) | Repeats the same system many times. |
| [SystemMatrix](#systemmatrix) | Joins a list of parts into one matrix. |
| [TraceRay](#traceray) | Follows one ray through a system. |
| [RealRefract](#realrefract) | Bends one ray at a curved surface with the exact law of refraction. |
| [RealTransfer](#realtransfer) | Moves one ray straight through free space with no small-angle rule. |
| [Determinant](#determinant) | Gives a check number for a matrix. |
| [RayleighRange](#rayleighrange) | Tells you how far a laser beam stays narrow after its waist. |
| [BeamRadius](#beamradius) | Tells you how wide a laser beam is at a given distance from its waist. |
| [WavefrontCurvature](#wavefrontcurvature) | Tells you how much the wave front of a beam bends at a given distance from the waist. |
| [GouyPhase](#gouyphase) | Tells you the extra phase that a beam gets on its way through the waist. |
| [DivergenceHalfAngle](#divergencehalfangle) | Tells you how fast a laser beam spreads out far from its waist. |
| [WaistFromBeam](#waistfrombeam) | Finds the waist of a beam when you know its radius and wave front curvature at one place. |
| [RayleighRangeM2](#rayleighrangem2) | Works like `rayleigh_range` for a real laser beam that is not perfect. |
| [DivergenceHalfAngleM2](#divergencehalfanglem2) | Works like `divergence_half_angle` for a real laser beam that is not perfect. |
| [GouyPhaseHermiteGauss](#gouyphasehermitegauss) | Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. |
| [GouyPhaseLaguerreGauss](#gouyphaselaguerregauss) | Tells you the Gouy phase of a beam that has a pattern of bright rings. |
| [TransformQ](#transformq) | Tells you how a lens system changes a laser beam. |
| [WaistAfterSystem](#waistaftersystem) | Tells you where a beam focuses and how wide the new waist is after a lens system. |
| [ModeOverlap](#modeoverlap) | Tells you how well two beams fit each other. |
| [ModeMatchingDistances](#modematchingdistances) | Tells you where to put a lens so that one beam waist is turned into another. |
| [GParameter](#gparameter) | Gives the g number of one mirror of a cavity. |
| [CavityWaist](#cavitywaist) | Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. |
| [MirrorSpotRadii](#mirrorspotradii) | Tells you how wide the beam is on each mirror of a cavity. |
| [GouyPhaseOnePass](#gouyphaseonepass) | Tells you the extra phase of the beam on one trip from one mirror to the other. |
| [RoundTripStability](#roundtripstability) | Tells you if a cavity is stable when you know the matrix of one round trip. |
| [RoundTripQ](#roundtripq) | Finds the beam that repeats itself after one round trip. |
| [RoundTripGouy](#roundtripgouy) | Tells you the Gouy phase of one full round trip. |
| [ThickLensMatrix](#thicklensmatrix) | Gives the matrix for a lens that has a real thickness. |
| [ThickLensFocalLength](#thicklensfocallength) | Tells you the focal length of a lens that has a real thickness. |
| [ThinLensImage](#thinlensimage) | Tells you where a thin lens makes the image of an object and how much it enlarges it. |
| [AbbeNumber](#abbenumber) | Tells you how much the colour of the light changes the index of a glass. |
| [PartialDispersion](#partialdispersion) | Tells you how a glass changes the index between two chosen colours, compared with the whole spread. |
| [AxialColour](#axialcolour) | Tells you how far the focus of a single lens moves between colours. |
| [AchromatPowers](#achromatpowers) | Splits the power of a lens pair so that two colours focus at the same point. |
| [SecondarySpectrum](#secondaryspectrum) | Tells you the colour error that stays in a doublet after two colours are joined. |
| [NewCardinalPoints](#newcardinalpoints) | Finds the special points of a lens system: the focal points, the principal points and the nodal points. |
| [SystemImage](#systemimage) | Tells you where a whole system makes the image of an object. |
| [MatrixFromCardinal](#matrixfromcardinal) | Builds the matrix of a system from its power and principal points. |
| [SurfaceSeidel](#surfaceseidel) | Tells you how much one curved surface adds to each of the five main image errors. |
| [SystemSeidel](#systemseidel) | Tells you the five main image errors of a whole system of surfaces. |
| [StopShiftSeidel](#stopshiftseidel) | Tells you how the five image errors change when you move the aperture stop. |
| [ThinLensSeidel](#thinlensseidel) | Tells you the five main image errors of one thin lens. |
| [BestFormShape](#bestformshape) | Tells you the lens shape that gives the least spherical error. |
| [NewRayMatrix](#newraymatrix) | Makes a ray matrix from its four elements. |
| [RayMatrixIdentity](#raymatrixidentity) | Makes the matrix that leaves a ray unchanged. |
| [NewRay](#newray) | Makes a ray from its height and slope. |
| [NewComplex](#newcomplex) | Makes a complex number from its real and imaginary parts. |
| [NewWaist](#newwaist) | Makes a beam waist from its radius and position. |

Words used below:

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


- **Aperture stop:** the opening that limits the width of a ray bundle.
- **Spherical error:** rays near the edge focus at a different place from rays near the axis.
- **Coma:** an image error that makes a point look like a comet.
- **Astigmatism:** an image error with different focus positions in two directions.
- **Field curvature:** the best image lies on a curved surface instead of a plane.
- **Distortion:** the image scale changes across the field, so straight lines can bend.

### Propagation

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

**Call:** `func Propagation[T Float](distance T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | length of the gap, in your length unit. Any finite number. A negative number moves the ray backward. | Finite. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.Propagation(0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0.2 0 1
```

**Method:** The height grows by the slope times the distance, and the slope stays the same.

### ThinLens

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

**Call:** `func ThinLens[T Float](focalLength T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length, in your length unit. Any finite number except 0. A negative number is a diverging lens. | Finite; not 0. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ThinLens(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 -10 1
```

**Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### CurvedMirror

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

**Call:** `func CurvedMirror[T Float](curvature T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1/length | one divided by the mirror radius, in 1 per your length unit. Any finite number. 0 is a flat mirror. | Finite. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.CurvedMirror(2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 -4 1
```

**Method:** The slope changes by minus two times the curvature times the height.

### CurvedInterface

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

**Call:** `func CurvedInterface[T Float](curvature, indexBefore, indexAfter T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1/length | one divided by the radius, in 1 per your length unit. Any finite number. 0 is flat. | Finite. |
| `indexBefore` | `T` | 1 | refractive index in front of the surface, above 0. | Finite; > 0. |
| `indexAfter` | `T` | 1 | refractive index behind the surface, above 0. | Finite; > 0. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.CurvedInterface(10.0, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 -3.333333333 0.6666666667
```

**Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### Compose

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

**Call:** `func Compose[T Float](second, first RayMatrix[T]) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of the part that light meets second. | All fields finite. |
| `first` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of the part that light meets first. All elements are finite. | All fields finite. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.Compose(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0.2 -10 -1
```

**Method:** The two matrices are multiplied, with `second` on the left.

### GrinMedium

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

**Call:** `func GrinMedium[T Float](length, gradient T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the rod, in your length unit. Finite. | Finite. |
| `gradient` | `T` | 1/length | strength of the index change, in 1 per your length unit. Finite. | Finite; >= 0. |

A zero gradient gives free propagation. The length may be negative.

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GrinMedium(0.02, 5.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
0.9950041653 0.01996668333 -0.4991670832 0.9950041653
```

**Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### MatrixPower

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

**Call:** `func MatrixPower[T Float](m RayMatrix[T], n uint32) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of one pass, with finite elements. | All fields finite. |
| `n` | `uint32` | 1 | the number of passes, a whole number of 0 or more. | 0 to 4294967295. |

Zero passes gives the identity, but the input matrix must still be finite.

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.MatrixPower(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 -20 1
```

**Method:** Binary exponentiation repeats matrix multiplication by squaring.

### SystemMatrix

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

**Call:** `func SystemMatrix[T Float](elements []RayMatrix[T]) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `[]RayMatrix[T]` | A,D: 1; B: length; C: 1/length | a list of matrices in the order that the light meets them. Each element is finite. | All fields finite. |

An empty slice gives the identity. The first element is the first part that light meets.

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.SystemMatrix([]paraxial.RayMatrix[float64]{paraxial.RayMatrixIdentity[float64](), paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)})
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 -10 1
```

**Method:** The matrices are multiplied in order, with the first part on the right.

### TraceRay

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

**Call:** `func TraceRay[T Float](m RayMatrix[T], ray Ray[T]) (Ray[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the system matrix, with finite elements. | All fields finite. |
| `ray` | `Ray[T]` | Height: length; Slope: 1 | the start height, in your length unit, and the start slope, in radians. Both are finite. | Both fields finite. |

**Result:** `Ray[T]`. A ray with the new height and slope. `Height`: length above the axis. `Slope`: dimensionless dy/dz; for small angles, the angle in radians. Exact ray calls use the tangent of the angle.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.TraceRay(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Height, v.Slope)
```

```text
0.001 0
```

**Method:** The matrix is multiplied by the height and slope of the ray.

### RealRefract

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

**Call:** `func RealRefract[T Float](curvature, indexBefore, indexAfter T, ray Ray[T]) (Ray[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1/length | one divided by the radius, in 1 per your length unit. Finite. | Finite. |
| `indexBefore` | `T` | 1 | index before the surface, above 0. | Finite; > 0. |
| `indexAfter` | `T` | 1 | index after the surface, above 0. | Finite; > 0. |
| `ray` | `Ray[T]` | Height: length; Slope: 1 | the height and the tangent of the slope angle. Both are finite. | Both fields finite. |

**Result:** `Ray[T]`. A ray after the surface. `Height`: length above the axis. `Slope`: dimensionless dy/dz; for small angles, the angle in radians. Exact ray calls use the tangent of the angle.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The ray misses the near sphere branch, has total internal reflection, does not travel forward at entry or exit, or has a nonfinite result. Change the ray, curvature, indices or scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RealRefract(10.0, 1.0, 1.5, paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Height, v.Slope)
```

```text
0.001000033342 0.003332407324
```

**Method:** Snell's law is applied to the true angle of the ray with the surface.

### RealTransfer

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

**Call:** `func RealTransfer[T Float](distance T, ray Ray[T]) (Ray[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | length of the gap, in your length unit. Finite. | Finite. |
| `ray` | `Ray[T]` | Height: length; Slope: 1 | the height and the tangent of the slope angle. Both are finite. | Both fields finite. |

**Result:** `Ray[T]`. A ray at the end of the gap. `Height`: length above the axis. `Slope`: dimensionless dy/dz; for small angles, the angle in radians. Exact ray calls use the tangent of the angle.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RealTransfer(0.2, paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Height, v.Slope)
```

```text
0.003 0.01
```

**Method:** The height grows by the tangent of the slope times the distance.

### Determinant

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

**Call:** `func Determinant[T Float](m RayMatrix[T]) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | a matrix with finite elements. | All fields finite. |

**Result:** `T`, dimensionless. One number.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.Determinant(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1
```

**Method:** The product of the two diagonal elements minus the product of the other two.

### RayleighRange

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

**Call:** `func RayleighRange[T Float](waistRadius, wavelength, index T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index of the medium. Finite and above 0. | Finite; > 0. |

**Result:** `T`, length. The Rayleigh range, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RayleighRange(0.0005, 1064e-9, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.7381561686
```

**Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### BeamRadius

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

**Call:** `func BeamRadius[T Float](waistRadius, rayleighRange, z T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius at the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `rayleighRange` | `T` | length | the Rayleigh range, in the same unit. Finite and above 0. | Finite; > 0. |
| `z` | `T` | length | distance from the waist, in the same unit. Finite. Positive is after the waist. | Finite. |

**Result:** `T`, length. The beam radius at `z`, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.BeamRadius(0.0005, 0.738, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.0005180353436
```

**Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### WavefrontCurvature

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

**Call:** `func WavefrontCurvature[T Float](rayleighRange, z T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `T` | length | distance from the waist, in the same unit. Finite. | Finite. |

**Result:** `T`, 1/length. The curvature, in 1 per your length unit. It is 0 at the waist.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.WavefrontCurvature(0.738, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.3420885188
```

**Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### GouyPhase

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

**Call:** `func GouyPhase[T Float](rayleighRange, z T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `T` | length | distance from the waist, in the same unit. Finite. | Finite. |

**Result:** `T`, radians. The phase, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GouyPhase(0.738, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.2646461776
```

**Method:** The arc tangent of `z` divided by the Rayleigh range.

### DivergenceHalfAngle

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

**Call:** `func DivergenceHalfAngle[T Float](waistRadius, wavelength, index T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index. Finite and above 0. | Finite; > 0. |

**Result:** `T`, radians. The half angle, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.DivergenceHalfAngle(0.0005, 1064e-9, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.0006773634378
```

**Method:** The wavelength divided by pi, the index and the waist radius.

### WaistFromBeam

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

**Call:** `func WaistFromBeam[T Float](beamRadius, curvature, wavelength, index T) (Waist[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beamRadius` | `T` | length | radius at the measured place, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature` | `T` | 1/length | wave front curvature there, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index. Finite and above 0. | Finite; > 0. |

**Result:** `Waist[T]`. A waist: its radius and its distance from the measured place. `Radius`: length, the 1/e² intensity radius. `Position`: signed length from the reference plane to the waist; negative is before the plane.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.WaistFromBeam(0.0005, 0.2, 1064e-9, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Radius, v.Position)
```

```text
0.0004946387338 -0.1066504611
```

**Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### RayleighRangeM2

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `func RayleighRangeM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `m2` | `T` | 1 | the M squared value. Finite and at least 1. | Finite; >= 1. |

**Result:** `T`, length. The Rayleigh range, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RayleighRangeM2(0.0005, 1064e-9, 1.0, 1.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.6151301405
```

**Method:** The ideal Rayleigh range divided by `m2`.

### DivergenceHalfAngleM2

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

**Call:** `func DivergenceHalfAngleM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist, in your length unit. Finite and above 0. | Finite; > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Finite and above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index. Finite and above 0. | Finite; > 0. |
| `m2` | `T` | 1 | the M squared value. Finite and at least 1. | Finite; >= 1. |

**Result:** `T`, radians. The half angle, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.DivergenceHalfAngleM2(0.0005, 1064e-9, 1.0, 1.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.0008128361254
```

**Method:** The ideal half angle times `m2`.

### GouyPhaseHermiteGauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

**Call:** `func GouyPhaseHermiteGauss[T Float](rayleighRange, z T, m, n uint32) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `T` | length | distance from the waist, in the same unit. Finite. | Finite. |
| `m` | `uint32` | 1 | mode number across, a whole number of 0 or more. | 0 to 4294967295. |
| `n` | `uint32` | 1 | mode number up and down, a whole number of 0 or more. | 0 to 4294967295. |

**Result:** `T`, radians. The phase, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GouyPhaseHermiteGauss(0.738, 0.2, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.05858471
```

**Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### GouyPhaseLaguerreGauss

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

**Call:** `func GouyPhaseLaguerreGauss[T Float](rayleighRange, z T, p uint32, l int32) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range, in your length unit. Finite and above 0. | Finite; > 0. |
| `z` | `T` | length | distance from the waist, in the same unit. Finite. | Finite. |
| `p` | `uint32` | 1 | ring number, a whole number of 0 or more. | 0 to 4294967295. |
| `l` | `int32` | 1 | twist number, any whole number. | -2147483648 to 2147483647. |

**Result:** `T`, radians. The phase, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GouyPhaseLaguerreGauss(0.738, 0.2, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.323230888
```

**Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### TransformQ

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

**Call:** `func TransformQ[T Float](m RayMatrix[T], q Complex[T]) (Complex[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the system matrix. All elements are finite. | All fields finite. |
| `q` | `Complex[T]` | Re,Im: length | the q parameter of the beam before the system, a complex number with finite parts. The imaginary part must describe a real beam. | Both parts finite; Im > 0. |

The imaginary input part must be positive. A caller matrix can produce a nonphysical output q.

**Result:** `Complex[T]`. The q parameter after the system. `Re`, `Im`: real and imaginary parts, both in length units for q = z + i zR.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): C*q+D is zero, or a result is not finite. Change the matrix or beam, or use a less extreme scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.TransformQ(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), paraxial.NewComplex(0.0, 0.1))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Re, v.Im)
```

```text
-0.05 0.05
```

**Method:** The q law: the new q is (A q + B) divided by (C q + D).

### WaistAfterSystem

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

**Call:** `func WaistAfterSystem[T Float](m RayMatrix[T], waist Waist[T], wavelength, indexIn, indexOut T) (Waist[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the system matrix. All elements are finite. | All fields finite. |
| `waist` | `Waist[T]` | Radius,Position: length | the waist before the system: its radius and its position. | Both fields finite; Radius > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in your length unit. Finite and above 0. | Finite; > 0. |
| `indexIn` | `T` | 1 | index before the system, above 0. | Finite; > 0. |
| `indexOut` | `T` | 1 | index after the system, above 0. | Finite; > 0. |

**Result:** `Waist[T]`. The new waist: its radius and its position. `Radius`: length, the 1/e² intensity radius. `Position`: signed length from the reference plane to the waist; negative is before the plane.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): C*q+D is zero, the output q has no positive imaginary part, or a result is not finite. Use a physical system and beam, or a less extreme scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.WaistAfterSystem(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), paraxial.NewWaist(0.0005, 0.0), 1064e-9, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Radius, v.Position)
```

```text
6.712319334e-05 0.09819779077
```

**Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### ModeOverlap

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

**Call:** `func ModeOverlap[T Float](q1, q2 Complex[T]) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `Complex[T]` | Re,Im: length | the q parameter of the first beam. | Both parts finite; Im > 0. |
| `q2` | `Complex[T]` | Re,Im: length | the q parameter of the second beam. Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. | Both parts finite; Im > 0. |

The beams must share an axis, a wavelength, a medium and a length unit.

**Result:** `T`, dimensionless. A number from 0 to 1. A value of 1 means a perfect fit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ModeOverlap(paraxial.NewComplex(0.0, 0.1), paraxial.NewComplex(0.02, 0.12))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.9836065574
```

**Method:** The overlap integral of two Gaussian beams in closed form.

### ModeMatchingDistances

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

**Call:** `func ModeMatchingDistances[T Float](waistIn, waistOut, focalLength, wavelength, index T) (d1, d2 T, err error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistIn` | `T` | length | radius of the first waist, in your length unit. Above 0. | Finite; > 0. |
| `waistOut` | `T` | length | radius of the wanted waist, in the same unit. Above 0. | Finite; > 0. |
| `focalLength` | `T` | length | focal length of the lens, in the same unit. Above 0. | Finite; > 0. |
| `wavelength` | `T` | length | vacuum wavelength, in the same unit. Above 0. | Finite; > 0. |
| `index` | `T` | 1 | refractive index. Above 0. | Finite; > 0. |

The focal length must be at least pi × index × waistIn × waistOut / wavelength.

**Result:** `d1 T`: waist-to-lens distance, length. `d2 T`: lens-to-waist distance, length. Two distances: from the first waist to the lens, and from the lens to the new waist.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The focal length is below the matching threshold, or a result is not finite. Use a longer focal length or change the waist sizes and scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
x, y, err := paraxial.ModeMatchingDistances(0.0001, 0.0002, 0.1, 1064e-9, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", x, y)
```

```text
0.1403509697 0.2614038787
```

**Method:** The distances come from the condition that the lens must turn the first waist into the second.

### GParameter

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

**Call:** `func GParameter[T Float](length, curvature T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature` | `T` | 1/length | mirror curvature, in 1 per your length unit. Finite. | Finite. |

**Result:** `T`, dimensionless. The g number.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GParameter(0.2, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.6
```

**Method:** One minus the length times the curvature.

### CavityWaist

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

**Call:** `func CavityWaist[T Float](length, curvature1, curvature2, wavelength T) (Waist[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature1` | `T` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature2` | `T` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `T` | length | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite; > 0. |

Use 0 < g1*g2 < 1. The symmetric confocal limit g1 = g2 = 0 is also accepted. Position starts at mirror 1.

**Result:** `Waist[T]`. A waist: its radius and its distance from the first mirror. `Radius`: length, the 1/e² intensity radius. `Position`: signed length from the reference plane to the waist; negative is before the plane.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The cavity is unstable, or a result is not finite. Change the mirror curvatures or cavity length, or use a less extreme scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.CavityWaist(0.2, 2.0, 2.0, 1064e-9)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Radius, v.Position)
```

```text
0.0002602620675 0.1
```

**Method:** The waist comes from the g numbers of the two mirrors.

### MirrorSpotRadii

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

**Call:** `func MirrorSpotRadii[T Float](length, curvature1, curvature2, wavelength T) (x, y T, err error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature1` | `T` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature2` | `T` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |
| `wavelength` | `T` | length | wavelength in the cavity, in the same length unit. Finite and above 0. | Finite; > 0. |

Use 0 < g1*g2 < 1. The symmetric confocal limit g1 = g2 = 0 is also accepted.

**Result:** `x T`: radius on mirror 1, length. `y T`: radius on mirror 2, length. Two radii: on the first mirror and on the second mirror.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The cavity is unstable, or a result is not finite. Change the mirror curvatures or cavity length, or use a less extreme scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
x, y, err := paraxial.MirrorSpotRadii(0.2, 2.0, 2.0, 1064e-9)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", x, y)
```

```text
0.0002909818374 0.0002909818374
```

**Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### GouyPhaseOnePass

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

**Call:** `func GouyPhaseOnePass[T Float](length, curvature1, curvature2 T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors, in your length unit. Finite and above 0. | Finite; > 0. |
| `curvature1` | `T` | 1/length | curvature of the first mirror, in 1 per your length unit. Finite. | Finite. |
| `curvature2` | `T` | 1/length | curvature of the second mirror, in 1 per your length unit. Finite. | Finite. |

Use 0 < g1*g2 < 1. The symmetric confocal limit g1 = g2 = 0 is also accepted.

**Result:** `T`, radians. The phase, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The cavity is unstable, or a result is not finite. Change the mirror curvatures or cavity length, or use a less extreme scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.GouyPhaseOnePass(0.2, 2.0, 2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.927295218
```

**Method:** The arc cosine of the signed square root of the product of the two g numbers.

### RoundTripStability

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

**Call:** `func RoundTripStability[T Float](m RayMatrix[T]) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of one full round trip. All elements are finite. | All fields finite. Determinant must be 1 (caller checks). |

The caller must supply a determinant-one matrix. The function requires abs((A+D)/2) < 1 and B != 0.

**Result:** `T`, dimensionless. A number. The cavity is stable when its size is below 1.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): abs((A+D)/2) >= 1 or B = 0. Change the round-trip system to give a stable mode.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RoundTripStability(paraxial.NewRayMatrix(0.5, 0.1, -7.5, 0.5))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.5
```

**Method:** Half of the sum of A and D of the round trip matrix.

### RoundTripQ

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

**Call:** `func RoundTripQ[T Float](m RayMatrix[T]) (Complex[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of one full round trip. All elements are finite. | All fields finite. Determinant must be 1 (caller checks). |

The caller must supply a determinant-one matrix. A steady mode requires abs((A+D)/2) < 1 and B != 0.

**Result:** `Complex[T]`. The q parameter of the repeating beam, a complex number. `Re`, `Im`: real and imaginary parts, both in length units for q = z + i zR.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The round-trip system has no stable mode, or its q has no finite, representable positive imaginary part. Change the system or scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RoundTripQ(paraxial.NewRayMatrix(0.5, 0.1, -7.5, 0.5))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Re, v.Im)
```

```text
0 0.1154700538
```

**Method:** The q law is set equal to q, and the result is solved for q.

### RoundTripGouy

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

**Call:** `func RoundTripGouy[T Float](m RayMatrix[T]) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the matrix of one full round trip. All elements are finite. | All fields finite. Determinant must be 1 (caller checks). |

The caller must supply a determinant-one matrix. A steady mode requires abs((A+D)/2) < 1 and B != 0.

**Result:** `T`, radians. The phase, in radians.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): abs((A+D)/2) >= 1 or B = 0. Change the round-trip system to give a stable mode.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.RoundTripGouy(paraxial.NewRayMatrix(0.5, 0.1, -7.5, 0.5))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1.047197551
```

**Method:** The phase uses atan2 of sqrt(1-t²) and t, with t = (A+D)/2; negative B selects 2 pi minus that phase.

### ThickLensMatrix

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

**Call:** `func ThickLensMatrix[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` | 1/length | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature2` | `T` | 1/length | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `T` | length | thickness on the axis, in your length unit. Finite. | Finite; >= 0. |
| `lensIndex` | `T` | 1 | index of the glass, above 0. | Finite; > 0. |
| `mediumIndex` | `T` | 1 | index around the lens, above 0. | Finite; > 0. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ThickLensMatrix(10.0, -10.0, 0.005, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
0.9833333333 0.003333333333 -9.916666667 0.9833333333
```

**Method:** The matrices of the first face, the glass and the second face are multiplied.

### ThickLensFocalLength

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

**Call:** `func ThickLensFocalLength[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` | 1/length | curvature of the first face, in 1 per your length unit. Finite. | Finite. |
| `curvature2` | `T` | 1/length | curvature of the second face, in 1 per your length unit. Finite. | Finite. |
| `thickness` | `T` | length | thickness on the axis, in your length unit. Finite. | Finite; >= 0. |
| `lensIndex` | `T` | 1 | index of the glass, above 0. | Finite; > 0. |
| `mediumIndex` | `T` | 1 | index around the lens, above 0. | Finite; > 0. |

**Result:** `T`, length. The focal length, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): The lens has zero power, or the result is not finite. Use a lens with power or change the scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ThickLensFocalLength(10.0, -10.0, 0.005, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.1008403361
```

**Method:** The focal length is the medium index divided by the lens power, or minus one divided by matrix C.

### ThinLensImage

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

**Call:** `func ThinLensImage[T Float](focalLength, objectDistance T) (Image[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length, in your length unit. Finite and not 0. | Finite; not 0. |
| `objectDistance` | `T` | length | distance from the object to the lens, in the same unit. Finite. | Finite. |

A real object before the lens has positive objectDistance. Zero object distance gives zero image distance and unit magnification.

**Result:** `Image[T]`. An image: its distance behind the lens and its magnification. `Distance`: signed image length behind the lens or output plane; negative is virtual. `Magnification`: dimensionless image height divided by object height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): objectDistance equals focalLength, or a result is not finite. Move the object away from the focal plane or change the scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ThinLensImage(0.1, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Distance, v.Magnification)
```

```text
0.2 -1
```

**Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### AbbeNumber

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

**Call:** `func AbbeNumber[T Float](indexD, indexF, indexC T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexD` | `T` | 1 | index at the yellow d line. Finite and above 0. | Finite; > 0. |
| `indexF` | `T` | 1 | index at the blue F line. Finite and above 0. | Finite; > 0. |
| `indexC` | `T` | 1 | index at the red C line. Finite and above 0, and not equal to `indexF`. | Finite; > 0. |

indexF and indexC must differ. Either dispersion sign is accepted. These indices are caller inputs, not a glass catalogue.

The F line is blue, the C line is red, and the d line is yellow. Supply the indices for the named lines.

**Result:** `T`, dimensionless. The Abbe number. A high number means little colour spread.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.AbbeNumber(1.5, 1.505, 1.495)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
50
```

**Method:** The index at d minus 1, divided by the index at F minus the index at C.

### PartialDispersion

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

**Call:** `func PartialDispersion[T Float](indexShort, indexLong, indexF, indexC T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexShort` | `T` | 1 | index at the shorter wavelength. Finite and above 0. | Finite; > 0. |
| `indexLong` | `T` | 1 | index at the longer wavelength. Finite and above 0. | Finite; > 0. |
| `indexF` | `T` | 1 | index at the F line. Finite and above 0. | Finite; > 0. |
| `indexC` | `T` | 1 | index at the C line. Finite and above 0, and not equal to `indexF`. | Finite; > 0. |

indexF and indexC must differ. indexShort and indexLong may be equal. Either dispersion sign is accepted.

The F line is blue, the C line is red, and the d line is yellow. Supply the indices for the named lines.

**Result:** `T`, dimensionless. The partial dispersion, a number without a unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.PartialDispersion(1.51, 1.50, 1.505, 1.495)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
1
```

**Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### AxialColour

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

**Call:** `func AxialColour[T Float](focalLength, abbe T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length, in your length unit. Finite and not 0. | Finite; not 0. |
| `abbe` | `T` | 1 | Abbe number of the glass. Finite and not 0. | Finite; not 0. |

**Result:** `T`, length. The focus shift, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.AxialColour(0.1, 50.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.002
```

**Method:** The focal length divided by the Abbe number.

### AchromatPowers

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

**Call:** `func AchromatPowers[T Float](power, abbe1, abbe2 T) (p1, p2 T, err error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1/length | the wanted power of the pair, in 1 per your length unit. Finite and not 0. | Finite; not 0. |
| `abbe1` | `T` | 1 | Abbe number of the first glass. Finite and not 0. | Finite; not 0. |
| `abbe2` | `T` | 1 | Abbe number of the second glass. Finite, not 0 and not equal to `abbe1`. | Finite; not 0. |

abbe1 and abbe2 must differ. Either sign of power and of the Abbe numbers is accepted.

**Result:** `p1 T`: power of lens 1, 1/length. `p2 T`: power of lens 2, 1/length. Two powers: one for each lens.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
x, y, err := paraxial.AchromatPowers(10.0, 60.0, 30.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", x, y)
```

```text
20 -10
```

**Method:** The two powers add up to the total power, and their colour effects cancel.

### SecondarySpectrum

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

**Call:** `func SecondarySpectrum[T Float](focalLength, partial1, abbe1, partial2, abbe2 T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length of the pair, in your length unit. Finite and not 0. | Finite; not 0. |
| `partial1` | `T` | 1 | partial dispersion of the first glass. Finite. | Finite. |
| `abbe1` | `T` | 1 | Abbe number of the first glass. Finite and not 0. | Finite; not 0. |
| `partial2` | `T` | 1 | partial dispersion of the second glass. Finite. | Finite. |
| `abbe2` | `T` | 1 | Abbe number of the second glass. Finite, not 0 and not equal to `abbe1`. | Finite; not 0. |

abbe1 and abbe2 must differ. Either sign of the nonzero focal length and Abbe numbers is accepted.

**Result:** `T`, length. The focus shift that stays, in your length unit.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.SecondarySpectrum(0.1, 0.52, 60.0, 0.50, 30.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
6.666666667e-05
```

**Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### NewCardinalPoints

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

**Call:** `func NewCardinalPoints[T Float](m RayMatrix[T], indexIn, indexOut T) (CardinalPoints[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the system matrix. All elements are finite. | All fields finite. |
| `indexIn` | `T` | 1 | index in front of the system. Finite and above 0. | Finite; > 0. |
| `indexOut` | `T` | 1 | index behind the system. Finite and above 0. | Finite; > 0. |

**Result:** `CardinalPoints[T]`. The power and the places of the focal, principal and nodal points. `Power`: inverse length. `FrontFocalPoint`, `BackFocalPoint`: focal coordinates. `FrontPrincipalPoint`, `BackPrincipalPoint`: principal coordinates. `FrontNodalPoint`, `BackNodalPoint`: nodal coordinates. All coordinates use length units along the light path. Front coordinates start at the input plane. Back coordinates start at the output plane.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): C = 0 (an afocal system), or a point is not finite. Use a system with power or change the scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.NewCardinalPoints(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g %.10g %.10g\n", v.Power, v.FrontFocalPoint, v.BackFocalPoint, v.FrontPrincipalPoint, v.BackPrincipalPoint, v.FrontNodalPoint, v.BackNodalPoint)
```

```text
10 -0.1 0.1 -0 -0 -0 -0
```

**Method:** The points are read from the elements of the matrix and the two indices.

### SystemImage

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

**Call:** `func SystemImage[T Float](m RayMatrix[T], objectDistance T) (Image[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A,D: 1; B: length; C: 1/length | the system matrix between the input and output reference planes. All elements are finite. | All fields finite. |
| `objectDistance` | `T` | length | distance from the front of the system to the object, in your length unit. Finite. | Finite. |

The matrix joins the input and output reference planes. Positive objectDistance puts the object before the input plane.

**Result:** `Image[T]`. An image: its distance and its magnification. `Distance`: signed image length behind the lens or output plane; negative is virtual. `Magnification`: dimensionless image height divided by object height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): C*objectDistance+D is zero, or a result is not finite. Move the object or change the system or scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.SystemImage(paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0), 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g\n", v.Distance, v.Magnification)
```

```text
0.2 -1
```

**Method:** The image is where the ray height after the system is 0 for any start slope.

### MatrixFromCardinal

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

**Call:** `func MatrixFromCardinal[T Float](power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut T) (RayMatrix[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1/length | System power. Zero returns ErrNoValue. | Finite. |
| `frontPrincipalPoint` | `T` | length | place of the front principal point, in your length unit. Finite. | Finite. |
| `backPrincipalPoint` | `T` | length | place of the back principal point, in the same unit. Finite. | Finite. |
| `indexIn` | `T` | 1 | index in front. Finite and above 0. | Finite; > 0. |
| `indexOut` | `T` | 1 | index behind. Finite and above 0. | Finite; > 0. |

**Result:** `RayMatrix[T]`. A ray matrix. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): power is zero, or a matrix field is not finite. Use nonzero power or change the scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.MatrixFromCardinal(10.0, 0.0, 0.0, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 -0 -10 1
```

**Method:** The inverse cardinal-point formulas build the matrix from power, principal points and indices.

### SurfaceSeidel

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

**Call:** `func SurfaceSeidel[T Float](curvature, indexBefore, indexAfter T, marginal, chief Ray[T]) (SeidelSums[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1/length | curvature of the surface, in 1 per your length unit. Finite. | Finite. |
| `indexBefore` | `T` | 1 | index before the surface, above 0. | Finite; > 0. |
| `indexAfter` | `T` | 1 | index after the surface, above 0. | Finite; > 0. |
| `marginal` | `Ray[T]` | Height: length; Slope: 1 | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope. Finite. | Both fields finite. |
| `chief` | `Ray[T]` | Height: length; Slope: 1 | the chief ray (a ray through the centre of the opening), as height and slope. Finite. | Both fields finite. |

**Result:** `SeidelSums[T]`. The five Seidel sums for the surface. All fields use length units: `Spherical` is spherical error (S_I); `Coma` is coma (S_II); `Astigmatism` is astigmatism (S_III); `Petzval` is field curvature (S_IV); `Distortion` is distortion (S_V).

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.SurfaceSeidel(10.0, 1.0, 1.5, paraxial.NewRay(0.001, 0.01), paraxial.NewRay(0.0002, 0.02))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Spherical, v.Coma, v.Astigmatism, v.Petzval, v.Distortion)
```

```text
3.111111111e-09 3.422222222e-09 3.764444444e-09 1.08e-09 5.328888889e-09
```

**Method:** The third-order formulas of Seidel for a spherical surface.

### SystemSeidel

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

**Call:** `func SystemSeidel[T Float](curvatures, indices, gaps []T, marginal, chief Ray[T]) (SeidelSums[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | `[]T` | 1/length | a list with the curvature of each surface, in 1 per your length unit. Finite. | s finite values; s may be 0. |
| `indices` | `[]T` | 1 | Medium indices in travel order, including the medium before the first surface. | s + 1 finite values > 0; first is before surface 1. |
| `gaps` | `[]T` | length | a list with the distance from each surface to the next one, in your length unit. Finite. | max(s - 1, 0) finite values. |
| `marginal` | `Ray[T]` | Height: length; Slope: 1 | the marginal ray at the first surface. | Both fields finite. |
| `chief` | `Ray[T]` | Height: length; Slope: 1 | the chief ray at the first surface. | Both fields finite. |

indices includes the index before the first surface. An empty surface list needs one index and no gaps. A marginal ray starts at the axis point; a chief ray passes through the stop centre.

**Result:** `SeidelSums[T]`. The five Seidel sums for the whole system. All fields use length units: `Spherical` is spherical error (S_I); `Coma` is coma (S_II); `Astigmatism` is astigmatism (S_III); `Petzval` is field curvature (S_IV); `Distortion` is distortion (S_V).

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.SystemSeidel([]float64{10.0, -10.0}, []float64{1.0, 1.5, 1.0}, []float64{0.005}, paraxial.NewRay(0.001, 0.01), paraxial.NewRay(0.0002, 0.02))
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Spherical, v.Coma, v.Astigmatism, v.Petzval, v.Distortion)
```

```text
3.357375666e-09 3.060633779e-09 4.29536211e-09 2.16e-09 2.963590268e-09
```

**Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### StopShiftSeidel

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

**Call:** `func StopShiftSeidel[T Float](sums SeidelSums[T], e T) (SeidelSums[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `SeidelSums[T]` | length | the five Seidel sums for the first stop place. Finite. | All fields finite. |
| `e` | `T` | 1 | the stop shift, a number without a unit. Finite. | Finite. |

**Result:** `SeidelSums[T]`. The five Seidel sums for the new stop place. All fields use length units: `Spherical` is spherical error (S_I); `Coma` is coma (S_II); `Astigmatism` is astigmatism (S_III); `Petzval` is field curvature (S_IV); `Distortion` is distortion (S_V).

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): An input sum or an output sum is not finite. Supply finite sums and reduce the shift or scale.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.StopShiftSeidel(paraxial.SeidelSums[float64]{Spherical: 1e-6, Coma: 2e-7, Astigmatism: 3e-8, Petzval: 4e-8, Distortion: 5e-9}, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Spherical, v.Coma, v.Astigmatism, v.Petzval, v.Distortion)
```

```text
1e-06 4e-07 1.5e-07 4e-08 6.3e-08
```

**Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### ThinLensSeidel

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

**Call:** `func ThinLensSeidel[T Float](power, lensIndex, shape, position, height, lagrange T) (SeidelSums[T], error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1/length | power of the lens, in 1 per your length unit. Finite and not 0. | Finite; not 0. |
| `lensIndex` | `T` | 1 | index of the glass. Finite and above 1. | Finite; > 1. |
| `shape` | `T` | 1 | the shape factor of the lens. Finite. | Finite. |
| `position` | `T` | 1 | the object position factor. Finite. | Finite. |
| `height` | `T` | length | marginal ray height at the lens, in your length unit. Finite. | Finite. |
| `lagrange` | `T` | length | the Lagrange invariant of the system. Finite. | Finite. |

The lens is in air with the stop at the lens. shape = (c1+c2)/(c1-c2). position = (u+u′)/(u-u′). lagrange is the ray invariant, in length units.

**Result:** `SeidelSums[T]`. The five Seidel sums for the lens. All fields use length units: `Spherical` is spherical error (S_I); `Coma` is coma (S_II); `Astigmatism` is astigmatism (S_III); `Petzval` is field curvature (S_IV); `Distortion` is distortion (S_V).

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.ThinLensSeidel(10.0, 1.5, 0.0, -1.0, 0.001, 0.00002)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Spherical, v.Coma, v.Astigmatism, v.Petzval, v.Distortion)
```

```text
3.333333333e-09 -2.666666667e-09 4e-09 2.666666667e-09 0
```

**Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### BestFormShape

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

**Call:** `func BestFormShape[T Float](lensIndex, position T) (T, error)`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lensIndex` | `T` | 1 | index of the glass. Finite and above 1. | Finite; > 1. |
| `position` | `T` | 1 | the object position factor. Finite. | Finite. |

position = (u+u′)/(u-u′), a dimensionless object position factor.

**Result:** `T`, dimensionless. The shape factor of the best lens.

**Errors:** `ErrInvalidInput` (`*InvalidInputError`): an input violates the limits above. Correct the named input in `Name`; read `Reason` for the cause.

`ErrNoValue` (`*NoValueError`): A computed value is not finite. An intermediate value can be too large for T. Change the input scale or use float64.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v, err := paraxial.BestFormShape(1.5, -1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g\n", v)
```

```text
0.7142857143
```

**Method:** The shape that sets the spherical sum to its smallest value.

### NewRayMatrix

**In plain words:** Makes a ray matrix from its four elements. Use it when you already know the matrix of a system.

**Call:** `func NewRayMatrix[T Float](a, b, c, d T) RayMatrix[T]`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `T` | 1 | Height per height. | Unchecked; no limits enforced. |
| `b` | `T` | length | Height per slope. | Unchecked; no limits enforced. |
| `c` | `T` | 1/length | Slope per height. | Unchecked; no limits enforced. |
| `d` | `T` | 1 | Slope per slope. | Unchecked; no limits enforced. |

**Result:** `RayMatrix[T]`. A new value. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** None. The constructor copies the inputs without checks. A later computing function checks the fields.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v := paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0)
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0.2 0 1
```

**Method:** The constructor stores the given fields.

### RayMatrixIdentity

**In plain words:** Makes the matrix that leaves a ray unchanged. Use it as the start of a system.

**Call:** `func RayMatrixIdentity[T Float]() RayMatrix[T]`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| None | — | — | Choose T explicitly. | No inputs. |

**Result:** `RayMatrix[T]`. A new value. `A`, `D`: dimensionless height/height and slope/slope. `B`: length, height/slope. `C`: inverse length, slope/height.

**Errors:** None. The constructor copies the inputs without checks. A later computing function checks the fields.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v := paraxial.RayMatrixIdentity[float64]()
fmt.Printf("%.10g %.10g %.10g %.10g\n", v.A, v.B, v.C, v.D)
```

```text
1 0 0 1
```

**Method:** The identity matrix has A = D = 1 and B = C = 0.

### NewRay

**In plain words:** Makes a ray from its height and slope. Use it to give a starting ray to a trace function.

**Call:** `func NewRay[T Float](height, slope T) Ray[T]`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `height` | `T` | length | Height above the axis. | Unchecked; no limits enforced. |
| `slope` | `T` | 1 | Slope dy/dz in the medium. | Unchecked; no limits enforced. |

**Result:** `Ray[T]`. A new value. `Height`: length above the axis. `Slope`: dimensionless dy/dz; for small angles, the angle in radians. Exact ray calls use the tangent of the angle.

**Errors:** None. The constructor copies the inputs without checks. A later computing function checks the fields.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v := paraxial.NewRay(0.001, 0.01)
fmt.Printf("%.10g %.10g\n", v.Height, v.Slope)
```

```text
0.001 0.01
```

**Method:** The constructor stores the given fields.

### NewComplex

**In plain words:** Makes a complex number from its real and imaginary parts. Use it to give a beam q parameter.

**Call:** `func NewComplex[T Float](re, im T) Complex[T]`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | `T` | length | Real part of q. | Unchecked; no limits enforced. |
| `im` | `T` | length | Imaginary part of q. | Unchecked; no limits enforced. |

**Result:** `Complex[T]`. A new value. `Re`, `Im`: real and imaginary parts, both in length units for q = z + i zR.

**Errors:** None. The constructor copies the inputs without checks. A later computing function checks the fields.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v := paraxial.NewComplex(0.0, 0.1)
fmt.Printf("%.10g %.10g\n", v.Re, v.Im)
```

```text
0 0.1
```

**Method:** The constructor stores the given fields.

### NewWaist

**In plain words:** Makes a beam waist from its radius and position. Use it as the input to a beam calculation.

**Call:** `func NewWaist[T Float](radius, position T) Waist[T]`

T can be `float32` for single precision or `float64` for double precision.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `radius` | `T` | length | Waist radius. | Unchecked; no limits enforced. |
| `position` | `T` | length | Signed distance from the reference plane. | Unchecked; no limits enforced. |

**Result:** `Waist[T]`. A new value. `Radius`: length, the 1/e² intensity radius. `Position`: signed length from the reference plane to the waist; negative is before the plane.

**Errors:** None. The constructor copies the inputs without checks. A later computing function checks the fields.

**Example:** Run this inside `main` with imports `fmt` and `paraxial`.

```go
v := paraxial.NewWaist(0.0005, -0.1)
fmt.Printf("%.10g %.10g\n", v.Radius, v.Position)
```

```text
0.0005 -0.1
```

**Method:** The constructor stores the given fields.

## Errors

Read a computed result only when its error is nil.
`ErrInvalidInput` means an input is not finite or is outside its allowed range.
Use `errors.Is(err, paraxial.ErrInvalidInput)` to test it, including a wrapped error.
Use `errors.As(err, &detail)` with `var detail *paraxial.InvalidInputError` to read `Name` and `Reason`.
`Name` uses the core spelling, such as `focal_length`.
The text is `invalid input {name}: {reason}`.

`ErrNoValue` means no finite result is available for the valid inputs.
Use `errors.Is(err, paraxial.ErrNoValue)` to test it.
Use `errors.As` with `var detail *paraxial.NoValueError` to read `Reason`.
The text is `no value: {reason}`.
An image at infinity, an unstable cavity and arithmetic overflow can cause this error.
Change the physical inputs or the numeric scale as the function section says.

Checks follow argument order unless the function section states otherwise.
`StopShiftSeidel` checks its sums first and returns `ErrNoValue` for nonfinite sums.
Constructors and the identity return no error and do not check values.

## Number types

`Float` accepts `float32`, `float64` and named types of either.
Go infers T from typed arguments. Decimal constants usually select `float64`.
`float32` uses less space but keeps fewer digits.
Both types use the same generic function and result structs.
A result struct has fields of T. Read each field only after checking the error.
`Version` gives the package version string. The Go version follows the Rust crate version.
Version v0 makes no stability promise.
Future module tags have the form `go/vX.Y.Z`, such as `go/v0.1.1`.
There is no Go registry release today.

## Accuracy

Go results are compared with reference calculations made at 60 decimal digits
and with independent calculations in double precision.
Both `float32` and `float64` results must meet the error bound for each reference case.
The bound scales with input sensitivity, because a small input change can cause a large output change.
The largest measured Go errors are float64: 24.75 and float32: 14.14.
These numbers use units of machine precision times the input sensitivity scale.
Both maxima occur when a matrix is built from cardinal points.
They are below the bound for those cases. They are not relative errors in the result.
These measurements describe the tested cases, not every possible input.
Go uses its standard `math` functions. Rust uses `libm`.
Their last bits can differ; the results are not bit-identical.
For `float32`, Go computes transcendental operations in `float64` and then rounds to `float32`.

## Release notes

### Unreleased

- Plain-language descriptions and checked examples for each function.

### 0.1.1 (2026-12-12)

- The Go module builds from a checkout. It has no registry release.

See the [full changelog](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

The pure Go module ports all 49 computations from this repository's Rust crate.
Its value types also have unchecked constructors.
The full Rust-to-Go name table, checked source examples, validation details and
optional cgo build instructions are in [docs/go.md](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/go.md).
Package comments are in [doc.go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/doc.go).

Tests hold each result within the tolerance of its fixture row.
Cross-precision tests also compare `float32` with `float64`.
Products that feed a sum use `T(x*y) + z` to force rounding before addition.
This prevents a fused multiply-add (FMA) operation from changing that rounding.
No other Go module is required. No `go.sum` is needed.

For exact Rust results on C-covered computations, import `ricemath.com/paraxial/cgo`.
It needs build tag `ricemath_capi`, cgo and a C compiler.
From the repository root, run `cargo build --release -p ricemath-paraxial-capi`.
Then run `cd go` and `go test -tags ricemath_capi -race ./...`.
The optional package covers 25 computations in both precisions.
It also has `ErrorKind`, `ErrorKindName` and `Version` metadata helpers.
Its `SystemMatrix` accepts at most 64 matrices. The pure Go call has no such limit.
Each C call owns its error details, including concurrent calls.
With `CGO_ENABLED=0`, only the cgo package documentation builds.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
