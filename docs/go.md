# Go library

## Status

`go/` is the pure Go package `paraxial`. It ports every public Rust function.
Nothing is published. The package uses the standard library only.

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers, types, errors and fixture reader | Done |
| 2 | Matrix functions | Done |
| 3 | Gaussian beam functions | Done |
| 4 | Beam q law and mode matching | Done |
| 5 | Cavity functions | Done |
| 6 | Lens and cardinal functions | Done |
| 7 | Seidel functions and complete function coverage | Done |
| 8 | User document and checked examples | Done |
| 9 | cgo package | Planned |

## Use

Use Go 1.24 or newer. The module path is
`github.com/ricemath/ricemath-paraxial-rust/go`; its package name is `paraxial`.
There is no third-party module dependency and no C or Rust build requirement.

The module is not published. Clone this repository and use a local replacement
in your application's `go.mod` (replace the absolute path with your clone):

```go
require github.com/ricemath/ricemath-paraxial-rust/go v0.0.0

replace github.com/ricemath/ricemath-paraxial-rust/go => /absolute/path/to/ricemath-paraxial-rust/go
```

Import it with its package name:

```go
import paraxial "github.com/ricemath/ricemath-paraxial-rust/go"
```

## API

Generic functions accept `float32` and `float64`, including named types, through
`Float` (`~float32 | ~float64`). Specify a type argument when it cannot be
inferred, for example `paraxial.RayMatrixIdentity[float32]()`. Computing functions
return their result values followed by an `error`; nil means success. Constructors
and the identity return a value without validation or an error. Struct fields
are exported using Go names (`A`, `B`, `C`, `D`, `Height`, `Slope`, `Re`, `Im`,
`Radius`, `Position`, and so on). `Version` is the crate's version string.

| Rust function | Go function |
|---|---|
| `transform_q` | `TransformQ` |
| `waist_after_system` | `WaistAfterSystem` |
| `mode_overlap` | `ModeOverlap` |
| `mode_matching_distances` | `ModeMatchingDistances` |
| `cardinal_points` | `NewCardinalPoints` |
| `system_image` | `SystemImage` |
| `matrix_from_cardinal` | `MatrixFromCardinal` |
| `g_parameter` | `GParameter` |
| `cavity_waist` | `CavityWaist` |
| `mirror_spot_radii` | `MirrorSpotRadii` |
| `gouy_phase_one_pass` | `GouyPhaseOnePass` |
| `round_trip_stability` | `RoundTripStability` |
| `round_trip_q` | `RoundTripQ` |
| `round_trip_gouy` | `RoundTripGouy` |
| `rayleigh_range` | `RayleighRange` |
| `beam_radius` | `BeamRadius` |
| `wavefront_curvature` | `WavefrontCurvature` |
| `gouy_phase` | `GouyPhase` |
| `divergence_half_angle` | `DivergenceHalfAngle` |
| `waist_from_beam` | `WaistFromBeam` |
| `rayleigh_range_m2` | `RayleighRangeM2` |
| `divergence_half_angle_m2` | `DivergenceHalfAngleM2` |
| `gouy_phase_hermite_gauss` | `GouyPhaseHermiteGauss` |
| `gouy_phase_laguerre_gauss` | `GouyPhaseLaguerreGauss` |
| `thick_lens_matrix` | `ThickLensMatrix` |
| `thick_lens_focal_length` | `ThickLensFocalLength` |
| `thin_lens_image` | `ThinLensImage` |
| `abbe_number` | `AbbeNumber` |
| `partial_dispersion` | `PartialDispersion` |
| `axial_colour` | `AxialColour` |
| `achromat_powers` | `AchromatPowers` |
| `secondary_spectrum` | `SecondarySpectrum` |
| `propagation` | `Propagation` |
| `thin_lens` | `ThinLens` |
| `curved_mirror` | `CurvedMirror` |
| `curved_interface` | `CurvedInterface` |
| `compose` | `Compose` |
| `grin_medium` | `GrinMedium` |
| `matrix_power` | `MatrixPower` |
| `system_matrix` | `SystemMatrix` |
| `trace_ray` | `TraceRay` |
| `real_refract` | `RealRefract` |
| `real_transfer` | `RealTransfer` |
| `determinant` | `Determinant` |
| `surface_seidel` | `SurfaceSeidel` |
| `system_seidel` | `SystemSeidel` |
| `stop_shift_seidel` | `StopShiftSeidel` |
| `thin_lens_seidel` | `ThinLensSeidel` |
| `best_form_shape` | `BestFormShape` |
| `RayMatrix::new` | `NewRayMatrix` |
| `RayMatrix::identity` | `RayMatrixIdentity` |
| `Ray::new` | `NewRay` |
| `Complex::new` | `NewComplex` |
| `Waist::new` | `NewWaist` |

| Rust type or error variant | Go name | Fields or meaning |
|---|---|---|
| `Float` | `Float` | Supported floating-point type set |
| `RayMatrix<T>` | `RayMatrix[T]` | `A`, `B`, `C`, `D` |
| `Ray<T>` | `Ray[T]` | `Height`, `Slope` |
| `Complex<T>` | `Complex[T]` | `Re`, `Im` |
| `Waist<T>` | `Waist[T]` | `Radius`, `Position` |
| `Image<T>` | `Image[T]` | `Distance`, `Magnification` |
| `CardinalPoints<T>` | `CardinalPoints[T]` | `Power`; `FrontFocalPoint`, `BackFocalPoint`, `FrontPrincipalPoint`, `BackPrincipalPoint`, `FrontNodalPoint`, `BackNodalPoint` |
| `SeidelSums<T>` | `SeidelSums[T]` | `Spherical`, `Coma`, `Astigmatism`, `Petzval`, `Distortion` |
| `Error` | `error` | Inspect the two concrete error types below |
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput`, `*InvalidInputError` | `Name`, `Reason` |
| `Error::NoValue { reason }` | `ErrNoValue`, `*NoValueError` | `Reason` |

Choose one length unit throughout, including vacuum wavelength. Angles and Gouy
phases are in radians; refractive indices, magnification, mode overlap, Abbe
numbers, partial dispersions, shape and position factors are dimensionless.
Curvature, gradient and optical power have inverse length units. Ray heights,
beam radii, q components, distances, cardinal coordinates and Seidel sums have
length units. Matrix `A` and `D` are dimensionless, `B` is length, and `C` is
inverse length.

Light travels along increasing z. Slopes are measured in the medium, so the
matrix determinant across indices n1 to n2 is n1/n2. Curvature is 1/R, zero for
a flat surface, positive when a refracting surface's centre lies after it, and
positive for a concave mirror. Mirrors are unfolded. A waist position is measured
from its reference plane, negative before that plane. Front cardinal coordinates
refer to the input plane; back coordinates refer to the output plane. A real
object before the lens has positive object distance; a virtual image has negative
image distance. Cavity functions assume index 1; use vacuum wavelength divided
by index for a cavity in another medium. System elements appear in the order
encountered by light; an empty matrix slice returns identity.

See the [specifications](../spec/) and Go function comments for argument order,
domains and result fields. These are paraxial relations; large angles require
care. `RealRefract` and `RealTransfer` trace the exact meridional ray with slope
tan(U).

## Errors

`ErrInvalidInput` and `ErrNoValue` are sentinel errors. Use `errors.Is(err,
paraxial.ErrInvalidInput)` or `errors.Is(err, paraxial.ErrNoValue)` to test the
kind, including through wrapped errors. Use `errors.As` with a
`*paraxial.InvalidInputError` or `*paraxial.NoValueError` variable to read details.
The example below demonstrates both checks. Do not compare error strings to
identify a kind.

Error texts preserve Rust `Display`:

| Go error type | Text |
|---|---|
| `*InvalidInputError` | `invalid input {name}: {reason}` |
| `*NoValueError` | `no value: {reason}` |

Argument names in errors preserve Rust spelling, such as `focal_length`.
Inputs are checked in argument order. Nonfinite or out-of-domain inputs give
invalid input; valid inputs without a finite result give no value. Read results
only when the error is nil.

## Results and bits

Go functions take the steps of the Rust code. Go's `math` transcendental
functions use different algorithms from Rust's `libm`, and the Go port computes
the `float32` transcendental operations in `float64` before converting back.
Results can differ from Rust in the last bits; they are not bit-identical.
Go tests hold every replayed result within each fixture row's tolerance, using
the same bounds as the Rust tests. This is not a uniform relative-error bound.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion
rounds the product so no architecture fuses it with the addition into an FMA.
This keeps the intermediate rounding steps used by the fixtures.

## Tests

The tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus the
`tests/data/` pairs `grin_power`, `real_ray`, `m2_beam`, `mode_matching`,
`round_trip`, `chromatic`, `system_image`, `system_seidel` and `thin_lens_seidel`
(each `.tsv` and `_f32.tsv`). They check oracle bounds, independent-route values,
error kinds and fields, and properties in both precisions. Fixtures come from
the generators in `tools/oracle/`; never edit fixture values by hand.

Run the complete gate from the repository root:

```sh
tools/gate.sh
```

Its Go steps run these commands from `go/` (formatters must print nothing;
optional lint tools run when installed). `golangci-lint` uses `go/.golangci.yml`:

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Without a C compiler, the gate runs tests and benchmarks with `CGO_ENABLED=0`
in place of the race detector. It also checks that the module has no `require`
line and no `go.sum`. To run only the examples and document checks:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

[go/example_test.go](../go/example_test.go) contains five checked examples:
`ExampleTransformQ`, `ExampleGParameter`, `ExampleThickLensMatrix`,
`ExamplePropagation` and `Example_errors`. Their inputs are the first good
rows for their functions in `values.tsv`; the error example uses the first
`propagation` error row (`InvalidInput:distance`, NaN).
Each prints values to 10 significant digits with `fmt.Printf`.

The following marked snippets run inside example functions with the imports
shown above, plus `fmt`, `errors` and `math` from the standard library.
`TestDocsGoHoldsTheExample` keeps the code and output equal to these blocks;
`TestDocsGoNamesEveryFunction` checks all 49 computing function names against
the existing Rust-to-Go coverage map.

```go
m := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
if err != nil {
	panic(err)
}
fmt.Printf("transform_q: %.10g %.10g\n", q.Re, q.Im)
```

```go
_, err := paraxial.Propagation(math.NaN())
fmt.Printf("invalid input: %t\n", errors.Is(err, paraxial.ErrInvalidInput))
var detail *paraxial.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

The output of these two marked examples, in source order:

<!-- expected output of go/example_test.go -->
```text
transform_q: -0.09900990099 0.009900990099
invalid input: true
field: distance; reason: must be finite
error: invalid input distance: must be finite
```
