// Package paraxialcgo provides optional Rust results through the C library.
// It requires cgo, a C compiler, and target/release/libricemath_paraxial_capi.a.
// The pure Go package paraxial is the default; its generic RayMatrix, Ray,
// Complex, Waist, Image, CardinalPoints, SeidelSums and error types are shared.
// Functions accept float64; the F32 suffix selects float32. Lengths share one
// caller-chosen unit, wavelengths are vacuum values, and angles are radians.
// SystemMatrix follows the C limit of 64 elements, including for F32.
//
// The following functions have no C entry point and remain pure Go only:
// GrinMedium, MatrixPower, RealRefract, RealTransfer, RayleighRangeM2,
// DivergenceHalfAngleM2, GouyPhaseHermiteGauss, GouyPhaseLaguerreGauss,
// ModeOverlap, ModeMatchingDistances, RoundTripStability, RoundTripQ,
// RoundTripGouy, AbbeNumber, PartialDispersion, AxialColour, AchromatPowers,
// SecondarySpectrum, SystemImage, MatrixFromCardinal, SystemSeidel,
// StopShiftSeidel, ThinLensSeidel and BestFormShape. Use paraxial constructors
// for the shared types. With cgo disabled this package contains only this doc.
//
// The tests of this package are for a clone of the repository. They need the C
// library and the C header, which are not in the module zip. Build the C library
// first (cargo build --release of the capi crate, as tools/gate.sh does), then run
// go test -tags ricemath_capi ./cgo/... in go/. It does not work from the module cache.
package paraxialcgo
