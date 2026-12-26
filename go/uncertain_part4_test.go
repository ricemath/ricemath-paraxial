package paraxial

import (
	"errors"
	"math"
	"testing"
)

func TestPart4GradientsAndBits(t *testing.T) {
	zero := func(n int) []float64 { return make([]float64, n) }
	xq := []float64{1.1, 0.2, -0.5, 0.9, 0.3, 0.7}
	tq, err := TransformQPropagate(xq, zero(6), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "transform_q", xq, []Result[float64]{tq.Re, tq.Im}, func(v []float64) []float64 {
		q, callErr := TransformQ(matrixOf(v, 0), NewComplex(v[4], v[5]))
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{q.Re, q.Im}
	})
	xo := []float64{0.3, 0.8, -0.2, 1.1}
	mo, err := ModeOverlapPropagate(xo, zero(4), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "mode_overlap", xo, []Result[float64]{mo}, func(v []float64) []float64 {
		w, callErr := ModeOverlap(NewComplex(v[0], v[1]), NewComplex(v[2], v[3]))
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{w}
	})
	xr := []float64{0.6, 0.4, -0.8, 0.5}
	rq, err := RoundTripQPropagate(xr, zero(4), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "round_trip_q", xr, []Result[float64]{rq.Re, rq.Im}, func(v []float64) []float64 {
		q, callErr := RoundTripQ(matrixOf(v, 0))
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{q.Re, q.Im}
	})
	rg, err := RoundTripGouyPropagate(xr, zero(4), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "round_trip_gouy", xr, []Result[float64]{rg}, func(v []float64) []float64 {
		g, callErr := RoundTripGouy(matrixOf(v, 0))
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{g}
	})
	rs, err := RoundTripStabilityPropagate(xr, zero(4), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "round_trip_stability", xr, []Result[float64]{rs}, func(v []float64) []float64 {
		g, callErr := RoundTripStability(matrixOf(v, 0))
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{g}
	})
}

func TestPart4CorrelatedSeamNearLimitAndErrors(t *testing.T) {
	// correlated: variance is g^T R g with the full gradient.
	x := []float64{0.6, 0.4, -0.8, 0.5}
	sd := []float64{0.01, 0.02, 0, 0.01}
	corr := [][]float64{{1, 0.5, 0, 0}, {0.5, 1, 0, 0}, {0, 0, 1, 0}, {0, 0, 0, 1}}
	g, err := RoundTripGouyPropagate(x, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	// stability is (a+d)/2, linear: variance = 0.25*(sa^2+sd^2+2*rho*sa*sd) with rho(a,d)=0.
	s, err := RoundTripStabilityPropagate(x, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	want := 0.25 * (sd[0]*sd[0] + sd[3]*sd[3])
	if math.Abs(s.StdDev*s.StdDev-want) > 1e-12 {
		t.Fatalf("variance %v against %v", s.StdDev*s.StdDev, want)
	}
	if g.StdDev <= 0 {
		t.Fatal("no gouy deviation")
	}
	// seam: b within 2 sigma of 0 is unavailable.
	var un *UnavailableError
	if _, perr := RoundTripGouyPropagate([]float64{0.6, 0.01, -0.8, 0.5}, []float64{0, 0.02, 0, 0}, nil); !errors.As(perr, &un) {
		t.Fatalf("seam: %v", perr)
	}
	// transform_q pole: Cq+D within 2 sigma of 0.
	if _, perr := TransformQPropagate([]float64{1, 0, 1, 0.1, 0, 0.3}, []float64{0, 0, 3, 0, 0, 0}, nil); !errors.As(perr, &un) {
		t.Fatalf("pole: %v", perr)
	}
	// near limit: |t| + 2 sigma >= 1 warns; imaginary part within 2 sigma of 0 warns.
	w, err := RoundTripStabilityPropagate([]float64{0.9, 0.4, -0.8, 0.95}, []float64{0.1, 0, 0, 0}, nil)
	if err != nil {
		t.Fatal(err)
	}
	if w.Warning == nil || w.Warning.Kind != NearLimit {
		t.Fatalf("no near_limit warning: %+v", w.Warning)
	}
	o, err := ModeOverlapPropagate([]float64{0.3, 0.8, -0.2, 1.1}, []float64{0, 0.5, 0, 0}, nil)
	if err != nil || o.Warning == nil || o.Warning.Kind != NearLimit {
		t.Fatalf("overlap warning: %+v %v", o.Warning, err)
	}
	// the plain errors are kept: unstable matrix.
	var nv *NoValueError
	if _, perr := RoundTripQU(MeasuredMatrix[float64]{A: Measured[float64]{Value: 3}, B: Measured[float64]{Value: 1}, D: Measured[float64]{Value: 3}}); !errors.As(perr, &nv) {
		t.Fatalf("plain perror: %v", perr)
	}
	// U form equals Propagate form with the same inputs.
	u, err := ModeOverlapU(MeasuredComplex[float64]{Measured[float64]{Value: 0.3}, Measured[float64]{Value: 0.8}}, MeasuredComplex[float64]{Measured[float64]{Value: -0.2}, Measured[float64]{Value: 1.1}})
	if err != nil {
		t.Fatal(err)
	}
	p, callErr := ModeOverlapPropagate([]float64{0.3, 0.8, -0.2, 1.1}, make([]float64, 4), nil)
	if callErr != nil {
		t.Fatal(callErr)
	}
	if math.Float64bits(u.Value) != math.Float64bits(p.Value) {
		t.Fatal("U bits differ")
	}
}

func TestPart4WaistAfterSystem(t *testing.T) {
	x := []float64{1, 0.3, -0.5, 0.9, 1, 0.2, 0.6, 1, 1.2}
	sd := make([]float64, 9)
	w, err := WaistAfterSystemPropagate(x, sd, nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "waist_after_system", x, []Result[float64]{w.Radius, w.Position}, func(v []float64) []float64 {
		o, callErr := WaistAfterSystem(matrixOf(v, 0), NewWaist(v[4], v[5]), v[6], v[7], v[8])
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{o.Radius, o.Position}
	})
	// correlated: wavelength and waist radius linked.
	sd2 := []float64{0, 0, 0, 0, 0.01, 0, 0.005, 0, 0}
	corr := make([][]float64, 9)
	for i := range corr {
		corr[i] = make([]float64, 9)
		corr[i][i] = 1
	}
	corr[4][6], corr[6][4] = 0.7, 0.7
	c, err := WaistAfterSystemPropagate(x, sd2, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := c.Radius.Gradient
	v := g[4]*g[4]*sd2[4]*sd2[4] + g[6]*g[6]*sd2[6]*sd2[6] + 2*0.7*g[4]*g[6]*sd2[4]*sd2[6]
	if math.Abs(c.Radius.StdDev*c.Radius.StdDev-v) > 1e-9*v {
		t.Fatalf("variance %v against %v", c.Radius.StdDev*c.Radius.StdDev, v)
	}
	// near limit: radius within 2 sigma of 0 warns.
	sd3 := make([]float64, 9)
	sd3[4] = 0.6
	n, err := WaistAfterSystemPropagate(x, sd3, nil)
	if err != nil || n.Radius.Warning == nil || n.Radius.Warning.Kind != NearLimit {
		t.Fatalf("no near_limit: %+v %v", n.Radius.Warning, err)
	}
	// the plain error is kept.
	var iv *InvalidInputError
	bad := append([]float64{}, x...)
	bad[6] = -1
	if _, perr := WaistAfterSystemPropagate(bad, sd, nil); !errors.As(perr, &iv) {
		t.Fatalf("plain perror: %v", perr)
	}
}

func TestPart4RealRefract(t *testing.T) {
	x := []float64{0.5, 1, 1.5, 0.3, 0.1}
	r, err := RealRefractPropagate(x, make([]float64, 5), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "real_refract", x, []Result[float64]{r.Height, r.Slope}, func(v []float64) []float64 {
		o, callErr := RealRefract(v[0], v[1], v[2], Ray[float64]{Height: v[3], Slope: v[4]})
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{o.Height, o.Slope}
	})
	// correlated: both indices linked.
	sd := []float64{0, 0.01, 0.01, 0, 0}
	corr := [][]float64{{1, 0, 0, 0, 0}, {0, 1, 0.6, 0, 0}, {0, 0.6, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	c, err := RealRefractPropagate(x, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := c.Slope.Gradient
	v := g[1]*g[1]*sd[1]*sd[1] + g[2]*g[2]*sd[2]*sd[2] + 2*0.6*g[1]*g[2]*sd[1]*sd[2]
	if math.Abs(c.Slope.StdDev*c.Slope.StdDev-v) > 1e-9*v {
		t.Fatalf("variance %v against %v", c.Slope.StdDev*c.Slope.StdDev, v)
	}
	// near limit: index within 2 sigma of 0.
	w, err := RealRefractPropagate(x, []float64{0, 0.6, 0, 0, 0}, nil)
	if err != nil || w.Slope.Warning == nil || w.Slope.Warning.Kind != NearLimit {
		t.Fatalf("no near_limit: %+v %v", w.Slope.Warning, err)
	}
	// the plain error is kept: total internal reflection.
	var nv *NoValueError
	if _, perr := RealRefractPropagate([]float64{0, 1.5, 1, 0, 1}, make([]float64, 5), nil); !errors.As(perr, &nv) {
		t.Fatalf("plain perror: %v", perr)
	}
	// U form has the same bits as the plain call.
	u, err := RealRefractU(Measured[float64]{Value: 0.5}, Measured[float64]{Value: 1}, Measured[float64]{Value: 1.5}, MeasuredRay[float64]{Height: Measured[float64]{Value: 0.3}, Slope: Measured[float64]{Value: 0.1}})
	if err != nil {
		t.Fatal(err)
	}
	if math.Float64bits(u.Slope.Value) != math.Float64bits(r.Slope.Value) {
		t.Fatal("U bits differ")
	}
}
