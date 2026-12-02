// Floating-point helpers mirror src/float.rs. Widening, abs, comparisons and
// finite/NaN checks are exact (apart from NaN payloads); fromF64 rounds to T.
// Sqrt is correctly rounded
// like libm, including float32 after rounding back from float64. Atan2 and Hypot
// use Go math algorithms rather than libm; float32 inputs are evaluated in
// float64 before conversion. Agreement with Rust is within fixture tolerances,
// rather than a promise of identical transcendental bits on every platform.
package paraxial

import "math"

func is32[T Float]() bool { return T(16777217) == T(16777216) }
func epsilon[T Float]() T {
	if is32[T]() {
		return T(0x1p-23)
	}
	return T(0x1p-52)
}
func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func abs[T Float](v T) T           { return T(math.Abs(float64(v))) }
func sqrt[T Float](v T) T          { return T(math.Sqrt(float64(v))) }
func atan2[T Float](y, x T) T      { return T(math.Atan2(float64(y), float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func isNaN[T Float](v T) bool      { return math.IsNaN(float64(v)) }
func isFinite[T Float](v T) bool   { return !isNaN(v) && !math.IsInf(float64(v), 0) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}

func checkFinite[T Float](name string, v T) error {
	if !isFinite(v) {
		return &InvalidInputError{Name: name, Reason: "must be finite"}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if v <= 0 {
		return &InvalidInputError{Name: name, Reason: "must be greater than 0"}
	}
	return nil
}

func checkNonZero[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	if abs(v) <= 0 {
		return &InvalidInputError{Name: name, Reason: "must not be 0"}
	}
	return nil
}

func checkMatrix[T Float](name string, m RayMatrix[T]) error {
	if !isFinite(m.A) || !isFinite(m.B) || !isFinite(m.C) || !isFinite(m.D) {
		return &InvalidInputError{Name: name, Reason: "each element must be finite"}
	}
	return nil
}

func checkRay[T Float](name string, r Ray[T]) error {
	if !isFinite(r.Height) || !isFinite(r.Slope) {
		return &InvalidInputError{Name: name, Reason: "the height and the slope must be finite"}
	}
	return nil
}
