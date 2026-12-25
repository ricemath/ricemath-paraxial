package paraxial

import (
	"errors"
	"math"
	"testing"
)

func seidelList(r SeidelResult[float64]) []Result[float64] {
	return []Result[float64]{r.Spherical, r.Coma, r.Astigmatism, r.Petzval, r.Distortion}
}

func plainSeidelList(s SeidelSums[float64]) []float64 {
	return []float64{s.Spherical, s.Coma, s.Astigmatism, s.Petzval, s.Distortion}
}

func TestSeidelUGradientsAndBits(t *testing.T) {
	zero := func(n int) []float64 { return make([]float64, n) }
	xs := []float64{0.01, 1, 1.5, 10, 0.02, 3, -0.1}
	rs, err := SurfaceSeidelPropagate(xs, zero(7), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "surface_seidel", xs, seidelList(rs), func(v []float64) []float64 {
		s, _ := SurfaceSeidel(v[0], v[1], v[2], Ray[float64]{v[3], v[4]}, Ray[float64]{v[5], v[6]})
		return plainSeidelList(s)
	})
	xt := []float64{0.8, 1.2, 1.5, 0.3, 0.7, 2, 0.4, 0.9}[:6]
	xt = []float64{0.8, 1.6, 0.3, -0.2, 0.7, 0.4}
	ts, err := ThinLensSeidelPropagate(xt, zero(6), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "thin_lens_seidel", xt, seidelList(ts), func(v []float64) []float64 {
		s, _ := ThinLensSeidel(v[0], v[1], v[2], v[3], v[4], v[5])
		return plainSeidelList(s)
	})
	xh := []float64{0.3, -0.4, 0.5, 0.6, -0.7, 0.2}
	ss, err := StopShiftSeidelPropagate(xh, zero(6), nil)
	if err != nil {
		t.Fatal(err)
	}
	checkOutputs(t, "stop_shift_seidel", xh, seidelList(ss), func(v []float64) []float64 {
		s, _ := StopShiftSeidel(SeidelSums[float64]{v[0], v[1], v[2], v[3], v[4]}, v[5])
		return plainSeidelList(s)
	})
	// U form with exact inputs has the plain bits.
	u, err := ThinLensSeidelU(Exact(xt[0]), Exact(xt[1]), Exact(xt[2]), Exact(xt[3]), Exact(xt[4]), Exact(xt[5]))
	if err != nil || math.Float64bits(u.Coma.Value) != math.Float64bits(ts.Coma.Value) {
		t.Fatal("U form differs from Propagate", err)
	}
	su, err := SurfaceSeidelU(Exact(xs[0]), Exact(xs[1]), Exact(xs[2]), MeasuredRay[float64]{Exact(xs[3]), Exact(xs[4])}, MeasuredRay[float64]{Exact(xs[5]), Exact(xs[6])})
	if err != nil || math.Float64bits(su.Distortion.Value) != math.Float64bits(rs.Distortion.Value) {
		t.Fatal("surface U form differs", err)
	}
	hu, err := StopShiftSeidelU(MeasuredSeidelSums[float64]{Exact(xh[0]), Exact(xh[1]), Exact(xh[2]), Exact(xh[3]), Exact(xh[4])}, Exact(xh[5]))
	if err != nil || math.Float64bits(hu.Distortion.Value) != math.Float64bits(ss.Distortion.Value) {
		t.Fatal("stop shift U form differs", err)
	}
}

func TestSeidelUCorrelatedNearLimitAndErrors(t *testing.T) {
	x := []float64{0.8, 1.6, 0.3, -0.2, 0.7, 0.4}
	sd := []float64{0.01, 0.02, 0.01, 0.01, 0.01, 0.01}
	id := make([][]float64, 6)
	cor := make([][]float64, 6)
	for i := range id {
		id[i], cor[i] = make([]float64, 6), make([]float64, 6)
		id[i][i], cor[i][i] = 1, 1
	}
	cor[0][4], cor[4][0] = 0.6, 0.6
	a, err := ThinLensSeidelPropagate(x, sd, id)
	if err != nil {
		t.Fatal(err)
	}
	b, err := ThinLensSeidelPropagate(x, sd, cor)
	if err != nil {
		t.Fatal(err)
	}
	g := b.Spherical.Gradient
	want := 0.0
	for i := range g {
		for j := range g {
			want += g[i] * cor[i][j] * g[j] * sd[i] * sd[j]
		}
	}
	if math.Abs(b.Spherical.StdDev-math.Sqrt(want)) > 1e-12*math.Abs(b.Spherical.StdDev) || a.Spherical.StdDev == b.Spherical.StdDev {
		t.Fatalf("variance does not use the correlation matrix: %v %v %v", b.Spherical.StdDev, math.Sqrt(want), a.Spherical.StdDev)
	}
	// near limit: lens_index within 2 sd of 1.
	near, err := ThinLensSeidelU(Exact(0.8), Measured[float64]{1.01, 0.01}, Exact(0.3), Exact(-0.2), Exact(0.7), Exact(0.4))
	if err != nil {
		t.Fatal(err)
	}
	if near.Spherical.Warning == nil || near.Spherical.Warning.Kind != NearLimit {
		t.Fatal("no near_limit warning")
	}
	// errors of the plain call are kept; a bad standard deviation is named.
	if _, err := ThinLensSeidelPropagate([]float64{0, 1.6, 0, 0, 1, 1}, make([]float64, 6), nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("zero power: %v", err)
	}
	if _, err := StopShiftSeidelPropagate(make([]float64, 6), []float64{-1, 0, 0, 0, 0, 0}, nil); err == nil {
		t.Fatal("negative std dev accepted")
	}
	if _, err := SurfaceSeidelPropagate([]float64{0, -1, 1.5, 1, 0, 1, 0}, make([]float64, 7), nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("bad index: %v", err)
	}
}

func TestSeidelPrintTmp(t *testing.T) {
	a, _ := SurfaceSeidelPropagate([]float64{0.01, 1, 1.5, 10, 0.02, 3, -0.1}, []float64{0.001, 0, 0, 0, 0, 0, 0}, nil)
	t.Logf("%.6g %.6g", a.Spherical.Value, a.Spherical.StdDev)
	b, _ := StopShiftSeidelPropagate([]float64{0.3, -0.4, 0.5, 0.6, -0.7, 0.2}, []float64{0, 0, 0, 0, 0, 0.01}, nil)
	t.Logf("%.6g %.6g", b.Distortion.Value, b.Distortion.StdDev)
	c, _ := ThinLensSeidelPropagate([]float64{0.8, 1.6, 0.3, -0.2, 0.7, 0.4}, []float64{0, 0.02, 0, 0, 0, 0}, nil)
	t.Logf("%.6g %.6g", c.Spherical.Value, c.Spherical.StdDev)
}
