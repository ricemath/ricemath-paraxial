// Package paraxial provides paraxial optics, porting this repository's Rust
// crate ricemath-paraxial. Lengths use one caller-chosen unit; vacuum wavelengths
// use that same unit. Light travels along increasing z, ray slopes are measured
// in the medium, and curvature is 1/R (zero for a flat surface).
package paraxial

// Version is the version shared with the Rust crate.
const Version = "0.1.1"

// Float is a supported floating-point type, including named types.
type Float interface {
	~float32 | ~float64
}
