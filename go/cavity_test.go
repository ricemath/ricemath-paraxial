package paraxial

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func cavityCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "g_parameter":
		v, e := GParameter(a[0], a[1])
		return []T{v}, e
	case "cavity_waist":
		w, e := CavityWaist(a[0], a[1], a[2], a[3])
		return []T{w.Radius, w.Position}, e
	case "mirror_spot_radii":
		x, y, e := MirrorSpotRadii(a[0], a[1], a[2], a[3])
		return []T{x, y}, e
	case "gouy_phase_one_pass":
		v, e := GouyPhaseOnePass(a[0], a[1], a[2])
		return []T{v}, e
	case "round_trip_stability":
		v, e := RoundTripStability(matrix(a))
		return []T{v}, e
	case "round_trip_q":
		q, e := RoundTripQ(matrix(a))
		return []T{q.Re, q.Im}, e
	default:
		v, e := RoundTripGouy(matrix(a))
		return []T{v}, e
	}
}

func cavityReplay[T Float](t *testing.T) {
	replayModule(t, cavityCall[T], "g_parameter cavity_waist mirror_spot_radii gouy_phase_one_pass", "- radius,position mirror_1,mirror_2 -", []int{24, 67, 67, 23}, []int{6, 15, 15, 10})
	rows, errs := 48, 12
	if is32[T]() {
		rows, errs = 45, 21
	}
	supplementalReplay[T](t, "data/round_trip", rows, errs)
}

func TestGParameterCavityWaistReplay(t *testing.T) {
	cavityReplay[float64](t)
	cavityReplay[float32](t)
}

// supplementalReplay retains the nine-column oracle layout and exact mode orders.
func supplementalReplay[T Float](t *testing.T, file string, expected, errors int) {
	file, rows := replayTable[T](file)
	report := replayReport{}
	for _, r := range rows {
		name := r[0]
		var y []T
		var e error
		if strings.Contains(file, "round_trip") {
			y, e = cavityCall(name, args[T](r[2]))
		} else {
			y, e = modeCall[T](name, r[2])
		}
		report.Rows++
		if r[3] != "-" {
			report.ErrorRows++
			check(t, errorMatches(e, r[3]), file, r, e)
			continue
		}
		if e != nil {
			t.Errorf("%s %v: %v", file, r, e)
			continue
		}
		i := 0
		if name == "round_trip_q" && strings.HasSuffix(r[1], ".im") {
			i = 1
		}
		o, scale, k, x := num(r[4]), num(r[6]), num(r[7]), num(r[8])
		delta := math.Abs(float64(y[i]) - o)
		check(t, within(delta, k*eps[T]()*scale) && k >= 16 && isFinite(scale), file, r, y)
		check(t, within(math.Abs(x-o), 1e-6*math.Max(scale, 1)), "route X", file, r)
		report.XRows++
		if scale > 0 {
			report.Worst = math.Max(report.Worst, delta/(eps[T]()*scale))
		}
		if strings.Contains(file, "round_trip") {
			roundTripFixedPoint(t, matrix(args[T](r[2])), k)
		}
	}
	check(t, report.Rows == expected && report.ErrorRows == errors, file, report)
	t.Logf("%s: %+v", file, report)
}

func roundTripFixedPoint[T Float](t *testing.T, m RayMatrix[T], k float64) {
	q := must(RoundTripQ(m))
	fixed := must(TransformQ(m, q))
	tr := float64(must(RoundTripStability(m)))
	bound := k * eps[T]() * math.Hypot(float64(q.Re), float64(q.Im)) / math.Sqrt((1-tr)*(1+tr))
	check(t, q.Im > 0, "positive imaginary part", q)
	assertValues(t, []T{fixed.Re, fixed.Im}, []T{q.Re, q.Im}, 0, bound)
}

func cavityProperties[T Float](t *testing.T) {
	for _, a := range [][3]T{{1, 0.3, 0.3}, {2, 0.5, 0.5}, {1.5, 0.2, 0.4}, {1.5, 0.4, 0.2}} {
		l, c1, c2 := a[0], a[1], a[2]
		w := must(CavityWaist(l, c1, c2, T(1e-6)))
		swapped := must(CavityWaist(l, c2, c1, T(1e-6)))
		s := must(cavityCall("mirror_spot_radii", []T{l, c1, c2, 1e-6}))
		other := must(cavityCall("mirror_spot_radii", []T{l, c2, c1, 1e-6}))
		check(t, w.Radius <= fmin(s[0], s[1]), "waist exceeds spot", a)
		assertValues(t, []T{w.Radius, w.Position, s[0], s[1]}, []T{swapped.Radius, l - swapped.Position, other[1], other[0]}, 8*eps[T](), 0)
		if c1 == c2 {
			assertValues(t, []T{w.Position, s[0]}, []T{l / 2, s[1]}, 4*eps[T](), 0)
		}
	}
	w := must(CavityWaist(T(2), T(0.5), T(0.5), T(1e-6)))
	assertValues(t, []T{w.Radius, w.Position}, []T{sqrt(T(1e-6) / T(math.Pi)), 1}, 8*eps[T](), 0)
	s := must(cavityCall("mirror_spot_radii", []T{2, 0.5, 0.5, 1e-6}))
	assertValues(t, s, []T{sqrt(T(2e-6) / T(math.Pi)), sqrt(T(2e-6) / T(math.Pi))}, 8*eps[T](), 0)
	check(t, near(must(GouyPhaseOnePass(T(2), T(0.5), T(0.5))), T(math.Pi/2), 4), "confocal phase")
	for _, a := range [][]T{{1, 0, 0, 1e-6}, {1, 2, 2, 1e-6}, {1, 3, 0.2, 1e-6}} {
		for _, name := range []string{"cavity_waist", "mirror_spot_radii", "gouy_phase_one_pass"} {
			_, e := cavityCall(name, a)
			check(t, errorMatches(e, "NoValue"), name, a, e)
		}
	}
}

func TestCavityWaistProperties(t *testing.T) {
	cavityProperties[float64](t)
	cavityProperties[float32](t)
}

func TestGParameterInputErrors(t *testing.T) {
	for _, a := range [][2]float64{{0, math.NaN()}, {-1, 0}, {math.Inf(1), 0}, {math.NaN(), 0}, {1, math.NaN()}, {1, math.Inf(-1)}} {
		_, e := GParameter(a[0], a[1])
		name := "length"
		if a[0] == 1 {
			name = "curvature"
		}
		var input *InvalidInputError
		check(t, errors.As(e, &input) && input.Name == name, a, e)
	}
	_, e := GParameter(math.MaxFloat64, math.MaxFloat64)
	var noValue *NoValueError
	check(t, errors.As(e, &noValue), "overflow", e)
}

func twoMirrorConsistency[T Float](t *testing.T) {
	for _, a := range [][3]T{{1, 0.2, 0.4}, {2, 0.8, 0.7}, {1, 0, 0.5}} {
		l, c1, c2 := a[0], a[1], a[2]
		// Apply propagation, mirror 2, propagation, mirror 1 in that order.
		a := T(1) - T(T(T(2)*l)*c2)
		b := T(T(2)*l) * T(1-T(l*c2))
		m := NewRayMatrix(a, b, T(T(T(-2)*c1)*a)-T(T(2)*c2), a-T(T(T(2)*c1)*b))
		q := must(RoundTripQ(m))
		w := must(CavityWaist(l, c1, c2, T(1)))
		assertValues(t, []T{q.Re, q.Im}, []T{-w.Position, T(T(T(math.Pi)*w.Radius) * w.Radius)}, 0, 64*eps[T]()*float64(l))
		assertValues(t, []T{must(RoundTripGouy(m))}, []T{2 * must(GouyPhaseOnePass(l, c1, c2))}, 0, 64*eps[T]())
	}
}

func TestRoundTripTwoMirrorConsistency(t *testing.T) {
	twoMirrorConsistency[float64](t)
	twoMirrorConsistency[float32](t)
}

func TestGParameterCavityWaistF32AgreesWithF64(t *testing.T) {
	for _, s := range []string{"1;0.3;0.3;1e-6", "2;0.5;0.5;1e-6", "1.5;0.2;0.4;1e-6", "1;-0.2;0.6;1e-6"} {
		for _, name := range []string{"g_parameter", "cavity_waist", "mirror_spot_radii", "gouy_phase_one_pass"} {
			assertWidths(t, name, s, cavityCall[float64], cavityCall[float32])
		}
	}
}
