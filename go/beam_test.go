package paraxial

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func beamReplay[T Float](t *testing.T) {
	for _, c := range []struct {
		name         string
		rows, errors int
		f            func(string, []T) (T, error)
	}{
		{"transform_q", 85, 7, func(v string, a []T) (T, error) {
			z, e := TransformQ(matrix(a), complex(a[4:]))
			if e != nil {
				return 0, e
			}
			return field(v, map[string]T{"re": z.Re, "im": z.Im}), nil
		}},
		{"waist_after_system", 57, 13, func(v string, a []T) (T, error) {
			w, e := WaistAfterSystem(matrix(a), waist(a[4:]), a[6], a[7], a[8])
			if e != nil {
				return 0, e
			}
			return field(v, map[string]T{"radius": w.Radius, "position": w.Position}), nil
		}},
	} {
		r := replay(t, c.name, c.f)
		if r.Rows != c.rows || r.ErrorRows != c.errors {
			t.Fatalf("%s: %+v", c.name, r)
		}
	}
	for _, name := range []string{"mode_overlap", "mode_matching_distances"} {
		r := replayData(t, "mode_matching", name, func(a []T) ([]T, error) {
			if name == "mode_overlap" {
				v, e := ModeOverlap(complex(a), complex(a[2:]))
				return []T{v, v}, e
			}
			x, y, e := ModeMatchingDistances(a[0], a[1], a[2], a[3], a[4])
			return []T{x, y}, e
		})
		if r.Rows != 20 {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}
func TestBeamReplay(t *testing.T) { beamReplay[float64](t); beamReplay[float32](t) }

type capturedReplay struct{ failures []string }

func (c *capturedReplay) Errorf(f string, a ...any) {
	c.failures = append(c.failures, fmt.Sprintf(f, a...))
}
func (c *capturedReplay) Logf(string, ...any) {}
func TestReplayRejectsPerturbation(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &capturedReplay{}
		replay(c, "transform_q", func(v string, a []float64) (float64, error) {
			z, e := TransformQ(matrix(a), complex(a[4:]))
			if e != nil {
				return 0, e
			}
			return field(v, map[string]float64{"re": z.Re, "im": z.Im}) * factor, nil
		})
		if len(c.failures) != 1 || !strings.HasPrefix(c.failures[0], "failed rows") {
			t.Fatalf("perturbation escaped: %v", c.failures)
		}
	}
	c := &capturedReplay{}
	replay(c, "missing_function", func(string, []float64) (float64, error) { return 0, nil })
	if len(c.failures) != 1 {
		t.Fatal("missing rows passed")
	}
}

func beamProperties[T Float](t *testing.T) {
	q := NewComplex(T(-1.25), T(0.5))
	z, e := TransformQ(RayMatrixIdentity[T](), q)
	if e != nil {
		t.Fatal(e)
	}
	requireClose(t, z.Re, q.Re, 0)
	requireClose(t, z.Im, q.Im, 0)
	for _, d := range []T{0.75, -0.5} {
		q = NewComplex(T(0.25), T(0.5))
		z, e = TransformQ(NewRayMatrix(T(1), d, T(0), T(1)), q)
		if e != nil {
			t.Fatal(e)
		}
		requireClose(t, z.Re, q.Re+d, 0)
		requireClose(t, z.Im, q.Im, 0)
	}
	for _, im := range []T{0, -1, T(math.Copysign(0, -1))} {
		_, e = TransformQ(RayMatrixIdentity[T](), NewComplex(T(1), im))
		if !errorMatches(e, "InvalidInput:q") {
			t.Fatal(e)
		}
	}
	_, e = WaistAfterSystem(NewRayMatrix(T(1), T(0), T(0), T(-1)), NewWaist(T(1e-3), T(0)), T(1e-6), T(1), T(1))
	if !errorMatches(e, "NoValue") {
		t.Fatal(e)
	}
	x, y, e := ModeMatchingDistances(T(1), T(1), T(math.Pi), T(1), T(1))
	if e != nil {
		t.Fatal(e)
	}
	requireClose(t, x, T(math.Pi), 0)
	requireClose(t, y, x, 0)
	_, e = ModeOverlap(NewComplex(T(math.NaN()), T(0)), NewComplex(T(math.NaN()), T(0)))
	if !errorMatches(e, "InvalidInput:q1") {
		t.Fatal(e)
	}
	_, _, e = ModeMatchingDistances(T(0), T(math.NaN()), T(0), T(0), T(0))
	if !errorMatches(e, "InvalidInput:waist_in") {
		t.Fatal(e)
	}
}

func TestTransformQAndModeMatchingDistancesProperties(t *testing.T) {
	beamProperties[float64](t)
	beamProperties[float32](t)
}

func TestTransformQProductAndWaistAfterSystemMatchedLens(t *testing.T) {
	for _, a := range [][4]float64{{0.5, 0.2, 0.3, 1.2}, {-0.4, 2, -1, 0.25}, {1.5, -3, 0, 4}, {0.1, 0.1, 10, 0.01}} {
		d, f, re, im := a[0], a[1], a[2], a[3]
		q := NewComplex(re, im)
		lens := NewRayMatrix(1.0, 0, -1/f, 1)
		z, e := TransformQ(lens, q)
		if e != nil {
			t.Fatal(e)
		}
		step, e := TransformQ(NewRayMatrix(1.0, d, 0, 1), z)
		if e != nil {
			t.Fatal(e)
		}
		whole, e := TransformQ(NewRayMatrix(1-d/f, d, -1/f, 1), q)
		if e != nil {
			t.Fatal(e)
		}
		if !within(math.Abs(step.Re-whole.Re), 1e-13*math.Hypot(re, im)) || !within(math.Abs(step.Im-whole.Im), 1e-13*math.Hypot(re, im)) {
			t.Fatal("product")
		}
	}
	for _, a := range [][2]float64{{1, 1}, {2, 0.5}, {0.25, 0.8}} {
		f, w := a[0], a[1]
		out, e := WaistAfterSystem(NewRayMatrix(1.0, 0, -1/f, 1), NewWaist(w, 0.0), math.Pi*w*w/f, 1, 1)
		if e != nil {
			t.Fatal(e)
		}
		if !within(math.Abs(out.Position-f/2), 1e-13*math.Abs(f/2)) || !within(math.Abs(out.Radius-w/math.Sqrt2), 1e-13*math.Abs(w/math.Sqrt2)) {
			t.Fatal(out)
		}
	}
}

func TestTransformQIdentity(t *testing.T) {
	q := NewComplex(-1.25, 0.5)
	out, err := TransformQ(RayMatrixIdentity[float64](), q)
	if err != nil || !close(out.Re, q.Re, 0) || !close(out.Im, q.Im, 0) {
		t.Fatalf("identity: %v %v", out, err)
	}
}

func TestTransformQWaistAfterSystemF32AgreesWithF64(t *testing.T) {
	for _, m := range []RayMatrix[float64]{NewRayMatrix(1.0, 0, -0.5, 1), NewRayMatrix(1.0, 0.4, 0, 1)} {
		a, e := TransformQ(m, NewComplex(0.3, 1.2))
		if e != nil {
			t.Fatal(e)
		}
		b, e := TransformQ(NewRayMatrix(float32(m.A), float32(m.B), float32(m.C), float32(m.D)), NewComplex(float32(0.3), float32(1.2)))
		if e != nil {
			t.Fatal(e)
		}
		for i, x := range []float64{float64(b.Re), float64(b.Im)} {
			w := []float64{a.Re, a.Im}[i]
			if !within(math.Abs(x-w), 1e-5*math.Abs(w)) {
				t.Fatal(x, w)
			}
		}
	}
	a, e := WaistAfterSystem(NewRayMatrix(1.0, 0, -10, 1), NewWaist(1e-3, -0.02), 1e-6, 1, 1)
	if e != nil {
		t.Fatal(e)
	}
	b, e := WaistAfterSystem(NewRayMatrix(float32(1), 0, -10, 1), NewWaist(float32(1e-3), float32(-0.02)), 1e-6, 1, 1)
	if e != nil {
		t.Fatal(e)
	}
	for i, x := range []float64{float64(b.Radius), float64(b.Position)} {
		w := []float64{a.Radius, a.Position}[i]
		if !within(math.Abs(x-w), 1e-5*math.Abs(w)) {
			t.Fatal(x, w)
		}
	}
}
