package paraxial

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"ricemath.com/paraxial/internal/fixture"
)

// The reference file is a copy of tests/data/modes.tsv (the gate checks the copy).
func TestModesReplay(t *testing.T) {
	table := must(fixture.Read("testdata/data/modes.tsv"))
	rows := 0
	for _, row := range append([][]string{table.Columns}, table.Rows...) {
		a := must(fixture.Floats(row[1], ";"))
		var re, im float64
		var err error
		ou, oi := uint32(a[0]), int32(a[1])
		switch row[0] {
		case "hermite_gauss_amplitude":
			var c Complex[float64]
			c, err = HermiteGaussAmplitude(ou, uint32(a[1]), a[2], a[3], a[4], a[5], a[6], a[7])
			re, im = c.Re, c.Im
		case "laguerre_gauss_amplitude":
			var c Complex[float64]
			c, err = LaguerreGaussAmplitude(ou, oi, a[2], a[3], a[4], a[5], a[6], a[7])
			re, im = c.Re, c.Im
		case "hermite_gauss_intensity":
			re, err = HermiteGaussIntensity(ou, uint32(a[1]), a[2], a[3], a[4], a[5], a[6], a[7])
		case "laguerre_gauss_intensity":
			re, err = LaguerreGaussIntensity(ou, oi, a[2], a[3], a[4], a[5], a[6], a[7])
		case "elliptical_gauss_amplitude":
			var c Complex[float64]
			c, err = EllipticalGaussAmplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
			re, im = c.Re, c.Im
		default:
			t.Fatalf("unknown function %s", row[0])
		}
		if err != nil {
			t.Fatalf("%v: %v", row, err)
		}
		wr, wi, scale := num(row[2]), num(row[3]), num(row[6])
		e := math.Max(math.Abs(re-wr), math.Abs(im-wi)) / (eps[float64]() * scale)
		if e > 256 {
			t.Errorf("%s %s: %g eps*scale", row[0], row[1], e)
		}
		rows++
	}
	if rows != 164+160 {
		t.Fatalf("rows %d", rows)
	}
}

func TestModesInvalidInput(t *testing.T) {
	_, err := HermiteGaussAmplitude(MaxOrder+1, 0, 0.0, 0, 0, 1e-3, 1e-6, 1)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "l" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("order: %v", err)
	}
	_, err = LaguerreGaussIntensity(0, 0, -1.0, 0, 0, 1e-3, 1e-6, 1)
	if !errors.As(err, &in) || in.Name != "r" {
		t.Fatalf("r: %v", err)
	}
	_, err = EllipticalGaussAmplitude(0.0, 0, 0, 0, 1e-3, 0, 0, 1e-6, 1)
	if !errors.As(err, &in) || in.Name != "waist_x" {
		t.Fatalf("waist: %v", err)
	}
	_, err = HermiteGaussAmplitude(0, 0, float32(0), 0, 0, 1e-3, 1e-6, 1)
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(in.Error(), "waist_x") {
		t.Fatal("message")
	}
}

func ExampleHermiteGaussIntensity() {
	i, callErr := HermiteGaussIntensity(0, 0, 0.0, 0, 0, 1e-3, 1e-6, 1)
	if callErr != nil {
		panic(callErr)
	}
	fmt.Printf("%.6g\n", i)
	// Output: 636620
}

func ExampleHermiteGaussAmplitude() {
	a, callErr := HermiteGaussAmplitude(1, 0, 0.0005, 0.0, 0.0, 1e-3, 1e-6, 1.0)
	if callErr != nil {
		panic(callErr)
	}
	fmt.Printf("%.6g %.6g\n", a.Re, a.Im)
	// Output: 621.393 0
}

func ExampleLaguerreGaussAmplitude() {
	b, callErr := LaguerreGaussAmplitude(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
	if callErr != nil {
		panic(callErr)
	}
	fmt.Printf("%.6g %.6g\n", b.Re, b.Im)
	// Output: 301.844 -92.7005
}

func ExampleLaguerreGaussIntensity() {
	j, callErr := LaguerreGaussIntensity(1, 2, 0.0005, 0.3, 0.2, 1e-3, 1e-6, 1.0)
	if callErr != nil {
		panic(callErr)
	}
	fmt.Printf("%.6g\n", j)
	// Output: 99703.3
}

func ExampleEllipticalGaussAmplitude() {
	c, callErr := EllipticalGaussAmplitude(0.0005, 0.0, 0.2, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0)
	if callErr != nil {
		panic(callErr)
	}
	fmt.Printf("%.6g %.6g\n", c.Re, c.Im)
	// Output: 439.237 10.4971
}
