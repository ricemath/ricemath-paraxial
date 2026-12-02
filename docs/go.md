# Go library

## Status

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
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer; module `github.com/ricemath/ricemath-paraxial-rust/go`, package `paraxial`.
Standard library only; no C/Rust build is needed. Nothing is published. Clone this repository and add a local replacement
to your application's `go.mod` (substitute your clone path):

```go
require github.com/ricemath/ricemath-paraxial-rust/go v0.0.0
replace github.com/ricemath/ricemath-paraxial-rust/go => /absolute/path/to/ricemath-paraxial-rust/go
```

Import `github.com/ricemath/ricemath-paraxial-rust/go` as `paraxial`.

## API

`Float` (`~float32 | ~float64`) accepts `float32`, `float64` and named types. Specify type arguments when not inferred,
e.g. `paraxial.RayMatrixIdentity[float32]()`. Computing functions return results followed by an `error` (nil on success);
constructors and identity return unchecked values. Fields are exported; `Version` is the crate version string.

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

Choose one length unit for wavelengths, distances, ray heights, beam radii, q components, cardinal coordinates and Seidel sums.
Angles and Gouy phases are radians. Indices, magnification, overlap, Abbe numbers, partial dispersions and shape/position factors
are dimensionless. Curvature, gradient and optical power are inverse length. Matrix `A`/`D` are dimensionless, `B` length, `C` inverse length.
See [specifications](../spec/) and Go function comments for argument order, signs and domains.

## Errors

Use `errors.Is` with sentinels `ErrInvalidInput` and `ErrNoValue`, including through wrapped errors.
Use `errors.As` with `*paraxial.InvalidInputError` or `*paraxial.NoValueError` to read details, as demonstrated below.

Error texts preserve Rust `Display`: `invalid input {name}: {reason}` for `*InvalidInputError`,
and `no value: {reason}` for `*NoValueError`.

Error argument names preserve Rust spelling (e.g. `focal_length`). Inputs are checked in argument order.
Nonfinite/out-of-domain inputs give invalid input; valid inputs without a finite result give no value. Read results only on nil error.

## Results and bits

Go functions take the steps of Rust code, but Go's `math` transcendental algorithms differ from Rust's `libm`.
Go computes `float32` transcendental operations in `float64` before converting back. Results can differ in the last bits:
they are not bit-identical. Go tests hold every replayed result within each fixture row's tolerance, using the same Rust bounds.
Products feeding a sum use `T(x*y) + z`: the explicit conversion rounds the product, preventing an architecture from fusing
the addition into an FMA and preserving fixture intermediate rounding.

## Tests

Tests replay `tests/fixtures/values.tsv`, `values_f32.tsv` and the `tests/data/` pairs `grin_power`, `real_ray`, `m2_beam`,
`mode_matching`, `round_trip`, `chromatic`, `system_image`, `system_seidel` and `thin_lens_seidel` (each `.tsv` and `_f32.tsv`).
They check oracle bounds, independent-route values, errors and properties in both precisions. Fixtures come from `tools/oracle/`.
Run `tools/gate.sh` from the repository root. Its Go steps run these commands from `go/`; optional lint tools run when installed,
formatters must print nothing, and `golangci-lint` uses `go/.golangci.yml`:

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

Without a C compiler, the gate uses `CGO_ENABLED=0` tests/benchmarks instead of race detection. It also forbids `require` and `go.sum`.
For only examples and document checks: `go test -race -run 'Example|Docs' -v ./...`.

## Example

[go/example_test.go](../go/example_test.go) checks `ExampleTransformQ`, `ExampleGParameter`, `ExampleThickLensMatrix`,
`ExamplePropagation` and `Example_errors`, using the first good rows in `values.tsv` and the first `propagation` error row
(`InvalidInput:distance`, NaN). `fmt.Printf` prints values to 10 significant digits. Snippets need imports `paraxial`, `fmt`, `errors`, `math`.
`TestDocsGoHoldsTheExample` keeps marked code/output equal; `TestDocsGoNamesEveryFunction` checks all 49 coverage-map names.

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

<!-- expected output of go/example_test.go -->
```text
transform_q: -0.09900990099 0.009900990099
invalid input: true
field: distance; reason: must be finite
error: invalid input distance: must be finite
```

## cgo package

Import `github.com/ricemath/ricemath-paraxial-rust/go/cgo` as `paraxialcgo` for the
Rust results through the C library. Build the host static library from the
repository root before building or testing this package:

```sh
cargo build --release -p ricemath-paraxial-capi
cd go
go test -race ./cgo
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

This optional package needs cgo and a C compiler. The link configuration uses
`target/release/libricemath_paraxial_capi.a`, `dl`, `pthread` and `m`; the measured
host uses Linux/amd64. It wraps all 25 C computations: unsuffixed functions use
`float64`, and `F32` functions use `float32`. The three C metadata helpers are
`ErrorKind`, `ErrorKindName` and `Version`. Inputs and results use the pure Go
package's generic types. `NewCardinalPoints` keeps the pure Go function name.
The package doc lists the 24 computations without C entry points.

Each call owns its error detail record, including concurrent calls. Invalid
inputs return `*paraxial.InvalidInputError` with the Rust input name and reason;
missing values return `*paraxial.NoValueError` with the Rust reason. C boundary
failures name their C status. `SystemMatrix` accepts at most 64 elements and
reports `elements_len` for a longer slice; the pure Go function has no C limit.

One run of the four benchmarks above, CPU model `Intel(R) Xeon(R) CPU @ 2.80GHz`:

| Benchmark | ns/op |
|---|---:|
| BenchmarkSurfaceSeidelGo | 10202 |
| BenchmarkSurfaceSeidelCgo | 18816 |
| BenchmarkTransformQGo | 2731 |
| BenchmarkTransformQCgo | 7657 |

These are single-iteration measurements, including cold-call costs, rather than
steady-state throughput estimates. Both implementations receive the first good
fixture row. Fixture agreement tests cover both precisions: 1098 of 1136 f64
value rows and 1112 of 1120 f32 value rows have equal bits in this run; all meet
the oracle tolerance and the pairwise agreement bound.

Choose the pure Go package by default for all 49 computations, straightforward
cross builds and no native build requirement. Choose cgo when the exact Rust
results are required for a C-covered computation. With `CGO_ENABLED=0`, only the
cgo package documentation builds; its functions and tests are excluded.
