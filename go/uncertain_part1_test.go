package paraxial

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// part1Rows runs one function of the first part and returns its outputs by name.
func part1Rows(name string, x, sd []float64, corr [][]float64) (map[string]Result[float64], error) {
	switch name {
	case "g_parameter":
		r, err := GParameterPropagate(x, sd, corr)
		return map[string]Result[float64]{"value": r}, err
	case "gouy_phase_one_pass":
		r, err := GouyPhaseOnePassPropagate(x, sd, corr)
		return map[string]Result[float64]{"value": r}, err
	case "cavity_waist":
		r, err := CavityWaistPropagate(x, sd, corr)
		return map[string]Result[float64]{"radius": r.Radius, "position": r.Position}, err
	case "mirror_spot_radii":
		r, err := MirrorSpotRadiiPropagate(x, sd, corr)
		return map[string]Result[float64]{"spot_1": r.Spot1, "spot_2": r.Spot2}, err
	case "determinant":
		r, err := DeterminantPropagate(x, sd, corr)
		return map[string]Result[float64]{"value": r}, err
	case "compose":
		r, err := ComposePropagate(x, sd, corr)
		return map[string]Result[float64]{"a": r.A, "b": r.B, "c": r.C, "d": r.D}, err
	case "mode_matching_distances":
		r, err := ModeMatchingDistancesPropagate(x, sd, corr)
		return map[string]Result[float64]{"distance_in": r.DistanceIn, "distance_out": r.DistanceOut}, err
	}
	return nil, nil
}

// TestReplayPart1UncertainReference replays the rows of the shared table for part 1.
func TestReplayPart1UncertainReference(t *testing.T) {
	data, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		f := strings.Split(line, "\t")
		x, want := tsvNumbers(t, f[2]), tsvNumbers(t, f[3])
		out, err := part1Rows(f[0], x, make([]float64, len(x)), nil)
		if out == nil {
			continue
		}
		if err != nil {
			t.Fatal(f[0], err)
		}
		r := out[f[1]]
		scale := 0.0
		for _, w := range want {
			scale = math.Max(scale, math.Abs(w))
		}
		for i, w := range want {
			if math.Abs(r.Gradient[i]-w) > 1e-9*math.Max(math.Abs(w), 1e-3*scale) {
				t.Fatalf("%s %s input %d: %v against %v", f[0], f[1], i, r.Gradient[i], w)
			}
		}
		count++
	}
	if count != 26 {
		t.Fatalf("replayed %d rows", count)
	}
}

func TestPart1BitsAndLens(t *testing.T) {
	m := Measured[float64]{Value: 1.5168, StdDev: 1e-4}
	r, err := AbbeNumberU(m, Exact(1.5224), Exact(1.5143))
	want := must(AbbeNumber(1.5168, 1.5224, 1.5143))
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) || r.StdDev <= 0 {
		t.Fatalf("%v %v", r, err)
	}
	if math.Abs(r.StdDev-1e-4/(1.5224-1.5143)) > 1e-9 {
		t.Fatal(r.StdDev)
	}
	// correlated pair: perfectly correlated F and C indices shrink the pole variance.
	corr := [][]float64{{1, 0, 0}, {0, 1, 0.5}, {0, 0.5, 1}}
	c, err := AbbeNumberPropagate([]float64{1.5168, 1.5224, 1.5143}, []float64{0, 1e-4, 1e-4}, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := c.Gradient
	v := g[1]*g[1]*1e-8 + g[2]*g[2]*1e-8 + 2*g[1]*g[2]*0.5*1e-8
	if math.Abs(c.StdDev*c.StdDev-v) > 1e-12*v {
		t.Fatalf("correlated variance %v against %v", c.StdDev*c.StdDev, v)
	}
	// pole: index_f - index_c within 2 standard deviations of 0.
	var ue *UnavailableError
	if _, err = AbbeNumberU(Exact(1.5), Measured[float64]{1.52, 0.01}, Exact(1.519)); !errors.As(err, &ue) {
		t.Fatalf("pole: %v", err)
	}
	if _, err = AxialColourU(Exact(0.1), Measured[float64]{0.5, 1}); !errors.As(err, &ue) {
		t.Fatalf("pole: %v", err)
	}
	a, err := AchromatPowersU(Measured[float64]{10, 0.1}, Exact(64.0), Exact(36.0))
	p1, p2, perr := AchromatPowers(10.0, 64.0, 36.0)
	if perr != nil {
		t.Fatal(perr)
	}
	if err != nil || a.Power1.Value != p1 || a.Power2.Value != p2 || a.Power1.StdDev <= 0 {
		t.Fatalf("%v %v", a, err)
	}
	if _, err = AchromatPowersU(Exact(10.0), Measured[float64]{64, 5}, Measured[float64]{60, 5}); !errors.As(err, &ue) {
		t.Fatalf("pole: %v", err)
	}
}

func TestPart1BitsAndLens2(t *testing.T) {
	pd, err := PartialDispersionU(Measured[float64]{1.519, 1e-4}, Exact(1.5168), Exact(1.5224), Exact(1.5143))
	if err != nil || pd.StdDev <= 0 {
		t.Fatal(pd, err)
	}
	// near_limit: index within 2 standard deviations of 0.
	nl, err := AbbeNumberU(Measured[float64]{1.5, 0.8}, Exact(1.5224), Exact(1.5143))
	if err != nil || nl.Warning == nil || nl.Warning.Input != "index_d" {
		t.Fatalf("%v %v", nl, err)
	}
	bf, err := BestFormShapeU(Measured[float64]{1.5, 0.01}, Exact(0.5))
	bw := must(BestFormShape(1.5, 0.5))
	if err != nil || bf.Value != bw || math.Abs(bf.Gradient[0]-(-2*0.5*(2.5/3.5+0.5/12.25))) > 1e-12 {
		t.Fatalf("%v %v", bf, err)
	}
	f32, err := AxialColourU(Exact(float32(0.1)), Exact(float32(64)))
	w32 := must(AxialColour(float32(0.1), float32(64)))
	if err != nil || f32.Value != w32 {
		t.Fatal("float32 bits")
	}
}

func TestPart1CavitySeamAndLimit(t *testing.T) {
	// the confocal point is a seam: the slope depends on the direction.
	var ue *UnavailableError
	if _, err := GouyPhaseOnePassU(Exact(1.0), Measured[float64]{1, 0.01}, Exact(1.0)); !errors.As(err, &ue) {
		t.Fatalf("seam: %v", err)
	}
	w, err := CavityWaistU(Exact(1.0), Measured[float64]{1, 0.01}, Exact(1.0), Exact(1e-6))
	if err != nil || !errors.As(w.Radius.Err, &ue) || !errors.As(w.Position.Err, &ue) {
		t.Fatalf("seam: %v %v", w, err)
	}
	// exact inputs at the confocal point stay available with the plain bits.
	gp, err := GouyPhaseOnePassU(Exact(1.0), Exact(1.0), Exact(1.0))
	pw := must(GouyPhaseOnePass(1.0, 1.0, 1.0))
	if err != nil || gp.Value != pw {
		t.Fatalf("%v %v", gp, err)
	}
	// near the edge of stability: warning on length, bits kept.
	s, err := MirrorSpotRadiiU(Measured[float64]{1, 0.02}, Exact(0.3), Exact(0.6), Exact(1e-6))
	a, b, merr := MirrorSpotRadii(1.0, 0.3, 0.6, 1e-6)
	if merr != nil {
		t.Fatal(merr)
	}
	if err != nil || s.Spot1.Value != a || s.Spot2.Value != b || s.Spot1.StdDev <= 0 {
		t.Fatalf("%v %v", s, err)
	}
	n, err := MirrorSpotRadiiU(Measured[float64]{1, 0.02}, Exact(0.99), Exact(0.3), Exact(1e-6))
	if err != nil || n.Spot1.Warning == nil || n.Spot1.Warning.Input != "length" {
		t.Fatalf("near_limit: %v %v", n, err)
	}
	// correlated length and curvature: variance uses the full gradient and matrix.
	corr := [][]float64{{1, 0.7, 0}, {0.7, 1, 0}, {0, 0, 1}}
	sd := []float64{0.01, 0.01, 0}
	c, err := GouyPhaseOnePassPropagate([]float64{1, 0.3, 0.6}, sd, corr)
	if err != nil {
		t.Fatal(err)
	}
	g := c.Gradient
	v := 1e-4 * (g[0]*g[0] + g[1]*g[1] + 2*0.7*g[0]*g[1])
	if math.Abs(c.StdDev*c.StdDev-v) > 1e-10*v {
		t.Fatalf("variance %v against %v", c.StdDev*c.StdDev, v)
	}
	gq, err := GParameterU(Measured[float64]{0.5, 0.01}, Exact(1.0))
	if err != nil || math.Abs(gq.StdDev-0.01) > 1e-15 {
		t.Fatalf("%v %v", gq, err)
	}
}

func TestPart1MatrixElements(t *testing.T) {
	m, err := CurvedMirrorU(Measured[float64]{0.5, 0.01})
	w := must(CurvedMirror(0.5))
	if err != nil || m.C.Value != w.C || math.Abs(m.C.StdDev-0.02) > 1e-15 || m.A.StdDev != 0 {
		t.Fatalf("%v %v", m, err)
	}
	i, err := CurvedInterfaceU(Measured[float64]{0.5, 0.01}, Exact(1.0), Measured[float64]{1.5, 0.01})
	iw := must(CurvedInterface(0.5, 1.0, 1.5))
	if err != nil || i.D.Value != iw.D || i.C.StdDev <= 0 {
		t.Fatalf("%v %v", i, err)
	}
	// grin gradient against a central difference, across the small-z seam.
	for _, g := range []float64{0, 1e-4, 0.3} {
		r, gerr := GrinMediumPropagate([]float64{0.7, g}, []float64{0.01, 0.01}, nil)
		if gerr != nil {
			t.Fatal(gerr)
		}
		h := 1e-6
		hi := must(GrinMedium(0.7, g+h))
		lo := must(GrinMedium(0.7, math.Max(g-h, 0)))
		den := g + h - math.Max(g-h, 0)
		if math.Abs(r.B.Gradient[1]-(hi.B-lo.B)/den) > 1e-5 || math.Abs(r.C.Gradient[1]-(hi.C-lo.C)/den) > 1e-5 {
			t.Fatalf("grin gradient at %v: %v %v", g, r.B.Gradient, (hi.B-lo.B)/den)
		}
	}
	// mode matching at the edge of its range: focal length equals f0.
	f0 := math.Pi * 1.0 * 0.001 * (0.002 / 1e-6)
	n, err := ModeMatchingDistancesU(Exact(0.001), Exact(0.002), Measured[float64]{f0 + 1, 0.6}, Exact(1e-6), Exact(1.0))
	if err != nil || n.DistanceIn.Warning == nil || n.DistanceIn.Warning.Input != "focal_length" {
		t.Fatalf("near_limit: %v %v", n, err)
	}
}

func TestPart1MatrixGroup(t *testing.T) {
	a := MeasuredMatrix[float64]{A: Measured[float64]{1, 0.01}, B: Exact(0.5), C: Exact(-0.2), D: Exact(1.1)}
	d, err := DeterminantU(a)
	w := must(Determinant(RayMatrix[float64]{A: 1, B: 0.5, C: -0.2, D: 1.1}))
	if err != nil || d.Value != w || math.Abs(d.StdDev-0.011) > 1e-15 {
		t.Fatalf("%v %v", d, err)
	}
	c, err := ComposeU(a, MeasuredMatrix[float64]{A: Exact(0.9), B: Exact(0.3), C: Exact(-0.4), D: Exact(1.2)})
	cw := must(Compose(RayMatrix[float64]{A: 1, B: 0.5, C: -0.2, D: 1.1}, RayMatrix[float64]{A: 0.9, B: 0.3, C: -0.4, D: 1.2}))
	if err != nil || c.A.Value != cw.A || c.D.Value != cw.D || math.Abs(c.A.StdDev-0.009) > 1e-15 || c.C.StdDev != 0 {
		t.Fatalf("%v %v", c, err)
	}
}
