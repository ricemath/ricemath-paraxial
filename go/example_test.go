package paraxial_test

import (
	"errors"
	"fmt"
	"math"

	paraxial "github.com/ricemath/ricemath-paraxial-rust/go"
)

func ExampleTransformQ() {
	// docs:start
	m := paraxial.NewRayMatrix(1.0, 0.0, -10.0, 1.0)
	q, err := paraxial.TransformQ(m, paraxial.NewComplex(0.0, 1.0))
	if err != nil {
		panic(err)
	}
	fmt.Printf("transform_q: %.10g %.10g\n", q.Re, q.Im)
	// docs:end

	// Output:
	// transform_q: -0.09900990099 0.009900990099
}

func ExampleGParameter() {
	g, err := paraxial.GParameter(0.1, 0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("g_parameter: %.10g\n", g)
	// Output:
	// g_parameter: 1
}

func ExampleThickLensMatrix() {
	m, err := paraxial.ThickLensMatrix(0.02, -0.02, 0.005, 1.5168, 1.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("thick_lens_matrix: %.10g %.10g %.10g %.10g\n", m.A, m.B, m.C, m.D)
	// Output:
	// thick_lens_matrix: 0.9999659283 0.003296413502 -0.02067164783 0.9999659283
}

func ExamplePropagation() {
	m, err := paraxial.Propagation(0.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("propagation: %.10g %.10g %.10g %.10g\n", m.A, m.B, m.C, m.D)
	// Output:
	// propagation: 1 0 0 1
}

func Example_errors() {
	// docs:start
	_, err := paraxial.Propagation(math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, paraxial.ErrInvalidInput))
	var detail *paraxial.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: distance; reason: must be finite
	// error: invalid input distance: must be finite
}
