package paraxial

import (
	"fmt"
	"math"
	"strings"
	"testing"
)

func beamCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "transform_q":
		z, e := TransformQ(matrix(a), complexArg(a[4:]))
		return []T{z.Re, z.Im}, e
	case "waist_after_system":
		w, e := WaistAfterSystem(matrix(a), waist(a[4:]), a[6], a[7], a[8])
		return []T{w.Radius, w.Position}, e
	case "mode_overlap":
		v, e := ModeOverlap(complexArg(a), complexArg(a[2:]))
		return []T{v, v}, e
	default:
		x, y, e := ModeMatchingDistances(a[0], a[1], a[2], a[3], a[4])
		return []T{x, y}, e
	}
}

func beamReplay[T Float](t *testing.T) {
	replayModule(t, beamCall[T], []string{"transform_q", "waist_after_system"}, [][]string{{"re", "im"}, {"radius", "position"}}, []int{85, 57}, []int{7, 13})
	for _, name := range []string{"mode_overlap", "mode_matching_distances"} {
		r := replayData(t, "mode_matching", name, func(a []T) ([]T, error) { return beamCall(name, a) })
		check(t, r.Rows == 20, "mode rows", r)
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
			z, e := beamCall("transform_q", a)
			if e != nil {
				return 0, e
			}
			return field(v, map[string]float64{"re": z[0], "im": z[1]}) * factor, e
		})
		check(t, len(c.failures) == 1 && strings.HasPrefix(c.failures[0], "failed rows"), "perturbation escaped", c.failures)
	}
	c := &capturedReplay{}
	replay(c, "missing_function", func(string, []float64) (float64, error) { return 0, nil })
	check(t, len(c.failures) == 1, "missing rows passed")
}

func beamProperties[T Float](t *testing.T) {
	each([]T{0, 0.75, -0.5}, func(d T) {
		y := must(beamCall("transform_q", []T{1, d, 0, 1, 0.25, 0.5}))
		assertValues(t, y, []T{0.25 + d, 0.5}, 0, 0)
	})
	each([]T{0, -1, T(math.Copysign(0, -1))}, func(im T) {
		_, e := beamCall("transform_q", []T{1, 0, 0, 1, 1, im})
		check(t, errorMatches(e, "InvalidInput:q"), e)
	})
	_, e := beamCall("waist_after_system", []T{1, 0, 0, -1, 1e-3, 0, 1e-6, 1, 1})
	check(t, errorMatches(e, "NoValue"), e)
}

func TestTransformQProperties(t *testing.T) { beamProperties[float64](t); beamProperties[float32](t) }

func TestTransformQProductAndWaistAfterSystemMatchedLens(t *testing.T) {
	each([][4]float64{{0.5, 0.2, 0.3, 1.2}, {-0.4, 2, -1, 0.25}, {1.5, -3, 0, 4}, {0.1, 0.1, 10, 0.01}}, func(a [4]float64) {
		d, f, re, im := a[0], a[1], a[2], a[3]
		z := must(beamCall("transform_q", []float64{1, 0, -1 / f, 1, re, im}))
		step := must(beamCall("transform_q", []float64{1, d, 0, 1, z[0], z[1]}))
		whole := must(beamCall("transform_q", []float64{1 - d/f, d, -1 / f, 1, re, im}))
		assertValues(t, whole, step, 0, 1e-13*math.Hypot(re, im))
	})
	each([][2]float64{{1, 1}, {2, 0.5}, {0.25, 0.8}}, func(a [2]float64) {
		f, w := a[0], a[1]
		y := must(beamCall("waist_after_system", []float64{1, 0, -1 / f, 1, w, 0, math.Pi * w * w / f, 1, 1}))
		assertValues(t, y, []float64{w / math.Sqrt2, f / 2}, 1e-13, 0)
	})
}

func TestTransformQWaistAfterSystemF32AgreesWithF64(t *testing.T) {
	each([]string{"1;0;-0.5;1;0.3;1.2", "1;0.4;0;1;0.3;1.2"}, func(a string) { assertWidths(t, "transform_q", a, beamCall[float64], beamCall[float32]) })
	assertWidths(t, "waist_after_system", "1;0;-10;1;0.001;-0.02;0.000001;1;1", beamCall[float64], beamCall[float32])
}
