package paraxial

import (
	"errors"
	"math"
	"testing"
)

func checkOutputs(t *testing.T, name string, x []float64, got []Result[float64], plain func([]float64) []float64) {
	t.Helper()
	want := plain(x)
	for k, r := range got {
		if math.Float64bits(r.Value) != math.Float64bits(want[k]) {
			t.Fatalf("%s output %d: bits differ", name, k)
		}
		for i, w := range numGrad(x, k, plain) {
			if !closeTo(r.Gradient[i], w) {
				t.Fatalf("%s output %d input %d: %v against %v", name, k, i, r.Gradient[i], w)
			}
		}
	}
}

func TestPart3GradientsAndBits(t *testing.T) {
	zero := func(n int) []float64 { return make([]float64, n) }
	xi := []float64{1.1, 0.2, -2, 0.9, 0.7}
	si, err := SystemImagePropagate(xi, zero(5), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "system_image", xi, []Result[float64]{si.Distance, si.Magnification}, func(v []float64) []float64 {
		i, callErr := SystemImage(matrixOf(v, 0), v[4])
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{i.Distance, i.Magnification}
	})
	xc := []float64{1.1, 0.2, -2, 0.9, 1.0, 1.33}
	cp, err := CardinalPointsPropagate(xc, zero(6), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "cardinal_points", xc, []Result[float64]{cp.Power, cp.FrontFocalPoint, cp.BackFocalPoint, cp.FrontPrincipalPoint, cp.BackPrincipalPoint, cp.FrontNodalPoint, cp.BackNodalPoint}, func(v []float64) []float64 {
		c, callErr := NewCardinalPoints(matrixOf(v, 0), v[4], v[5])
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{c.Power, c.FrontFocalPoint, c.BackFocalPoint, c.FrontPrincipalPoint, c.BackPrincipalPoint, c.FrontNodalPoint, c.BackNodalPoint}
	})
	xm := []float64{2, 0.05, 0.03, 1.0, 1.5}
	mf, err := MatrixFromCardinalPropagate(xm, zero(5), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "matrix_from_cardinal", xm, []Result[float64]{mf.A, mf.B, mf.C, mf.D}, func(v []float64) []float64 {
		m, callErr := MatrixFromCardinal(v[0], v[1], v[2], v[3], v[4])
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{m.A, m.B, m.C, m.D}
	})
}

func TestPart3CorrelatedNearLimitAndErrors(t *testing.T) {
	// correlated: variance is g^T R g with the full gradient.
	x := []float64{2, 0.05, 0.03, 1.0, 1.5}
	sd := []float64{0.01, 0.002, 0.002, 0, 0}
	corr := [][]float64{{1, 0.5, 0, 0, 0}, {0.5, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	m, err := MatrixFromCardinalPropagate(x, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := m.B.Gradient
	v := g[0]*g[0]*sd[0]*sd[0] + g[1]*g[1]*sd[1]*sd[1] + g[2]*g[2]*sd[2]*sd[2] + 2*0.5*g[0]*g[1]*sd[0]*sd[1]
	if math.Abs(m.B.StdDev*m.B.StdDev-v) > 1e-9*v {
		t.Fatalf("variance %v against %v", m.B.StdDev*m.B.StdDev, v)
	}
	// near limit: index minus 2 sigma is not positive.
	xc := []float64{1, 0, -2, 1, 1.0, 1.0}
	sc := []float64{0, 0, 0, 0, 0.6, 0}
	c, err := CardinalPointsPropagate(xc, sc, nil)
	if err != nil {
		t.Fatal(err)
	}
	if c.Power.Warning == nil || c.Power.Warning.Kind != NearLimit {
		t.Fatalf("no near_limit warning: %+v", c.Power.Warning)
	}
	// the plain errors are kept: afocal matrix and zero power.
	var nv *NoValueError
	if _, err := CardinalPointsU(MeasuredMatrix[float64]{A: Exact(1.0), B: Exact(0.0), C: Exact(0.0), D: Exact(1.0)}, Exact(1.0), Exact(1.0)); !errors.As(err, &nv) {
		t.Fatalf("afocal: %v", err)
	}
	if _, err := MatrixFromCardinalU(Exact(0.0), Exact(0.0), Exact(0.0), Exact(1.0), Exact(1.0)); !errors.As(err, &nv) {
		t.Fatalf("zero power: %v", err)
	}
	// system image: den = c*s+d = 0 is a plain no-value error.
	if _, err := SystemImageU(MeasuredMatrix[float64]{A: Exact(1.0), B: Exact(0.0), C: Exact(-2.0), D: Exact(1.0)}, Exact(0.5)); !errors.As(err, &nv) {
		t.Fatalf("image at infinity: %v", err)
	}
}
