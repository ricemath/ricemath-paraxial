package paraxial

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

func gaussianCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "rayleigh_range":
		v, e := RayleighRange(a[0], a[1], a[2])
		return []T{v}, e
	case "beam_radius":
		v, e := BeamRadius(a[0], a[1], a[2])
		return []T{v}, e
	case "wavefront_curvature":
		v, e := WavefrontCurvature(a[0], a[1])
		return []T{v}, e
	case "gouy_phase":
		v, e := GouyPhase(a[0], a[1])
		return []T{v}, e
	case "divergence_half_angle":
		v, e := DivergenceHalfAngle(a[0], a[1], a[2])
		return []T{v}, e
	default:
		w, e := WaistFromBeam(a[0], a[1], a[2], a[3])
		return []T{w.Radius, w.Position}, e
	}
}

func modeUint(s string) uint32 {
	v := must(strconv.ParseUint(s, 10, 32))
	if v > math.MaxUint32 {
		panic("mode order exceeds uint32")
	}
	return uint32(v)
}

func modeInt(s string) int32 {
	v := must(strconv.ParseInt(s, 10, 32))
	if v < math.MinInt32 || v > math.MaxInt32 {
		panic("mode order exceeds int32")
	}
	return int32(v)
}

func modeCall[T Float](name, input string) ([]T, error) {
	a := args[T](input)
	var v T
	var e error
	switch name {
	case "rayleigh_range_m2":
		v, e = RayleighRangeM2(a[0], a[1], a[2], a[3])
	case "divergence_half_angle_m2":
		v, e = DivergenceHalfAngleM2(a[0], a[1], a[2], a[3])
	default:
		raw := strings.Split(input, ";")
		p := modeUint(raw[2])
		if name == "gouy_phase_hermite_gauss" {
			v, e = GouyPhaseHermiteGauss(a[0], a[1], p, modeUint(raw[3]))
		} else {
			v, e = GouyPhaseLaguerreGauss(a[0], a[1], p, modeInt(raw[3]))
		}
	}
	return []T{v}, e
}

func gaussianReplay[T Float](t *testing.T) {
	rows, errs := []int{38, 28, 29, 29, 38, 138}, []int{12, 10, 6, 6, 12, 14}
	if is32[T]() {
		rows, errs = []int{38, 28, 27, 28, 38, 137}, []int{13, 10, 6, 6, 12, 15}
	}
	replayModule(t, gaussianCall[T], "rayleigh_range beam_radius wavefront_curvature gouy_phase divergence_half_angle waist_from_beam", "- - - - - radius,position", rows, errs)
	supplementalReplay[T](t, "data/m2_beam", 442, 58)
}

func TestBeamRadiusGouyPhaseReplay(t *testing.T) {
	gaussianReplay[float64](t)
	gaussianReplay[float32](t)
}

func gaussianProperties[T Float](t *testing.T) {
	check(t, near(must(BeamRadius(T(0.001), T(1.5), T(1.5))), sqrt(T(2))*T(0.001), 4), "radius at range")
	peak := must(WavefrontCurvature(T(1.5), T(1.5)))
	check(t, near(peak, T(1)/3, 4), "curvature peak")
	for _, z := range []T{0, 0.5, 1.5, 2, 1e25} {
		c := must(WavefrontCurvature(T(1.5), z))
		n := must(WavefrontCurvature(T(1.5), -z))
		check(t, near(c, -n, 0) && c <= peak, "odd curvature", z)
	}
	check(t, near(must(GouyPhase(T(1.5), T(1.5))), T(math.Pi/4), 4), "phase at range")
	check(t, near(must(GouyPhase(T(1), T(1e30))), T(math.Pi/2), 4), "far field")
	w, lam, n := T(0.001), T(1e-6), T(1.5)
	check(t, near(must(DivergenceHalfAngle(w, lam, n))*must(RayleighRange(w, lam, n)), w, 8), "divergence times range")
	for _, z := range []T{-3, 0, 0.5, 2} {
		radius := must(BeamRadius(w, T(1.5), z))
		c := must(WavefrontCurvature(T(1.5), z))
		recovered := must(WaistFromBeam(radius, c, T(T(T(T(math.Pi)*T(1.25))*w)*w)/T(1.5), T(1.25)))
		assertValues(t, []T{recovered.Radius, recovered.Position}, []T{w, -z}, 64*eps[T](), 0)
	}
	_, e := RayleighRange(T(0), lam, n)
	check(t, errorMatches(e, "waist_radius"), e)
}

func TestBeamRadiusGouyPhaseProperties(t *testing.T) {
	gaussianProperties[float64](t)
	gaussianProperties[float32](t)
}

func TestBeamRadiusF32AgreesWithF64(t *testing.T) {
	for _, tc := range [][2]string{{"rayleigh_range", "0.001;1e-6;1.5"}, {"beam_radius", "0.001;2;0.5"}, {"wavefront_curvature", "2;0.5"}, {"gouy_phase", "2;0.5"}, {"divergence_half_angle", "0.001;1e-6;1.5"}, {"waist_from_beam", "0.001;0.25;1e-6;1.5"}} {
		assertWidths(t, tc[0], tc[1], gaussianCall[float64], gaussianCall[float32])
	}
}

func modeProperties[T Float](t *testing.T) {
	for _, a := range [][3]T{{1e-3, 1e-6, 1}, {1e-20, 1e-20, 1.5}, {1e10, 1e-10, 2}} {
		r := must(RayleighRangeM2(a[0], a[1], a[2], T(1)))
		d := must(DivergenceHalfAngleM2(a[0], a[1], a[2], T(1)))
		check(t, math.Float64bits(float64(r)) == math.Float64bits(float64(must(RayleighRange(a[0], a[1], a[2])))), "M2 range reduction")
		check(t, math.Float64bits(float64(d)) == math.Float64bits(float64(must(DivergenceHalfAngle(a[0], a[1], a[2])))), "M2 divergence reduction")
	}
	for _, z := range []T{-1e25, -1, T(math.Copysign(0, -1)), 0, 1e-25, 1, 1e20} {
		phase := must(GouyPhase(T(1), z))
		for _, v := range []T{must(GouyPhaseHermiteGauss(T(1), z, 0, 0)), must(GouyPhaseLaguerreGauss(T(1), z, 0, 0))} {
			check(t, math.Float64bits(float64(v)) == math.Float64bits(float64(phase)), "mode reduction", z)
		}
		for p := uint32(0); p <= 20; p++ {
			for l := int32(-20); l <= 20; l++ {
				a := must(GouyPhaseHermiteGauss(T(1), z, 2*p, uint32(math.Abs(float64(l)))))
				b := must(GouyPhaseLaguerreGauss(T(1), z, p, l))
				check(t, math.Float64bits(float64(a)) == math.Float64bits(float64(b)), "mode equivalence", z, p, l)
			}
		}
	}
	phase := atan2(T(1), T(1))
	hg := must(GouyPhaseHermiteGauss(T(1), T(1), math.MaxUint32, math.MaxUint32))
	lg := must(GouyPhaseLaguerreGauss(T(1), T(1), math.MaxUint32, math.MinInt32))
	check(t, near(hg, fromF64[T](8589934591)*phase, 0), "extreme Hermite orders")
	check(t, near(lg, fromF64[T](10737418239)*phase, 0), "extreme Laguerre orders")
	_, e := RayleighRangeM2(T(0), T(math.NaN()), T(0), T(0))
	check(t, errorMatches(e, "waist_radius"), e)
	maxValue := T(math.MaxFloat32)
	if !is32[T]() {
		maxValue = fromF64[T](math.MaxFloat64)
	}
	_, e = RayleighRangeM2(maxValue, T(1), T(1), T(1))
	check(t, errorMatches(e, "NoValue"), e)
	_, e = DivergenceHalfAngleM2(T(1), maxValue, T(1), T(2))
	check(t, errorMatches(e, "NoValue"), e)
}

func TestDivergenceHalfAngleM2GouyPhaseModeReductions(t *testing.T) {
	modeProperties[float64](t)
	modeProperties[float32](t)
}
