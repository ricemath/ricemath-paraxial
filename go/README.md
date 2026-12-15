# paraxial

**Languages:** [Rust](https://github.com/ricemath/ricemath-paraxial/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-paraxial/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-paraxial/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-paraxial/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-paraxial/blob/main/docs/pages/under-construction.md#vb)

`paraxial` is the Go package of the library `ricemath-paraxial`. It does the maths of light that travels close to a straight line through lenses and mirrors.
It tells you where a lens makes an image.
It tells you how wide a laser beam is at a given distance.
It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.
People who design cameras, telescopes, lasers and lab set-ups use this kind of maths.
For example, you have a lens with a focal length of 0.1 metres and an object 0.2 metres in front of it.
The function `ThinLensImage` tells you where the image forms and how big it is.
Each function takes plain numbers and gives back a result and an error value.

The package covers ray transfer matrices, Gaussian beams, laser cavities, lenses, cardinal points, chromatic quantities and Seidel sums.
It is a port of the Rust crate `ricemath-paraxial` of the same repository.
It is pure Go. It uses the standard library only. It needs no cgo and no other module.

The batch functions are in the Rust library only.
Not in this language: rayleigh_range_batch, divergence_half_angle_batch, batch_kernel

## Install

Go has no release of this module today, so `go get` does not work yet. Build it from a checkout of the repository:

```sh
git clone https://github.com/ricemath/ricemath-paraxial.git
cd ricemath-paraxial/go
go build ./...
go test ./...
```

To use the package in your own program, put your program next to the checkout and join both with a Go workspace:

```sh
mkdir myapp
cd myapp
go mod init example.com/myapp
go work init . ../ricemath-paraxial/go
```

- **Go version:** Go 1.24 or later (the `go` line of `go.mod`).
- **Platforms:** the package builds and vets for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x. It needs no C compiler.
- **Import line:**

```go
import paraxial "ricemath.com/paraxial"
```

## Quick start

This program gets a result. It sends a beam with q parameter `i` through a lens of power 10 and prints the new q parameter.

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

This program shows an error. A gap of NaN (not a number) is not valid.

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

The package has 49 functions. Each function takes the type `T`, which is `float32` or `float64`. Each name in the table links to its section.

| Name | Use |
|---|---|
|  | In plain words |
|  | Words to know |
| [`Propagation`](#propagation), [`ThinLens`](#thinlens), [`CurvedMirror`](#curvedmirror), [`CurvedInterface`](#curvedinterface), [`Compose`](#compose), [`GrinMedium`](#grinmedium), [`MatrixPower`](#matrixpower), [`SystemMatrix`](#systemmatrix), [`TraceRay`](#traceray), [`RealRefract`](#realrefract), [`RealTransfer`](#realtransfer), [`Determinant`](#determinant) | Ray matrices |
| [`RayleighRange`](#rayleighrange), [`BeamRadius`](#beamradius), [`WavefrontCurvature`](#wavefrontcurvature), [`GouyPhase`](#gouyphase), [`DivergenceHalfAngle`](#divergencehalfangle), [`WaistFromBeam`](#waistfrombeam), [`RayleighRangeM2`](#rayleighrangem2), [`DivergenceHalfAngleM2`](#divergencehalfanglem2), [`GouyPhaseHermiteGauss`](#gouyphasehermitegauss), [`GouyPhaseLaguerreGauss`](#gouyphaselaguerregauss) | Gaussian beams |
| [`TransformQ`](#transformq), [`WaistAfterSystem`](#waistaftersystem), [`ModeOverlap`](#modeoverlap), [`ModeMatchingDistances`](#modematchingdistances) | Beams through systems |
| [`GParameter`](#gparameter), [`CavityWaist`](#cavitywaist), [`MirrorSpotRadii`](#mirrorspotradii), [`GouyPhaseOnePass`](#gouyphaseonepass), [`RoundTripStability`](#roundtripstability), [`RoundTripQ`](#roundtripq), [`RoundTripGouy`](#roundtripgouy) | Cavities |
| [`ThickLensMatrix`](#thicklensmatrix), [`ThickLensFocalLength`](#thicklensfocallength), [`ThinLensImage`](#thinlensimage), [`AbbeNumber`](#abbenumber), [`PartialDispersion`](#partialdispersion), [`AxialColour`](#axialcolour), [`AchromatPowers`](#achromatpowers), [`SecondarySpectrum`](#secondaryspectrum) | Lenses |
| [`NewCardinalPoints`](#newcardinalpoints), [`SystemImage`](#systemimage), [`MatrixFromCardinal`](#matrixfromcardinal) | Focal, principal and nodal points |
| [`SurfaceSeidel`](#surfaceseidel), [`SystemSeidel`](#systemseidel), [`StopShiftSeidel`](#stopshiftseidel), [`ThinLensSeidel`](#thinlensseidel), [`BestFormShape`](#bestformshape) | Seidel aberrations |

Words to know:

- **Paraxial:** describes light rays that stay close to the main line of the system and make only small angles with it.
- **Optical axis:** the straight line through the centre of the lenses and mirrors.
- **Ray:** one line of light. Here it has a height above the axis and a slope.
- **Ray matrix (ABCD matrix):** a table of four numbers that tells how an optical part changes the height and slope of a ray.
- **Curvature:** one divided by the radius of a curved surface. A flat surface has curvature 0.
- **Refractive index:** a number that tells how much a material slows light. Vacuum has index 1.
- **Waist:** the narrowest place of a beam.
- **Rayleigh range:** the distance from the waist over which the beam area doubles.
- **q parameter:** one complex number that holds both the position and the size of a beam.
- **Cavity:** a space between two mirrors that traps light.
- **Abbe number:** a number that tells how much the index of a glass changes with colour.
- **Seidel sums:** five numbers that tell how large the main image errors (aberrations) of an optical surface are.

Choose one length unit for wavelengths, distances, ray heights, beam radii, q components, cardinal coordinates and Seidel sums. Angles and Gouy phases are in radians.

### `Propagation`

**In plain words:** Gives the matrix for light that travels through free space. Use it for the gap between two parts of your system.

- **Call:** `func Propagation[T Float](distance T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | length of the gap | Any finite number. A negative number moves the ray backward. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when `distance` is NaN (not a number) or infinite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.Propagation(0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.5 0 1}
```

- **Method:** The height grows by the slope times the distance, and the slope stays the same.

### `ThinLens`

**In plain words:** Gives the matrix for a thin lens. Use it when the lens is so thin that its thickness does not matter.

- **Call:** `func ThinLens[T Float](focalLength T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length | Any finite number except 0. A negative number is a diverging lens. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when `focal_length` is 0, NaN or infinite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.ThinLens(0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -10 1}
```

- **Method:** The height stays the same and the slope changes by minus the height divided by the focal length.

### `CurvedMirror`

**In plain words:** Gives the matrix for a curved mirror, drawn as if the light goes straight on. Use it for one mirror in a system.

- **Call:** `func CurvedMirror[T Float](curvature T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1 / length | one divided by the mirror radius | Any finite number. 0 is a flat mirror. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when `curvature` is NaN or infinite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.CurvedMirror(2.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -4 1}
```

- **Method:** The slope changes by minus two times the curvature times the height.

### `CurvedInterface`

**In plain words:** Gives the matrix for one curved surface between two materials. Use it for one face of a lens.

- **Call:** `func CurvedInterface[T Float](curvature, indexBefore, indexAfter T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1 / length | one divided by the radius | Any finite number. 0 is flat. |
| `indexBefore` | `T` | none | refractive index in front of the surface | above 0. |
| `indexAfter` | `T` | none | refractive index behind the surface | above 0. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when `curvature` is not finite, or an index is not finite or is not above 0. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.CurvedInterface(10.0, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0 -3.33333 0.666667}
```

- **Method:** Snell's law for small angles gives a slope change from the curvature and the two indices.

### `Compose`

**In plain words:** Joins two matrices into one. Use it when you know two parts of a system and you want one matrix for both.

- **Call:** `func Compose[T Float](second, first RayMatrix[T]) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `second` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of the part that light meets second | none stated |
| `first` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of the part that light meets first | All elements are finite. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an element is not finite, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
second := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
first := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
m, err := paraxial.Compose(second, first)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.5 -10 -4}
```

- **Method:** The two matrices are multiplied, with `second` on the left.

### `GrinMedium`

**In plain words:** Gives the matrix for a glass whose index changes with the distance from the axis, such as a graded-index rod. Use it to follow light through such a rod.

- **Call:** `func GrinMedium[T Float](length, gradient T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | length of the rod | Finite. |
| `gradient` | `T` | 1 / length | strength of the index change | Finite. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an input is not finite, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.GrinMedium(0.1, 4.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.921061 0.0973546 -1.55767 0.921061}
```

- **Method:** The ray path in the rod is a sine wave, and the matrix holds sine and cosine terms of the gradient times the length.

### `MatrixPower`

**In plain words:** Repeats the same system many times. Use it when light goes through the same part again and again, for example in a ring.

- **Call:** `func MatrixPower[T Float](m RayMatrix[T], n uint32) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one pass, with finite elements | none stated |
| `n` | `uint32` | none | the number of passes, a whole number of 0 or more | none stated |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an element of `m` is not finite, or a product is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.5, 0.0, 1.0)
p, err := paraxial.MatrixPower(m, 3)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
```

```text
{1 1.5 0 1}
```

- **Method:** The matrix is multiplied by itself `n` times.

### `SystemMatrix`

**In plain words:** Joins a list of parts into one matrix. Use it for a whole system, such as a lens and a gap.

- **Call:** `func SystemMatrix[T Float](elements []RayMatrix[T]) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elements` | `[]RayMatrix[T]` | A, D: none; B: length; C: 1 / length | a list of matrices in the order that the light meets them | Each element is finite. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an element is not finite, or a product is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
elements := []paraxial.RayMatrix[float64]{
	paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0),
	paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0),
}
m, err := paraxial.SystemMatrix(elements)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{1 0.2 -10 -1}
```

- **Method:** The matrices are multiplied in order, with the first part on the right.

### `TraceRay`

**In plain words:** Follows one ray through a system. Use it to find the height and slope of a ray after the system.

- **Call:** `func TraceRay[T Float](m RayMatrix[T], ray Ray[T]) (Ray[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix, with finite elements | none stated |
| `ray` | `Ray[T]` | height: length; slope: radians | the start height, in your length unit, and the start slope, in radians | Both are finite. |

- **Result:** Type: `Ray[T]`, then an `error`. A ray with the new height and slope. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the slope in radians (the tangent of the angle for the real-ray functions).
- **Errors:** The function fails when the matrix or the ray is not finite, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, -10.0, -1.0)
r, err := paraxial.TraceRay(m, paraxial.NewRay(0.001, 0.01))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.003 -0.02}
```

- **Method:** The matrix is multiplied by the height and slope of the ray.

### `RealRefract`

**In plain words:** Bends one ray at a curved surface with the exact law of refraction. Use it when the ray is far from the axis and the small-angle result is not good enough.

- **Call:** `func RealRefract[T Float](curvature, indexBefore, indexAfter T, ray Ray[T]) (Ray[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1 / length | one divided by the radius | Finite. |
| `indexBefore` | `T` | none | index before the surface | above 0. |
| `indexAfter` | `T` | none | index after the surface | above 0. |
| `ray` | `Ray[T]` | height: length; slope: radians | the height and the tangent of the slope angle | Both are finite. |

- **Result:** Type: `Ray[T]`, then an `error`. A ray after the surface. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the slope in radians (the tangent of the angle for the real-ray functions).
- **Errors:** The function fails when an input is not finite, an index is not above 0, or the ray does not leave the surface (total internal reflection). In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
r, err := paraxial.RealRefract(2.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.0100007 -0.0066677}
```

- **Method:** Snell's law is applied to the true angle of the ray with the surface.

### `RealTransfer`

**In plain words:** Moves one ray straight through free space with no small-angle rule. Use it between two calls of `real_refract`.

- **Call:** `func RealTransfer[T Float](distance T, ray Ray[T]) (Ray[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distance` | `T` | length | length of the gap | Finite. |
| `ray` | `Ray[T]` | height: length; slope: radians | the height and the tangent of the slope angle | Both are finite. |

- **Result:** Type: `Ray[T]`, then an `error`. A ray at the end of the gap. The `Ray[T]` is a struct. `Height` is a length. `Slope` is the slope in radians (the tangent of the angle for the real-ray functions).
- **Errors:** The function fails when an input is not finite, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
r, err := paraxial.RealTransfer(0.1, paraxial.NewRay(0.01, 0.05))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
{0.015 0.05}
```

- **Method:** The height grows by the tangent of the slope times the distance.

### `Determinant`

**In plain words:** Gives a check number for a matrix. Use it to test that a matrix is right: it must equal the index before divided by the index after.

- **Call:** `func Determinant[T Float](m RayMatrix[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | a matrix with finite elements | none stated |

- **Result:** Type: `T`, then an `error`. One number. The type `T` is the float type of the call.
- **Errors:** The function fails when an element is not finite, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(2.0, 1.0, 1.0, 1.0)
d, err := paraxial.Determinant(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", d)
```

```text
1
```

- **Method:** The product of the two diagonal elements minus the product of the other two.

### `RayleighRange`

**In plain words:** Tells you how far a laser beam stays narrow after its waist. Use it to decide how long a focus lasts.

- **Call:** `func RayleighRange[T Float](waistRadius, wavelength, index T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` | none | refractive index of the medium | Finite and above 0. |

- **Result:** Type: `T`, then an `error`. The Rayleigh range, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is not above 0, or the result is too large for the number type. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
r, err := paraxial.RayleighRange(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
2.95262
```

- **Method:** Pi times the waist radius squared times the index, divided by the wavelength.

### `BeamRadius`

**In plain words:** Tells you how wide a laser beam is at a given distance from its waist. Use it to know if the beam fits through a hole.

- **Call:** `func BeamRadius[T Float](waistRadius, rayleighRange, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius at the waist | Finite and above 0. |
| `rayleighRange` | `T` | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` | length | distance from the waist | Finite. Positive is after the waist. |

- **Result:** Type: `T`, then an `error`. The beam radius at `z`, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when `waist_radius` or `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
w, err := paraxial.BeamRadius(0.001, 2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
0.00142625
```

- **Method:** The waist radius times the square root of one plus the square of `z` over the Rayleigh range.

### `WavefrontCurvature`

**In plain words:** Tells you how much the wave front of a beam bends at a given distance from the waist. Use it to match a beam to a mirror.

- **Call:** `func WavefrontCurvature[T Float](rayleighRange, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` | length | distance from the waist | Finite. |

- **Result:** Type: `T`, then an `error`. The curvature, in 1 per your length unit. It is 0 at the waist. The type `T` is the float type of the call.
- **Errors:** The function fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
c, err := paraxial.WavefrontCurvature(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
0.169468
```

- **Method:** `z` divided by the sum of `z` squared and the Rayleigh range squared.

### `GouyPhase`

**In plain words:** Tells you the extra phase that a beam gets on its way through the waist. Use it to find the resonance of a cavity.

- **Call:** `func GouyPhase[T Float](rayleighRange, z T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` | length | distance from the waist | Finite. |

- **Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when `rayleigh_range` is not finite or not above 0, or `z` is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
g, err := paraxial.GouyPhase(2.95, 3.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
0.793801
```

- **Method:** The arc tangent of `z` divided by the Rayleigh range.

### `DivergenceHalfAngle`

**In plain words:** Tells you how fast a laser beam spreads out far from its waist. Use it to find the size of a spot far away.

- **Call:** `func DivergenceHalfAngle[T Float](waistRadius, wavelength, index T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` | none | refractive index | Finite and above 0. |

- **Result:** Type: `T`, then an `error`. The half angle, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is not above 0. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
t, err := paraxial.DivergenceHalfAngle(0.001, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
```

```text
0.000338682
```

- **Method:** The wavelength divided by pi, the index and the waist radius.

### `WaistFromBeam`

**In plain words:** Finds the waist of a beam when you know its radius and wave front curvature at one place. Use it when you measure a beam and want to know where it focuses.

- **Call:** `func WaistFromBeam[T Float](beamRadius, curvature, wavelength, index T) (Waist[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `beamRadius` | `T` | length | radius at the measured place | Finite and above 0. |
| `curvature` | `T` | 1 / length | wave front curvature there | Finite. |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` | none | refractive index | Finite and above 0. |

- **Result:** Type: `Waist[T]`, then an `error`. A waist: its radius and its distance from the measured place. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the place of the waist on the axis, a length.
- **Errors:** The function fails when an input is not finite or is not above 0 where it must be, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
w, err := paraxial.WaistFromBeam(0.0012, 0.4, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{0.000608235 -1.85773}
```

- **Method:** The q parameter is built from the radius and the curvature, and the waist is read from it.

### `RayleighRangeM2`

**In plain words:** Works like `rayleigh_range` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `func RayleighRangeM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` | none | refractive index | Finite and above 0. |
| `m2` | `T` | none | the M squared value | Finite and at least 1. |

- **Result:** Type: `T`, then an `error`. The Rayleigh range, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is not above 0, or `m2` is below 1. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
r, err := paraxial.RayleighRangeM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", r)
```

```text
1.96842
```

- **Method:** The ideal Rayleigh range divided by `m2`.

### `DivergenceHalfAngleM2`

**In plain words:** Works like `divergence_half_angle` for a real laser beam that is not perfect. Use it when the maker of the laser gives an M squared value.

- **Call:** `func DivergenceHalfAngleM2[T Float](waistRadius, wavelength, index, m2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistRadius` | `T` | length | radius of the waist | Finite and above 0. |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `index` | `T` | none | refractive index | Finite and above 0. |
| `m2` | `T` | none | the M squared value | Finite and at least 1. |

- **Result:** Type: `T`, then an `error`. The half angle, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is not above 0, or `m2` is below 1. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
t, err := paraxial.DivergenceHalfAngleM2(0.001, 1.064e-6, 1.0, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", t)
```

```text
0.000508023
```

- **Method:** The ideal half angle times `m2`.

### `GouyPhaseHermiteGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright spots in a grid. Use it to find the resonance of such a mode in a cavity.

- **Call:** `func GouyPhaseHermiteGauss[T Float](rayleighRange, z T, m, n uint32) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` | length | distance from the waist | Finite. |
| `m` | `uint32` | none | mode number across, a whole number of 0 or more | none stated |
| `n` | `uint32` | none | mode number up and down, a whole number of 0 or more | none stated |

- **Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
g, err := paraxial.GouyPhaseHermiteGauss(2.95, 3.0, 1, 2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
3.17521
```

- **Method:** The Gouy phase of the basic beam times `m` plus `n` plus 1.

### `GouyPhaseLaguerreGauss`

**In plain words:** Tells you the Gouy phase of a beam that has a pattern of bright rings. Use it to find the resonance of such a mode in a cavity.

- **Call:** `func GouyPhaseLaguerreGauss[T Float](rayleighRange, z T, p uint32, l int32) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rayleighRange` | `T` | length | the Rayleigh range | Finite and above 0. |
| `z` | `T` | length | distance from the waist | Finite. |
| `p` | `uint32` | none | ring number, a whole number of 0 or more | none stated |
| `l` | `int32` | none | twist number, any whole number | none stated |

- **Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when `rayleigh_range` is not finite or not above 0, `z` is not finite, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
g, err := paraxial.GouyPhaseLaguerreGauss(2.95, 3.0, 1, -2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
3.96901
```

- **Method:** The Gouy phase of the basic beam times two times `p` plus the size of `l` plus 1.

### `TransformQ`

**In plain words:** Tells you how a lens system changes a laser beam. Use it to follow a beam through a set of lenses.

- **Call:** `func TransformQ[T Float](m RayMatrix[T], q Complex[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `q` | `Complex[T]` | length | the q parameter of the beam before the system, a complex number with finite parts | The imaginary part must describe a real beam. |

- **Result:** Type: `Complex[T]`, then an `error`. The q parameter after the system. The `Complex[T]` is a struct. `Re` and `Im` are the real and imaginary parts, both in length units.
- **Errors:** The function fails when an element of `m` or a part of `q` is not finite, or the result has no finite value. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, 0.0, 1.0)
q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
```

```text
{0.2 1}
```

- **Method:** The q law: the new q is (A q + B) divided by (C q + D).

### `WaistAfterSystem`

**In plain words:** Tells you where a beam focuses and how wide the new waist is after a lens system. Use it to place a sample at the focus.

- **Call:** `func WaistAfterSystem[T Float](m RayMatrix[T], waist Waist[T], wavelength, indexIn, indexOut T) (Waist[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `waist` | `Waist[T]` | length | the waist before the system: its radius and its position | none stated |
| `wavelength` | `T` | length | vacuum wavelength | Finite and above 0. |
| `indexIn` | `T` | none | index before the system | above 0. |
| `indexOut` | `T` | none | index after the system | above 0. |

- **Result:** Type: `Waist[T]`, then an `error`. The new waist: its radius and its position. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the place of the waist on the axis, a length.
- **Errors:** The function fails when an input is not finite or is not above 0 where it must be, or the result has no finite value. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.2, -5.0, 0.0)
w, err := paraxial.WaistAfterSystem(m, paraxial.NewWaist(0.001, 0.0), 1.064e-6, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{6.77363e-05 0.2}
```

- **Method:** The q law is applied to the beam at the waist, and the new waist is read from the result.

### `ModeOverlap`

**In plain words:** Tells you how well two beams fit each other. Use it to know how much light a fibre or a cavity takes from a beam.

- **Call:** `func ModeOverlap[T Float](q1, q2 Complex[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q1` | `Complex[T]` | length | the q parameter of the first beam | none stated |
| `q2` | `Complex[T]` | length | the q parameter of the second beam | Both must have finite parts and describe real beams, in the same medium, wavelength and length unit. |

- **Result:** Type: `T`, then an `error`. A number from 0 to 1. A value of 1 means a perfect fit. The type `T` is the float type of the call.
- **Errors:** The function fails when `q1` or `q2` is not valid, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
o, err := paraxial.ModeOverlap(paraxial.NewComplex(0.0, 0.3), paraxial.NewComplex(0.05, 0.4))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", o)
```

```text
0.974619
```

- **Method:** The overlap integral of two Gaussian beams in closed form.

### `ModeMatchingDistances`

**In plain words:** Tells you where to put a lens so that one beam waist is turned into another. Use it to feed a beam into a cavity or a fibre.

- **Call:** `func ModeMatchingDistances[T Float](waistIn, waistOut, focalLength, wavelength, index T) (d1, d2 T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `waistIn` | `T` | length | radius of the first waist | Above 0. |
| `waistOut` | `T` | length | radius of the wanted waist | Above 0. |
| `focalLength` | `T` | length | focal length of the lens | Above 0. |
| `wavelength` | `T` | length | vacuum wavelength | Above 0. |
| `index` | `T` | none | refractive index | Above 0. |

- **Result:** Type: 2 values of type `T`, then an `error`. Two distances: from the first waist to the lens, and from the lens to the new waist. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is not above 0, or the focal length is too short for this pair of waists. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
d1, d2, err := paraxial.ModeMatchingDistances(0.0005, 0.001, 2.0, 1.064e-6, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", d1, d2)
```

```text
2.67463 4.69852
```

- **Method:** The distances come from the condition that the lens must turn the first waist into the second.

### `GParameter`

**In plain words:** Gives the g number of one mirror of a cavity. Use it to check if a cavity is stable: the product of the two g numbers must be between 0 and 1.

- **Call:** `func GParameter[T Float](length, curvature T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors | Finite and above 0. |
| `curvature` | `T` | 1 / length | mirror curvature | Finite. |

- **Result:** Type: `T`, then an `error`. The g number. The type `T` is the float type of the call.
- **Errors:** The function fails when `length` is not finite or not above 0, or `curvature` is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
g, err := paraxial.GParameter(0.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
0.5
```

- **Method:** One minus the length times the curvature.

### `CavityWaist`

**In plain words:** Tells you the narrowest point of the beam in a two-mirror cavity and how wide it is. Use it to design a laser.

- **Call:** `func CavityWaist[T Float](length, curvature1, curvature2, wavelength T) (Waist[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` | 1 / length | curvature of the second mirror | Finite. |
| `wavelength` | `T` | length | wavelength in the cavity | Finite and above 0. |

- **Result:** Type: `Waist[T]`, then an `error`. A waist: its radius and its distance from the first mirror. The `Waist[T]` is a struct. `Radius` is the beam radius at the waist, a length. `Position` is the place of the waist on the axis, a length.
- **Errors:** The function fails when an input is not valid, or the cavity is not stable and has no steady beam. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
w, err := paraxial.CavityWaist(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", w)
```

```text
{0.000382954 0.25}
```

- **Method:** The waist comes from the g numbers of the two mirrors.

### `MirrorSpotRadii`

**In plain words:** Tells you how wide the beam is on each mirror of a cavity. Use it to know if the mirrors are big enough and what power they take.

- **Call:** `func MirrorSpotRadii[T Float](length, curvature1, curvature2, wavelength T) (x, y T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` | 1 / length | curvature of the second mirror | Finite. |
| `wavelength` | `T` | length | wavelength in the cavity | Finite and above 0. |

- **Result:** Type: 2 values of type `T`, then an `error`. Two radii: on the first mirror and on the second mirror. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not valid, or the cavity is not stable. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
x, y, err := paraxial.MirrorSpotRadii(0.5, 1.0, 1.0, 1.064e-6)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", x, y)
```

```text
0.000442197 0.000442197
```

- **Method:** The radii come from the g numbers of the two mirrors and the wavelength.

### `GouyPhaseOnePass`

**In plain words:** Tells you the extra phase of the beam on one trip from one mirror to the other. Use it to find the colours that the cavity holds.

- **Call:** `func GouyPhaseOnePass[T Float](length, curvature1, curvature2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `T` | length | distance between the mirrors | Finite and above 0. |
| `curvature1` | `T` | 1 / length | curvature of the first mirror | Finite. |
| `curvature2` | `T` | 1 / length | curvature of the second mirror | Finite. |

- **Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not valid, or the cavity is not stable. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
g, err := paraxial.GouyPhaseOnePass(0.5, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
1.0472
```

- **Method:** The arc cosine of the signed square root of the product of the two g numbers.

### `RoundTripStability`

**In plain words:** Tells you if a cavity is stable when you know the matrix of one round trip. Use it for a cavity with more than two mirrors or with lenses in it.

- **Call:** `func RoundTripStability[T Float](m RayMatrix[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | All elements are finite. |

- **Result:** Type: `T`, then an `error`. A number. The cavity is stable when its size is below 1. The type `T` is the float type of the call.
- **Errors:** The function fails when an element of `m` is not finite, or the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
s, err := paraxial.RoundTripStability(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
0.5
```

- **Method:** Half of the sum of A and D of the round trip matrix.

### `RoundTripQ`

**In plain words:** Finds the beam that repeats itself after one round trip. Use it to find the beam in a cavity with many parts.

- **Call:** `func RoundTripQ[T Float](m RayMatrix[T]) (Complex[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | All elements are finite. |

- **Result:** Type: `Complex[T]`, then an `error`. The q parameter of the repeating beam, a complex number. The `Complex[T]` is a struct. `Re` and `Im` are the real and imaginary parts, both in length units.
- **Errors:** The function fails when an element of `m` is not finite, or the cavity is not stable. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
q, err := paraxial.RoundTripQ(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", q)
```

```text
{0 1.1547}
```

- **Method:** The q law is set equal to q, and the result is solved for q.

### `RoundTripGouy`

**In plain words:** Tells you the Gouy phase of one full round trip. Use it to find the colours that a cavity with many parts holds.

- **Call:** `func RoundTripGouy[T Float](m RayMatrix[T]) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the matrix of one full round trip | All elements are finite. |

- **Result:** Type: `T`, then an `error`. The phase, in radians. The type `T` is the float type of the call.
- **Errors:** The function fails when an element of `m` is not finite, or the cavity is not stable. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(0.5, 1.0, -0.75, 0.5)
g, err := paraxial.RoundTripGouy(m)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", g)
```

```text
1.0472
```

- **Method:** The arc cosine of half of the sum of A and D.

### `ThickLensMatrix`

**In plain words:** Gives the matrix for a lens that has a real thickness. Use it when a thin lens is not accurate enough.

- **Call:** `func ThickLensMatrix[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` | 1 / length | curvature of the first face | Finite. |
| `curvature2` | `T` | 1 / length | curvature of the second face | Finite. |
| `thickness` | `T` | length | thickness on the axis | Finite. |
| `lensIndex` | `T` | none | index of the glass | above 0. |
| `mediumIndex` | `T` | none | index around the lens | above 0. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an input is not valid, or an element of the result is too large. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.ThickLensMatrix(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.966667 0.00666667 -9.83333 0.966667}
```

- **Method:** The matrices of the first face, the glass and the second face are multiplied.

### `ThickLensFocalLength`

**In plain words:** Tells you the focal length of a lens that has a real thickness. Use it to choose a lens.

- **Call:** `func ThickLensFocalLength[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature1` | `T` | 1 / length | curvature of the first face | Finite. |
| `curvature2` | `T` | 1 / length | curvature of the second face | Finite. |
| `thickness` | `T` | length | thickness on the axis | Finite. |
| `lensIndex` | `T` | none | index of the glass | above 0. |
| `mediumIndex` | `T` | none | index around the lens | above 0. |

- **Result:** Type: `T`, then an `error`. The focal length, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not valid, or the lens has no power (it is afocal) so the focal length is infinite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
f, err := paraxial.ThickLensFocalLength(10.0, -10.0, 0.01, 1.5, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", f)
```

```text
0.101695
```

- **Method:** The focal length is minus one divided by the C element of the thick lens matrix, times the medium index.

### `ThinLensImage`

**In plain words:** Tells you where a thin lens makes the image of an object and how much it enlarges it. Use it to place a camera sensor or a screen.

- **Call:** `func ThinLensImage[T Float](focalLength, objectDistance T) (Image[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length | Finite and not 0. |
| `objectDistance` | `T` | length | distance from the object to the lens | Finite. |

- **Result:** Type: `Image[T]`, then an `error`. An image: its distance behind the lens and its magnification. The `Image[T]` is a struct. `Distance` is the distance from the system to the image, a length. `Magnification` has no unit.
- **Errors:** The function fails when an input is not finite, `focal_length` is 0, or the object is in the focal plane so the image is at infinity. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
img, err := paraxial.ThinLensImage(0.1, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
```

```text
{0.2 -1}
```

- **Method:** The thin lens equation: one over the image distance equals one over the focal length minus one over the object distance.

### `AbbeNumber`

**In plain words:** Tells you how much the colour of the light changes the index of a glass. Use it to compare glasses.

- **Call:** `func AbbeNumber[T Float](indexD, indexF, indexC T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexD` | `T` | none | index at the yellow d line | Finite and above 0. |
| `indexF` | `T` | none | index at the blue F line | Finite and above 0. |
| `indexC` | `T` | none | index at the red C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** Type: `T`, then an `error`. The Abbe number. A high number means little colour spread. The type `T` is the float type of the call.
- **Errors:** The function fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
v, err := paraxial.AbbeNumber(1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", v)
```

```text
63.8025
```

- **Method:** The index at d minus 1, divided by the index at F minus the index at C.

### `PartialDispersion`

**In plain words:** Tells you how a glass changes the index between two chosen colours, compared with the whole spread. Use it to choose glasses that remove colour errors.

- **Call:** `func PartialDispersion[T Float](indexShort, indexLong, indexF, indexC T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `indexShort` | `T` | none | index at the shorter wavelength | Finite and above 0. |
| `indexLong` | `T` | none | index at the longer wavelength | Finite and above 0. |
| `indexF` | `T` | none | index at the F line | Finite and above 0. |
| `indexC` | `T` | none | index at the C line | Finite and above 0, and not equal to `index_f`. |

- **Result:** Type: `T`, then an `error`. The partial dispersion, a number without a unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an index is not valid, `index_f` equals `index_c`, or the result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
p, err := paraxial.PartialDispersion(1.5228, 1.5168, 1.5224, 1.5143)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", p)
```

```text
0.740741
```

- **Method:** The index difference of the two chosen colours divided by the index at F minus the index at C.

### `AxialColour`

**In plain words:** Tells you how far the focus of a single lens moves between colours. Use it to see how large the colour error is.

- **Call:** `func AxialColour[T Float](focalLength, abbe T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length | Finite and not 0. |
| `abbe` | `T` | none | Abbe number of the glass | Finite and not 0. |

- **Result:** Type: `T`, then an `error`. The focus shift, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is 0, or the result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
s, err := paraxial.AxialColour(0.1, 64.17)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
0.00155836
```

- **Method:** The focal length divided by the Abbe number.

### `AchromatPowers`

**In plain words:** Splits the power of a lens pair so that two colours focus at the same point. Use it to design a doublet.

- **Call:** `func AchromatPowers[T Float](power, abbe1, abbe2 T) (p1, p2 T, err error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1 / length | the wanted power of the pair | Finite and not 0. |
| `abbe1` | `T` | none | Abbe number of the first glass | Finite and not 0. |
| `abbe2` | `T` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** Type: 2 values of type `T`, then an `error`. Two powers: one for each lens. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite or is 0, the two Abbe numbers are equal, or a result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
p1, p2, err := paraxial.AchromatPowers(10.0, 64.17, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g %.6g\n", p1, p2)
```

```text
23.0827 -13.0827
```

- **Method:** The two powers add up to the total power, and their colour effects cancel.

### `SecondarySpectrum`

**In plain words:** Tells you the colour error that stays in a doublet after two colours are joined. Use it to judge a glass pair.

- **Call:** `func SecondarySpectrum[T Float](focalLength, partial1, abbe1, partial2, abbe2 T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `focalLength` | `T` | length | focal length of the pair | Finite and not 0. |
| `partial1` | `T` | none | partial dispersion of the first glass | Finite. |
| `abbe1` | `T` | none | Abbe number of the first glass | Finite and not 0. |
| `partial2` | `T` | none | partial dispersion of the second glass | Finite. |
| `abbe2` | `T` | none | Abbe number of the second glass | Finite, not 0 and not equal to `abbe_1`. |

- **Result:** Type: `T`, then an `error`. The focus shift that stays, in your length unit. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not valid, the two Abbe numbers are equal, or the result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
s, err := paraxial.SecondarySpectrum(0.1, 0.5349, 64.17, 0.5600, 36.37)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
-9.02878e-05
```

- **Method:** The focal length times the difference of the partial dispersions divided by the difference of the Abbe numbers.

### `NewCardinalPoints`

**In plain words:** Finds the special points of a lens system: the focal points, the principal points and the nodal points. Use it to treat a complex system like one thin lens.

- **Call:** `func NewCardinalPoints[T Float](m RayMatrix[T], indexIn, indexOut T) (CardinalPoints[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix | All elements are finite. |
| `indexIn` | `T` | none | index in front of the system | Finite and above 0. |
| `indexOut` | `T` | none | index behind the system | Finite and above 0. |

- **Result:** Type: `CardinalPoints[T]`, then an `error`. The power and the places of the focal, principal and nodal points. The `CardinalPoints[T]` is a struct. `Power` is the optical power, 1 per length. `FrontFocalPoint`, `BackFocalPoint`, `FrontPrincipalPoint`, `BackPrincipalPoint`, `FrontNodalPoint` and `BackNodalPoint` are places on the axis, each a length.
- **Errors:** The function fails when an input is not valid, or the system has no power (an afocal system has no finite points). In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
c, err := paraxial.NewCardinalPoints(m, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", c)
```

```text
{10 -0.09 0.1 0.01 -0 0.01 -0}
```

- **Method:** The points are read from the elements of the matrix and the two indices.

### `SystemImage`

**In plain words:** Tells you where a whole system makes the image of an object. Use it to find the sensor place for a lens with many parts.

- **Call:** `func SystemImage[T Float](m RayMatrix[T], objectDistance T) (Image[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `RayMatrix[T]` | A, D: none; B: length; C: 1 / length | the system matrix, from the object plane to the image plane | All elements are finite. |
| `objectDistance` | `T` | length | distance from the front of the system to the object | Finite. |

- **Result:** Type: `Image[T]`, then an `error`. An image: its distance and its magnification. The `Image[T]` is a struct. `Distance` is the distance from the system to the image, a length. `Magnification` has no unit.
- **Errors:** The function fails when an input is not finite, or the image is at infinity. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m := paraxial.NewRayMatrix(1.0, 0.01, -10.0, 0.9)
img, err := paraxial.SystemImage(m, 0.2)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", img)
```

```text
{0.190909 -0.909091}
```

- **Method:** The image is where the ray height after the system is 0 for any start slope.

### `MatrixFromCardinal`

**In plain words:** Builds the matrix of a system from its power and principal points. Use it when you know these values and you need a matrix.

- **Call:** `func MatrixFromCardinal[T Float](power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut T) (RayMatrix[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1 / length | the power of the system | Finite and not 0. |
| `frontPrincipalPoint` | `T` | length | place of the front principal point | Finite. |
| `backPrincipalPoint` | `T` | length | place of the back principal point | Finite. |
| `indexIn` | `T` | none | index in front | Finite and above 0. |
| `indexOut` | `T` | none | index behind | Finite and above 0. |

- **Result:** Type: `RayMatrix[T]`, then an `error`. A ray matrix. The `RayMatrix[T]` is a struct. `A` and `D` have no unit. `B` is a length. `C` is 1 per length.
- **Errors:** The function fails when an input is not valid, the power is 0, or a result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
m, err := paraxial.MatrixFromCardinal(10.0, 0.003, -0.003, 1.0, 1.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", m)
```

```text
{0.97 0.00591 -10 0.97}
```

- **Method:** This is the reverse of `cardinal_points`: the matrix is built from the power, the two principal points and the indices.

### `SurfaceSeidel`

**In plain words:** Tells you how much one curved surface adds to each of the five main image errors. Use it to find which surface of a lens causes an error.

- **Call:** `func SurfaceSeidel[T Float](curvature, indexBefore, indexAfter T, marginal, chief Ray[T]) (SeidelSums[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvature` | `T` | 1 / length | curvature of the surface | Finite. |
| `indexBefore` | `T` | none | index before the surface | above 0. |
| `indexAfter` | `T` | none | index after the surface | above 0. |
| `marginal` | `Ray[T]` | height: length; slope: radians | the marginal ray (a ray from the axis point at the edge of the opening), as height and slope | Finite. |
| `chief` | `Ray[T]` | height: length; slope: radians | the chief ray (a ray through the centre of the opening), as height and slope | Finite. |

- **Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the surface. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.
- **Errors:** The function fails when an input is not finite, an index is not above 0, or a sum is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
s, err := paraxial.SurfaceSeidel(10.0, 1.0, 1.5, paraxial.NewRay(0.01, 0.0), paraxial.NewRay(0.0, 0.1))
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{2.22222e-06 2.22222e-06 2.22222e-06 3.33333e-06 5.55556e-06}
```

- **Method:** The third-order formulas of Seidel for a spherical surface.

### `SystemSeidel`

**In plain words:** Tells you the five main image errors of a whole system of surfaces. Use it to judge a lens design.

- **Call:** `func SystemSeidel[T Float](curvatures, indices, gaps []T, marginal, chief Ray[T]) (SeidelSums[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `curvatures` | `[]T` | 1 / length | a list with the curvature of each surface | Finite. |
| `indices` | `[]T` | none | a list with the index before the first surface and the index after each surface. It has one more element than `curvatures` | Above 0. |
| `gaps` | `[]T` | length | a list with the distance from each surface to the next one. It has one element fewer than `curvatures` | Finite. |
| `marginal` | `Ray[T]` | height: length; slope: radians | the marginal ray at the first surface | none stated |
| `chief` | `Ray[T]` | height: length; slope: radians | the chief ray at the first surface | none stated |

- **Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the whole system. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.
- **Errors:** The function fails when the lists have lengths that do not fit, an input is not valid, or a sum is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
marginal := paraxial.NewRay(0.01, 0.0)
chief := paraxial.NewRay(0.0, 0.1)
s, err := paraxial.SystemSeidel([]float64{10.0, -5.0}, []float64{1.0, 1.5, 1.0}, []float64{0.01}, marginal, chief)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{9.7573e-06 -3.62131e-06 6.75394e-06 5e-06 7.48644e-07}
```

- **Method:** The rays are traced surface by surface, and the sums of all surfaces are added.

### `StopShiftSeidel`

**In plain words:** Tells you how the five image errors change when you move the aperture stop. Use it to find a better place for the stop.

- **Call:** `func StopShiftSeidel[T Float](sums SeidelSums[T], e T) (SeidelSums[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sums` | `SeidelSums[T]` | length | the five Seidel sums for the first stop place | Finite. |
| `e` | `T` | none | the stop shift, a number without a unit | Finite. |

- **Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the new stop place. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.
- **Errors:** The function fails when an input is not finite, or a result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
sums := paraxial.SeidelSums[float64]{Spherical: 0.1, Coma: 0.02, Astigmatism: 0.01, Petzval: 0.005, Distortion: 0.0}
s, err := paraxial.StopShiftSeidel(sums, 0.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{0.1 0.07 0.055 0.005 0.045}
```

- **Method:** The chief ray is changed by `e` times the marginal ray, and the sums follow from the Seidel shift formulas.

### `ThinLensSeidel`

**In plain words:** Tells you the five main image errors of one thin lens. Use it to choose the shape of a simple lens.

- **Call:** `func ThinLensSeidel[T Float](power, lensIndex, shape, position, height, lagrange T) (SeidelSums[T], error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `power` | `T` | 1 / length | power of the lens | Finite and not 0. |
| `lensIndex` | `T` | none | index of the glass | Finite and above 1. |
| `shape` | `T` | none | the shape factor of the lens | Finite. |
| `position` | `T` | none | the object position factor | Finite. |
| `height` | `T` | length | marginal ray height at the lens | Finite. |
| `lagrange` | `T` | none | the Lagrange invariant of the system | Finite. |

- **Result:** Type: `SeidelSums[T]`, then an `error`. The five Seidel sums for the lens. The `SeidelSums[T]` is a struct. `Spherical`, `Coma`, `Astigmatism`, `Petzval` and `Distortion` are the five Seidel sums, each a length.
- **Errors:** The function fails when an input is not valid, or a sum is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
s, err := paraxial.ThinLensSeidel(10.0, 1.5, 0.0, 0.0, 0.01, 0.001)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", s)
```

```text
{2.25e-05 0 1e-05 6.66667e-06 0}
```

- **Method:** The thin lens formulas for the Seidel sums use the power, the index, the shape and the position.

### `BestFormShape`

**In plain words:** Tells you the lens shape that gives the least spherical error. Use it to choose the curves of a simple lens.

- **Call:** `func BestFormShape[T Float](lensIndex, position T) (T, error)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lensIndex` | `T` | none | index of the glass | Finite and above 1. |
| `position` | `T` | none | the object position factor | Finite. |

- **Result:** Type: `T`, then an `error`. The shape factor of the best lens. The type `T` is the float type of the call.
- **Errors:** The function fails when an input is not finite, `lens_index` is not above 1, or the result is not finite. In that case it returns `ErrInvalidInput`, as `*paraxial.InvalidInputError`. Its `Name` field holds the name of the input. Correct that input. If all inputs are valid but the result is not a finite number, the function returns `ErrNoValue`, as `*paraxial.NoValueError`. Then use inputs that give a finite result.
- **Example:**

```go
x, err := paraxial.BestFormShape(1.5, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6g\n", x)
```

```text
-0
```

- **Method:** The shape that sets the spherical sum to its smallest value.

## Errors

A computing function returns its result and an error. The error is nil when the call worked. Read the result only when the error is nil.

- `ErrInvalidInput` is the error for an input that is not finite or is out of its range. The concrete type is `*paraxial.InvalidInputError`. Its fields are `Name` (the input name, in the spelling of the Rust crate, for example `focal_length`) and `Reason`. The function checks the inputs in argument order and reports the first fault.
- `ErrNoValue` is the error for valid inputs that have no finite result. The concrete type is `*paraxial.NoValueError`. Its field is `Reason`.

Test an error with `errors.Is`, also through wrapped errors:

```go
if errors.Is(err, paraxial.ErrInvalidInput) {
	// an input is wrong
}
```

Read the details with `errors.As`:

```go
var detail *paraxial.InvalidInputError
if errors.As(err, &detail) {
	fmt.Println(detail.Name, detail.Reason)
}
```

The error text is `invalid input {name}: {reason}` or `no value: {reason}`.

## Number types

- `Float` is the set of supported types: `float32`, `float64` and named types of them. Each function takes a type argument `T`. Go infers it from the arguments. Name it when Go cannot infer it, for example `paraxial.RayMatrixIdentity[float32]()`.
- Plain numbers such as `0.5` are `float64`. Write `float32(0.5)` or use typed variables to work in single precision. The functions give the same results in the same steps for `float32`, but each result is a `float32`.
- Go computes `float32` transcendental operations (for example `sin` and `exp`) in `float64` and rounds the result back to `float32`.
- Whole-number inputs have the types `uint32` (for `n`, `m`, `p`) and `int32` (for `l`).
- The value types are `RayMatrix[T]` (fields `A`, `B`, `C`, `D`), `Ray[T]` (`Height`, `Slope`), `Complex[T]` (`Re`, `Im`), `Waist[T]` (`Radius`, `Position`), `Image[T]` (`Distance`, `Magnification`), `CardinalPoints[T]` and `SeidelSums[T]`. Their fields are exported.
- Make values with `NewRayMatrix`, `RayMatrixIdentity`, `NewRay`, `NewComplex` and `NewWaist`. They do no checks and give no error.
- Units: choose one length unit. Curvature, gradient and optical power are 1 per length. Indices, magnification, overlap, Abbe numbers, partial dispersions and the shape and position factors have no unit. In a ray matrix, `A` and `D` have no unit, `B` is a length and `C` is 1 per length.
- `Version` is the version string of the Rust crate.

## Accuracy

The Go functions follow the steps of the Rust code. The `math` functions of Go are not the `libm` functions of Rust, so results can differ in the last bits. They are not bit-identical.

The Go tests compare every result with a reference value that mpmath (60 digits) calculated, for 1,136 `float64` rows and 1,120 `float32` rows of value tests, and they check every error row. Each result must be inside the bound of its row: |y − o| ≤ 16 eps scale, where y is the result and o is the reference value. The value eps is 2⁻⁵² for `float64` and 2⁻²³ for `float32`. The scale includes the sensitivity to the inputs.

The largest error that the validation report of the Rust core shows is 0.927 of the bound for `float64` and 0.770 for `float32`. The Go tests do not record a separate largest value. They only check that each result is inside its bound. This is not a promise of one relative error for all inputs.

## Release notes

The newest release is first. Go has no release today. The entries show what a Go user can see.

- **0.1.1 (2026-12-12), repository:** the Go package is in the repository. It has ray transfer matrices, ray tracing and system matrices. It has Gaussian beam functions, the q law and mode matching. It has two-mirror cavity functions, thick and thin lens, cardinal point and imaging functions, chromatic functions and Seidel sums. The errors work with `errors.Is` and `errors.As`. Build it from a checkout, as the Install section shows.
- **0.1.0 (2026-12-08), Rust crate:** the first release of the crate on crates.io, with 25 functions in `f32` and `f64`. The Go package has these 25 functions and 24 more.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-paraxial/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-paraxial/issues).

## Technical notes

This part is for people who maintain the package.

### Layout and checks

- Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise.
- Products that feed a sum use `T(x*y) + z`. The explicit conversion rounds the product. It stops a processor from fusing the addition into one multiply-add (FMA). This keeps the rounding of the reference values.
- The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, and the pairs in `tests/data/`. The pairs are `grin_power`, `real_ray`, `m2_beam`, `mode_matching`, `round_trip`, `chromatic`, `system_image`, `system_seidel` and `thin_lens_seidel`, each as `.tsv` and `_f32.tsv`. They check the bounds, independent values, errors and properties in both precisions. The reference files come from `tools/oracle/`.
- `tools/gate.sh` runs the Go steps from `go/`: `go build ./...`, `go vet ./...`, `gofumpt -l .`, `goimports -l .`, `staticcheck ./...`, `golangci-lint run ./...`, `go test -race -count=1 ./...` and a one-iteration benchmark run. It also builds for linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x with `CGO_ENABLED=0`, and runs `go vet` for linux/s390x. Without a C compiler it runs the tests with `CGO_ENABLED=0`. It forbids `require` lines and `go.sum`.
- `docs/go.md` has the table of Rust names and Go names. `go/example_test.go` and `go/docs_test.go` check the examples of this page and of `docs/go.md`. `TestDocsGoPageExamples` runs each `go` block of the Functions section and of the Quick start, and compares its output with the `text` block after it.
- Run `go test -race -run 'Example|Docs' -v ./...` in `go/` to check only the examples and the documents.

### The cgo package

Import `ricemath.com/paraxial/cgo` as `paraxialcgo` to get the Rust results through the C library. It needs cgo and a C compiler. Build the static library first, from the repository root:

```sh
cargo build --release -p ricemath-paraxial-capi
cd go
go test -race ./cgo
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

- The link uses `target/release/libricemath_paraxial_capi.a`, `dl`, `pthread` and `m`. The measured host is Linux/amd64.
- The package wraps all 25 C computations. Unsuffixed functions use `float64`. The `F32` functions use `float32`. The helpers are `ErrorKind`, `ErrorKindName` and `Version`. The package doc lists the 24 computations that have no C entry point.
- Each call owns its error detail record, also for concurrent calls. Invalid inputs give `*paraxial.InvalidInputError`. Missing values give `*paraxial.NoValueError`. A failure at the C boundary names its C status. `SystemMatrix` takes at most 64 elements and reports `elements_len` for a longer slice. The pure Go function has no such limit.
- One run on `Intel(R) Xeon(R) CPU @ 2.80GHz` (one iteration, cold-call costs included): `BenchmarkSurfaceSeidelGo` 7912 ns/op, `BenchmarkSurfaceSeidelCgo` 12448 ns/op, `BenchmarkTransformQGo` 1847 ns/op, `BenchmarkTransformQCgo` 4659 ns/op.
- Both packages agree with the Rust results inside the bound. In that run, 1098 of 1136 `float64` rows and 1112 of 1120 `float32` rows have equal bits.
- Use the pure Go package by default: it has all 49 computations, simple cross builds and no native build. Use cgo when you need the exact Rust results of a C-covered computation. With `CGO_ENABLED=0` only the documentation of the cgo package builds.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-paraxial/blob/main/LICENSE-APACHE), at your option.


