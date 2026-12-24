package paraxial

import (
	"bytes"
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func tsvNumbers(t *testing.T, s string) []float64 {
	out := make([]float64, 0, 4)
	for _, f := range strings.Split(s, ";") {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

// TestReplayGaussianUncertainReference replays the gaussian rows of the shared table.
func TestReplayGaussianUncertainReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		x, want := tsvNumbers(t, f[2]), tsvNumbers(t, f[3])
		var r Result[float64]
		z := make([]float64, len(x))
		switch f[0] {
		case "rayleigh_range":
			r, err = RayleighRangePropagate(x, z, nil)
		case "beam_radius":
			r, err = BeamRadiusPropagate(x, z, nil)
		case "wavefront_curvature":
			r, err = WavefrontCurvaturePropagate(x, z, nil)
		case "gouy_phase":
			r, err = GouyPhasePropagate(x, z, nil)
		default:
			continue
		}
		if err != nil {
			t.Fatal(f[0], err)
		}
		scale := 0.0
		for _, w := range want {
			scale = math.Max(scale, math.Abs(w))
		}
		for i, w := range want {
			b := 1e-9 * math.Abs(w)
			if w == 0 {
				b = 1e-9 * scale
			}
			if math.Abs(r.Gradient[i]-w) > b {
				t.Fatalf("%s input %d: %v against %v", f[0], i, r.Gradient[i], w)
			}
		}
		count++
	}
	if count != 8 {
		t.Fatalf("replayed %d rows", count)
	}
}

// TestReferenceCopyEqualsSource checks the standalone copy against the source table.
func TestReferenceCopyEqualsSource(t *testing.T) {
	src, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("the module is outside the repository")
	}
	cp, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil || !bytes.Equal(src, cp) {
		t.Fatal("the copy differs from tests/data/uncertain_reference.tsv")
	}
}

func TestGaussianNominalBitsAndExact(t *testing.T) {
	want, err := RayleighRange(1e-3, 633e-9, 1.5)
	if err != nil {
		t.Fatal(err)
	}
	m := Measured[float64]{Value: 1e-3, StdDev: 1e-5}
	r, err := RayleighRangeU(m, Exact(633e-9), Exact(1.5))
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) {
		t.Fatalf("%v %v", r, err)
	}
	if math.Abs(r.StdDev/r.Value-0.02) > 1e-12 {
		t.Fatal(r.StdDev)
	}
	p, err := RayleighRangePropagate([]float64{1e-3, 633e-9, 1.5}, []float64{1e-5, 0, 0}, [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}})
	if err != nil || p.StdDev != r.StdDev {
		t.Fatal("identity differs")
	}
	e, err := RayleighRangeU(Exact(1e-3), Exact(633e-9), Exact(1.5))
	if err != nil || e.StdDev != 0 {
		t.Fatal("exact input has a deviation")
	}
	f32, err := RayleighRangeU(Exact(float32(1e-3)), Exact(float32(633e-9)), Exact(float32(1.5)))
	w32, err2 := RayleighRange(float32(1e-3), float32(633e-9), float32(1.5))
	if err != nil || err2 != nil || f32.Value != w32 {
		t.Fatal("float32 bits")
	}
}

func TestGaussianDiagnostics(t *testing.T) {
	var ie *InvalidInputError
	var bs *BadStdDevError
	if _, err := RayleighRangeU(Exact(-1.0), Exact(1.0), Exact(1.0)); !errors.As(err, &ie) || ie.Name != "waist_radius" {
		t.Fatalf("%v", err)
	}
	if _, err := RayleighRangeU(Measured[float64]{1, -1}, Exact(1.0), Exact(1.0)); !errors.As(err, &bs) || bs.Input != "waist_radius" {
		t.Fatalf("%v", err)
	}
	r, err := RayleighRangeU(Measured[float64]{1, 0.6}, Exact(1.0), Exact(1.0))
	if err != nil || r.Warning == nil || r.Warning.String() != "near_limit: waist_radius" {
		t.Fatalf("%v %v", r, err)
	}
	var bc *BadCorrelationError
	if _, err := GouyPhasePropagate([]float64{1, 0}, []float64{1, 1}, [][]float64{{1, 2}, {2, 1}}); !errors.As(err, &bc) {
		t.Fatal(err)
	}
	r, err = DivergenceHalfAngleM2U(Measured[float64]{1, 0}, Exact(1.0), Exact(1.0), Measured[float64]{1.5, 0.3})
	if err != nil || r.Warning == nil || r.Warning.Input != "m2" {
		t.Fatalf("m2 edge: %v %v", r, err)
	}
	w, err := WaistFromBeamU(Exact(1e-3), Exact(0.5), Exact(1e-6), Exact(1.0))
	pw, err2 := WaistFromBeam(1e-3, 0.5, 1e-6, 1.0)
	if err != nil || err2 != nil || w.Radius.Value != pw.Radius || w.Position.Value != pw.Position {
		t.Fatal("waist bits")
	}
	if _, err = GouyPhaseLaguerreGaussPropagate([]float64{1, 2}, []float64{0, 0}, nil, 1, math.MinInt32); err != nil {
		t.Fatal(err)
	}
}
