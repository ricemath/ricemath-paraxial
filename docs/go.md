# Go build guide

The [Go user page](../go/README.md) explains every public function.
It gives the signatures, inputs, units, errors, methods, and checked examples.
Start there for the complete API and for the supported number types.

## Install

Use Go 1.24 or later.
The module is `ricemath.com/paraxial`.
The pure Go package uses only the Go standard library.
It needs no C compiler.

```sh
go get ricemath.com/paraxial@latest
```

```go
import paraxial "ricemath.com/paraxial"
```

Use Go 1.25 or later with `GOPROXY=direct`.
See [installation options](../go/INSTALL.md) for a fixed version and offline builds.
The package builds for Linux (amd64, arm64, s390x), macOS (arm64), Windows (amd64), and js/wasm.

## Errors

Read a result only when its error is nil.
Use `errors.Is` with `paraxial.ErrInvalidInput` or `paraxial.ErrNoValue`.
Use `errors.As` with `*paraxial.InvalidInputError` or `*paraxial.NoValueError` for details.
The first type has fields `Name` and `Reason`.
The second type has a `Reason` field.
Input names in errors use underscores, for example `focal_length`.
Constructors do not check inputs and return no error.

## Number results

Go uses its standard `math` package.
Rust uses `libm`, so the two packages can differ in the last bits.
They are not bit-identical.
Both number types are checked against the same numerical bounds.
Products that feed a sum use `T(x*y) + z`.
The conversion rounds the product before the sum.
It prevents a fused multiply-add operation (FMA) from changing that rounding.

## Examples

Copy these calls into `func main()` with imports `fmt`, `errors`, `math`, and `paraxial`.
The complete programs are on the Go user page.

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

## Optional uncertainty

Every in-scope function has an optional twin with the suffix `U`.
The twin takes `Measured` inputs, a value with a standard deviation, and returns a `Result`.
Use `Exact` for an input with no standard deviation.
The plain calls do not change: their signatures and results stay the same.

| Plain call | Call with uncertainty |
| --- | --- |
| `RayleighRange(w, l, n)` returns `(T, error)` | `RayleighRangeU(w, l, n)` returns `(Result[T], error)` |

The nominal `Value` of the `U` call has the same bits as the plain result.
`StdDev` holds the standard deviation, and `Gradient` holds the partial derivatives.
The `Propagate` functions take slices and an optional correlation matrix.
Each of the 47 functions of the C header with an uncertain form has a `U` form and a `Propagate` form in `go/`.
The test `tools/go_uncertain_coverage.py` runs in the gate and checks this.

```go
plain, err := paraxial.RayleighRange(1e-3, 633e-9, 1.5)
if err != nil {
	panic(err)
}
waist := paraxial.Measured[float64]{Value: 1e-3, StdDev: 1e-5}
u, err := paraxial.RayleighRangeU(waist, paraxial.Exact(633e-9), paraxial.Exact(1.5))
if err != nil {
	panic(err)
}
fmt.Printf("plain: %.10g\n", plain)
fmt.Printf("same bits: %t\n", math.Float64bits(plain) == math.Float64bits(u.Value))
fmt.Printf("relative std dev: %.6f\n", u.StdDev/u.Value)
```

<!-- expected output of go/example_uncertain_test.go -->
```text
plain: 7.444532354
same bits: true
relative std dev: 0.020000
```

## Optional C library

The package `ricemath.com/paraxial/cgo` calls the Rust library through C.
It needs a C compiler and the `ricemath_capi` build tag.
Build the static library from the repository root:

```sh
cargo build --offline --locked --release -j 2 -p ricemath-paraxial-capi
cd go
go test -tags ricemath_capi -race ./cgo
```

Import it as `paraxialcgo`.
Its inputs and results use the generic types of the pure Go package.
The unsuffixed functions use `float64`.
Functions with the `F32` suffix use `float32`.
The package documentation lists the available C functions.
The pure Go package has 49 computing functions and five constructors.
Use it for the full Go API and for builds without native code.
The C-backed `SystemMatrix` accepts at most 64 elements.
The pure Go function has no such limit.
Each C call owns its error details, including concurrent calls.
