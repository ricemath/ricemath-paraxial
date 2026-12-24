package paraxial

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func in2(u1, u2 float64) []Input[float64] {
	return []Input[float64]{
		{Name: "a", Measured: Measured[float64]{Value: 5, StdDev: u1}},
		{Name: "b", Measured: Measured[float64]{Value: 6, StdDev: u2}},
	}
}

func uClose(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func TestPropagateCorrelatedAndExact(t *testing.T) {
	g := []float64{2, -3}
	r, err := Propagate(1.0, g, in2(0.5, 0.25), nil)
	if err != nil || !uClose(r.StdDev, math.Sqrt(1+0.5625)) {
		t.Fatalf("omitted: %v %v", r, err)
	}
	id := [][]float64{{1, 0}, {0, 1}}
	r2, err := Propagate(1.0, g, in2(0.5, 0.25), id)
	if err != nil {
		t.Fatal(err)
	}
	if r2.StdDev != r.StdDev {
		t.Fatal("identity differs from omitted")
	}
	c := [][]float64{{1, 0.5}, {0.5, 1}}
	r3, err := Propagate(1.0, g, in2(0.5, 0.25), c)
	want := math.Sqrt(1 + 0.5625 + 2*2*-3*0.5*0.25*0.5)
	if err != nil || !uClose(r3.StdDev, want) {
		t.Fatalf("corr %v want %v %v", r3.StdDev, want, err)
	}
	r4, err := Propagate(1.0, g, in2(0, 0), c)
	if err != nil || r4.StdDev != 0 || len(r4.Gradient) != 2 {
		t.Fatalf("exact: %v %v", r4, err)
	}
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 2}, {2, 1}}, {{1}}} {
		var be *BadCorrelationError
		if _, err := Propagate(1.0, g, in2(1, 1), bad); !errors.As(err, &be) {
			t.Fatalf("want BadCorrelationError, got %v", err)
		}
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		var be *BadStdDevError
		_, err := Propagate(1.0, []float64{1, 1}, in2(s, 1), nil)
		if !errors.As(err, &be) || be.Input != "a" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", s, err)
		}
		if _, err := NewMeasured(1.0, s); !errors.As(err, &be) {
			t.Fatalf("NewMeasured %v: %v", s, err)
		}
	}
	if m, err := NewMeasured(1.0, 0.1); err != nil || m.StdDev != 0.1 || Exact(2.0).StdDev != 0 {
		t.Fatal("valid measured")
	}
}

func TestRangeBoundaries(t *testing.T) {
	in := in2(1, 1)
	in[0].Positive = true // 5 - 2 > 0: no warning
	r, err := Propagate(1.0, []float64{1, 1}, in, nil)
	if err != nil || r.Warning != nil {
		t.Fatalf("%v %v", r, err)
	}
	in[0].Measured.StdDev = 3 // 5 - 6 < 0
	r, err = Propagate(1.0, []float64{1, 1}, in, nil)
	if err != nil || r.Warning == nil || r.Warning.Kind != NearLimit || r.Warning.Input != "a" ||
		!strings.Contains(r.String(), "near_limit: a") || len(r.Gradient) != 2 {
		t.Fatalf("%v %v", r, err)
	}
	in[0].Measured.Value = -1
	var ie *InvalidInputError
	if _, err = Propagate(1.0, []float64{1, 1}, in, nil); !errors.As(err, &ie) || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
	if _, err = Propagate(1.0, []float64{math.NaN(), 1}, in2(1, 1), nil); !errors.As(err, new(*UnavailableError)) {
		t.Fatalf("%v", err)
	}
}

func seamCase(step, dec float64, g1 []float64) ([]Result[float64], error) {
	seams := []Seam[float64]{{Name: "s", Decider: dec, StdDev: 1, Step: step}}
	outs := []SeamOutput[float64]{
		{Seams: []int{0}, Branches: []Branch[float64]{{Value: 1, Gradient: []float64{1, 0}}, {Value: 2, Gradient: g1}}},
		{Branches: []Branch[float64]{{Value: 7, Gradient: []float64{0, 1}}}},
	}
	return PropagateSeams(in2(1, 1), nil, seams, outs)
}

func TestSeamCornersAndCoincident(t *testing.T) {
	res, err := seamCase(0.005, 1, []float64{3, 4}) // the gradient norm is 5 and s is at most 0.05
	if err != nil {
		t.Fatal(err)
	}
	r := res[0]
	if r.Warning == nil || r.Warning.Kind != NearLimit || r.Warning.Input != "s" || !uClose(r.StdDev, 5.005) || r.Value != 2 {
		t.Fatalf("%v", r)
	}
	if !uClose(r.Gradient[0], 3*5.005/5) || !uClose(r.Gradient[1], 4*5.005/5) {
		t.Fatalf("gradient %v", r.Gradient)
	}
	if res[1].Warning != nil || res[1].StdDev != 1 {
		t.Fatalf("unaffected %v", res[1])
	}
	// far from the seam: no warning, branch of the decider
	res, err = seamCase(0.005, -5, []float64{3, 4})
	if err != nil {
		t.Fatal(err)
	}
	if res[0].Warning != nil || res[0].Value != 1 || res[0].StdDev != 1 {
		t.Fatalf("far %v", res[0])
	}
	// zero uncertainty: no division by zero
	seams := []Seam[float64]{{Name: "s", Decider: 0, StdDev: 1}, {Name: "t", Decider: 0.5, StdDev: 1}}
	z := []float64{1, 1}
	o := SeamOutput[float64]{Seams: []int{0, 1}, Branches: []Branch[float64]{{Gradient: z}, {Gradient: z}, {Gradient: z}, {Gradient: z}}}
	res, err = PropagateSeams(in2(0, 0), nil, seams, []SeamOutput[float64]{o})
	if err != nil || res[0].StdDev != 0 || res[0].Warning == nil || math.IsNaN(res[0].Gradient[0]) {
		t.Fatalf("%v %v", res, err)
	}
}

func TestSeamJumpAvailability(t *testing.T) {
	res, err := seamCase(0.5, 1, []float64{3, 4}) // s is 0.5, above 0.05
	if err != nil {
		t.Fatal(err)
	}
	var ue *UnavailableError
	if !math.IsNaN(res[0].Value) || !errors.As(res[0].Err, &ue) || ue.Reason == "" {
		t.Fatalf("%v", res[0])
	}
	if res[1].Err != nil || res[1].Value != 7 {
		t.Fatalf("unaffected %v", res[1])
	}
	seams := []Seam[float64]{{Name: "s", Decider: 0, StdDev: 1, Step: 1}}
	o := SeamOutput[float64]{Seams: []int{0}, Branches: []Branch[float64]{{Gradient: []float64{1, 1}}, {Gradient: []float64{1, 1}}}}
	if _, err = PropagateSeams(in2(1, 1), nil, seams, []SeamOutput[float64]{o}); !errors.As(err, &ue) {
		t.Fatalf("no output available: %v", err)
	}
	if _, err = PropagateSeams(in2(1, 1), nil, seams, []SeamOutput[float64]{{Seams: []int{0}}}); !errors.As(err, new(*InvalidInputError)) {
		t.Fatalf("bad branches: %v", err)
	}
}
