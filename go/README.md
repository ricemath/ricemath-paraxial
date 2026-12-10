# paraxial

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/paraxial.svg)](https://pkg.go.dev/ricemath.com/paraxial)

Paraxial optics for Go: ray transfer matrices, Gaussian beams, laser cavities, lenses, cardinal points, chromatic quantities and Seidel sums. This module is a port of the Rust crate `ricemath-paraxial` of the same repository.

## Install

```sh
go get ricemath.com/paraxial@latest
```

Use Go 1.24 or later. The module needs no cgo and no other module.

## Example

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

## Functions

| Name | Use |
|---|---|
| `Float` | The supported floating-point types |
| `RayMatrix`, `NewRayMatrix`, `RayMatrixIdentity` | The 2x2 ray transfer matrix |
| `Ray`, `NewRay` | A ray with height and slope |
| `Complex`, `NewComplex` | A complex number, for example the beam q parameter |
| `Waist`, `NewWaist` | A beam waist with radius and position |
| `Image` | An image distance and magnification |
| `CardinalPoints`, `NewCardinalPoints` | Power, focal, principal and nodal points |
| `SeidelSums` | The five Seidel sums |
| `Propagation`, `ThinLens`, `CurvedMirror`, `CurvedInterface`, `GrinMedium` | Matrices of single elements |
| `Compose`, `MatrixPower`, `SystemMatrix`, `Determinant` | Matrices of systems |
| `TraceRay`, `RealRefract`, `RealTransfer` | Ray tracing |
| `RayleighRange`, `BeamRadius`, `WavefrontCurvature`, `GouyPhase`, `DivergenceHalfAngle`, `WaistFromBeam` | Gaussian beam values |
| `RayleighRangeM2`, `DivergenceHalfAngleM2`, `GouyPhaseHermiteGauss`, `GouyPhaseLaguerreGauss` | Beams with M² and higher modes |
| `TransformQ`, `WaistAfterSystem`, `ModeOverlap`, `ModeMatchingDistances` | The q law and mode matching |
| `GParameter`, `CavityWaist`, `MirrorSpotRadii`, `GouyPhaseOnePass`, `RoundTripStability`, `RoundTripQ`, `RoundTripGouy` | Two-mirror cavities |
| `ThickLensMatrix`, `ThickLensFocalLength`, `ThinLensImage`, `SystemImage`, `MatrixFromCardinal` | Lenses and imaging |
| `AbbeNumber`, `PartialDispersion`, `AxialColour`, `AchromatPowers`, `SecondarySpectrum` | Chromatic quantities |
| `SurfaceSeidel`, `SystemSeidel`, `StopShiftSeidel`, `ThinLensSeidel`, `BestFormShape` | Seidel sums |

The full table, with the Rust name of each function, is in [docs/go.md](https://github.com/ricemath/ricemath-paraxial/blob/HEAD/docs/go.md).

## Errors

A computing function returns its result and an error. Use `errors.Is` with `ErrInvalidInput` or `ErrNoValue`. Use `errors.As` with `*paraxial.InvalidInputError` or `*paraxial.NoValueError` to read the details. The error text is the same as the Display text of the Rust crate: `invalid input {name}: {reason}` and `no value: {reason}`. Read the result only when the error is nil.

## Accuracy

Go functions follow the steps of the Rust code. The `math` functions of Go are not the `libm` functions of Rust, so results can differ in the last bits. They are not bit-identical. The tests hold every result within the tolerance of its fixture row. The functions work with `float32` and `float64`. Go computes `float32` transcendental operations in `float64` and converts the result back.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/paraxial
- https://github.com/ricemath/ricemath-paraxial/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
