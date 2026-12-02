package paraxial

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func scalarResult[T Float](v T, e error) ([]T, error) { return []T{v}, e }

func cavityCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "g_parameter":
		return scalarResult(GParameter(a[0], a[1]))
	case "cavity_waist":
		w, e := CavityWaist(a[0], a[1], a[2], a[3])
		return []T{w.Radius, w.Position}, e
	case "mirror_spot_radii":
		x, y, e := MirrorSpotRadii(a[0], a[1], a[2], a[3])
		return []T{x, y}, e
	case "gouy_phase_one_pass":
		return scalarResult(GouyPhaseOnePass(a[0], a[1], a[2]))
	case "round_trip_stability":
		return scalarResult(RoundTripStability(matrix(a)))
	case "round_trip_q":
		q, e := RoundTripQ(matrix(a))
		return []T{q.Re, q.Im}, e
	default:
		return scalarResult(RoundTripGouy(matrix(a)))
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

func TestGParameterInputErrors(t *testing.T) {
	for _, a := range []struct {
		length, curvature float64
		name              string
	}{{0, math.NaN(), "length"}, {-1, 0, "length"}, {math.Inf(1), 0, "length"}, {math.NaN(), 0, "length"}, {1, math.NaN(), "curvature"}, {1, math.Inf(-1), "curvature"}} {
		_, e := GParameter(a.length, a.curvature)
		var input *InvalidInputError
		check(t, errors.As(e, &input) && input.Name == a.name, a, e)
	}
	_, e := GParameter(math.MaxFloat64, math.MaxFloat64)
	var noValue *NoValueError
	check(t, errors.As(e, &noValue), "overflow", e)
}
