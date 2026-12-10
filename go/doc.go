// Package paraxial calculates paraxial optics. It is a port of the Rust crate
// ricemath-paraxial of the same repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Conventions
//
// Lengths use one unit that the caller chooses. Vacuum wavelengths use the same
// unit. Light travels along increasing z. Ray slopes are measured in the
// medium. Curvature is 1/R, and it is zero for a flat surface. Angles and Gouy
// phases are in radians.
//
// # Calculations
//
// The package has functions for ray transfer matrices, Gaussian beams, beam q
// transformation and mode matching, two-mirror cavities, thick and thin lenses,
// cardinal points, chromatic quantities and Seidel sums. For example, see
// [TransformQ], [ThickLensMatrix], [CavityWaist] and [SystemSeidel].
//
// # Types
//
// [Float] is the set of supported floating-point types: float32, float64 and
// named types of them. The value types are [RayMatrix], [Ray], [Complex],
// [Waist], [Image], [CardinalPoints] and [SeidelSums]. Use [NewRayMatrix],
// [NewRay], [NewComplex] and [NewWaist] to make them.
//
// # Errors
//
// A computing function returns its result and an error. The error is nil on
// success. Read the result only when the error is nil. There are two error
// types: [InvalidInputError] for an input that is not finite or is out of
// domain, and [NoValueError] for a valid input that has no finite result. Use
// errors.Is with [ErrInvalidInput] or [ErrNoValue], or use errors.As to read
// the details.
//
// # Examples
//
// The examples of this package are in the file example_test.go. They are
// shown on this page. The file docs/go.md of the repository has the full
// list of functions.
package paraxial
