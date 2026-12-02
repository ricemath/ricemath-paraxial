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





