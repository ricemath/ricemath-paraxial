package paraxial

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// TestReplayPart2UncertainReference replays the matrix_power and trace_ray rows of the shared table.
func TestReplayPart2UncertainReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		x, want := tsvNumbers(t, f[2]), tsvNumbers(t, f[3])
		var got []float64
		switch f[0] {
		case "matrix_power":
			r, err := MatrixPowerPropagate(x, make([]float64, 4), nil, 3)
			if err != nil {
				t.Fatal(err)
			}
			got = map[string]Result[float64]{"a": r.A, "b": r.B, "c": r.C, "d": r.D}[f[1]].Gradient
		case "trace_ray":
			r, err := TraceRayPropagate(x, make([]float64, 6), nil)
			if err != nil {
				t.Fatal(err)
			}
			got = map[string]Result[float64]{"height": r.Height, "slope": r.Slope}[f[1]].Gradient
		default:
			continue
		}
		for i, w := range want {
			if math.Abs(got[i]-w) > 1e-9*math.Max(math.Abs(w), 1e-3) {
				t.Fatalf("%s %s input %d: %v against %v", f[0], f[1], i, got[i], w)
			}
		}
		count++
	}
	if count != 12 {
		t.Fatalf("replayed %d rows", count)
	}
}

// numGrad is a central difference of output k of f at x.
func numGrad(x []float64, k int, f func([]float64) []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		h := 1e-6 * math.Max(math.Abs(x[i]), 1)
		hi, lo := append([]float64(nil), x...), append([]float64(nil), x...)
		hi[i] += h
		lo[i] -= h
		g[i] = (f(hi)[k] - f(lo)[k]) / (2 * h)
	}
	return g
}

func closeTo(a, b float64) bool { return math.Abs(a-b) <= 1e-6*math.Max(math.Abs(b), 1e-3) }

func TestPart2LensGradientsAndBits(t *testing.T) {
	x := []float64{0.05, -0.04, 0.01, 1.5, 1.0}
	plain := func(v []float64) []float64 {
		m, callErr := ThickLensMatrix(v[0], v[1], v[2], v[3], v[4])
		if callErr != nil {
			t.Fatal(callErr)
		}
		f, callErr := ThickLensFocalLength(v[0], v[1], v[2], v[3], v[4])
		if callErr != nil {
			t.Fatal(callErr)
		}
		return []float64{m.A, m.B, m.C, m.D, f}
	}
	m, err := ThickLensMatrixPropagate(x, make([]float64, 5), nil)
	if err != nil {
		t.Fatal(err)
	}
	f, err := ThickLensFocalLengthPropagate(x, make([]float64, 5), nil)
	if err != nil {
		t.Fatal(err)
	}
	for k, r := range []Result[float64]{m.A, m.B, m.C, m.D, f} {
		if math.Float64bits(r.Value) != math.Float64bits(plain(x)[k]) {
			t.Fatalf("bits of output %d", k)
		}
		for i, w := range numGrad(x, k, plain) {
			if !closeTo(r.Gradient[i], w) {
				t.Fatalf("output %d input %d: %v against %v", k, i, r.Gradient[i], w)
			}
		}
	}
	// correlated inputs: variance uses the full gradient and the matrix.
	corr := [][]float64{{1, 0.6, 0, 0, 0}, {0.6, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	sd := []float64{0.001, 0.001, 0, 0, 0}
	c, err := ThickLensFocalLengthPropagate(x, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	v := 1e-6 * (c.Gradient[0]*c.Gradient[0] + c.Gradient[1]*c.Gradient[1] + 2*0.6*c.Gradient[0]*c.Gradient[1])
	if math.Abs(c.StdDev*c.StdDev-v) > 1e-9*v {
		t.Fatalf("variance %v against %v", c.StdDev*c.StdDev, v)
	}
	// near_limit: thickness within 2 standard deviations of 0.
	n, err := ThickLensMatrixU(Exact(0.05), Exact(-0.04), Measured[float64]{0.01, 0.01}, Exact(1.5), Exact(1.0))
	if err != nil || n.B.Warning == nil || n.B.Warning.Input != "thickness" {
		t.Fatalf("near_limit: %v %v", n, err)
	}
}

func TestPart2ThinLensPoleAndImage(t *testing.T) {
	var ue *UnavailableError
	if _, err := ThinLensU(Measured[float64]{0.1, 0.06}); !errors.As(err, &ue) {
		t.Fatalf("pole: %v", err)
	}
	r, err := ThinLensU(Measured[float64]{0.1, 1e-3})
	w, callErr := ThinLens(0.1)
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || r.C.Value != w.C || math.Abs(r.C.Gradient[0]-100) > 1e-9 {
		t.Fatalf("%v %v", r, err)
	}
	// image at infinity (object at the focal point) is a seam: unavailable.
	if _, perr := ThinLensImageU(Exact(0.1), Measured[float64]{0.105, 0.01}); !errors.As(perr, &ue) {
		t.Fatalf("seam: %v", perr)
	}
	im, err := ThinLensImageU(Measured[float64]{0.1, 1e-3}, Exact(0.3))
	iw, callErr := ThinLensImage(0.1, 0.3)
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || im.Distance.Value != iw.Distance || im.Magnification.Value != iw.Magnification || im.Distance.StdDev <= 0 {
		t.Fatalf("%v %v", im, err)
	}
	if _, perr := SecondarySpectrumU(Exact(0.1), Exact(0.01), Measured[float64]{60, 3}, Exact(0.02), Measured[float64]{61, 3}); !errors.As(perr, &ue) {
		t.Fatalf("pole: %v", perr)
	}
	s, err := SecondarySpectrumU(Exact(0.1), Exact(0.01), Exact(60.0), Exact(0.02), Measured[float64]{30, 0.1})
	sw, callErr := SecondarySpectrum(0.1, 0.01, 60.0, 0.02, 30.0)
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || s.Value != sw || s.StdDev <= 0 {
		t.Fatalf("%v %v", s, err)
	}
}

func TestPart2PropagationAndRays(t *testing.T) {
	p, err := PropagationU(Measured[float64]{0.1, 1e-3})
	if err != nil || math.Abs(p.B.StdDev-1e-3) > 1e-15 || p.A.StdDev != 0 {
		t.Fatalf("%v %v", p, err)
	}
	rt, err := RealTransferU(Measured[float64]{0.2, 0.01}, MeasuredRay[float64]{Exact(0.5), Measured[float64]{0.1, 0.02}})
	w, callErr := RealTransfer(0.2, Ray[float64]{Height: 0.5, Slope: 0.1})
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || rt.Height.Value != w.Height || rt.Slope.Value != w.Slope {
		t.Fatalf("%v %v", rt, err)
	}
	// height variance: (slope*sd_d)^2 + (distance*sd_slope)^2.
	if want := math.Hypot(0.1*0.01, 0.2*0.02); math.Abs(rt.Height.StdDev-want) > 1e-15 {
		t.Fatalf("%v against %v", rt.Height.StdDev, want)
	}
	// correlated matrix entries in a traced ray use the full matrix.
	corr := [][]float64{{1, 0, 0, 0, 0, 0}, {0, 1, 0, 0, 0, 0}, {0, 0, 1, 0, 0, 0}, {0, 0, 0, 1, 0, 0}, {0, 0, 0, 0, 1, 0.9}, {0, 0, 0, 0, 0.9, 1}}
	sd := []float64{0, 0, 0, 0, 0.01, 0.01}
	tr, err := TraceRayPropagate([]float64{1, 0.5, -0.2, 1.1, 0.003, -0.01}, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := tr.Height.Gradient
	v := 1e-4 * (g[4]*g[4] + g[5]*g[5] + 2*0.9*g[4]*g[5])
	if math.Abs(tr.Height.StdDev*tr.Height.StdDev-v) > 1e-9*v {
		t.Fatalf("variance %v against %v", tr.Height.StdDev*tr.Height.StdDev, v)
	}
	mp, err := MatrixPowerU(MeasuredMatrix[float64]{A: Measured[float64]{1, 0.01}, B: Exact(0.5), C: Exact(-0.2), D: Exact(1.1)}, 5)
	mw, callErr := MatrixPower(RayMatrix[float64]{A: 1, B: 0.5, C: -0.2, D: 1.1}, 5)
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || mp.A.Value != mw.A || mp.D.Value != mw.D || mp.A.StdDev <= 0 {
		t.Fatalf("%v %v", mp, err)
	}
	f32, err := ThinLensU(Exact(float32(0.1)))
	w32, callErr := ThinLens(float32(0.1))
	if callErr != nil {
		t.Fatal(callErr)
	}
	if err != nil || f32.C.Value != w32.C {
		t.Fatal("float32 bits")
	}
}
