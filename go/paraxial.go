package paraxial

// Version is the version shared with the Rust crate.
const Version = "0.1.1"

// Float is a supported floating-point type, including named types.
type Float interface {
	~float32 | ~float64
}
