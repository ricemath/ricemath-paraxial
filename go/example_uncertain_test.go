package paraxial_test

import (
	"fmt"
	"math"

	paraxial "ricemath.com/paraxial"
)

func ExampleRayleighRangeU() {
	// docs-u:start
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
	// docs-u:end

	// Output:
	// plain: 7.444532354
	// same bits: true
	// relative std dev: 0.020000
}
