package paraxial

import (
	"errors"
	"io/fs"
	"math"
	"reflect"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func seidelValues[T Float](s SeidelSums[T]) []T {
	return []T{s.Spherical, s.Coma, s.Astigmatism, s.Petzval, s.Distortion}
}

func seidelSums[T Float](a []T) SeidelSums[T] {
	return SeidelSums[T]{Spherical: a[0], Coma: a[1], Astigmatism: a[2], Petzval: a[3], Distortion: a[4]}
}
func seidelResult[T Float](s SeidelSums[T], e error) ([]T, error) { return seidelValues(s), e }
func seidelCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "best_form_shape":
		return scalarResult(BestFormShape(a[0], a[1]))
	case "surface_seidel":
		return seidelResult(SurfaceSeidel(a[0], a[1], a[2], ray(a[3:]), ray(a[5:])))
	default:
		return seidelResult(ThinLensSeidel(a[0], a[1], a[2], a[3], a[4], a[5]))
	}
}

func systemSeidelCall[T Float](name, input string) ([]T, error) {
	a := mapped(strings.Split(input, ";"), func(g string) []T {
		if g == "" {
			return nil
		}
		return args[T](strings.ReplaceAll(g, ",", ";"))
	})
	if name == "system_seidel" {
		return seidelResult(SystemSeidel(a[0], a[1], a[2], ray(a[3]), ray(a[4])))
	}
	return seidelResult(StopShiftSeidel(seidelSums(a[0]), a[1][0]))
}

// Given generated system/thin-lens tables, when replayed, check O, X, errors and surface route P.
func seidelDataReplay[T Float](t *testing.T, file string, expected, expectedErrors int) {
	file, rows := replayTable[T](file)
	r, counts := replayReport{}, map[string]int{}
	for _, row := range rows {
		r.Rows++
		counts[row[0]]++
		var y []T
		var e error
		if strings.Contains(file, "system_seidel") {
			y, e = systemSeidelCall[T](row[0], row[2])
		} else {
			y, e = seidelCall(row[0], args[T](row[2]))
		}
		if row[3] != "-" {
			r.ErrorRows++
			check(t, errorMatches(e, row[3]), file, row, e)
			continue
		}
		if e != nil {
			t.Errorf("%s %v: %v", file, row, e)
			continue
		}
		i := max(0, slices.Index(strings.Split("spherical,coma,astigmatism,petzval,distortion", ","), row[1]))
		o, scale, k, x := num(row[4]), num(row[6]), num(row[7]), num(row[8])
		delta := math.Abs(float64(y[i]) - o)
		check(t, within(delta, k*eps[T]()*scale), file, row, y)
		check(t, within(math.Abs(x-o), 1e-6*math.Max(scale, 1)), "route X", file, row)
		r.XRows++
		if scale > 0 {
			r.Worst = math.Max(r.Worst, delta/(eps[T]()*scale))
		}
		if row[0] == "thin_lens_seidel" {
			a := args[T](row[2])
			p, n, shape, pos, h, lag := a[0], a[1], a[2], a[3], a[4], a[5]
			d := p / (n - 1)
			s := must(SystemSeidel([]T{(shape + 1) * d * T(0.5), (shape - 1) * d * T(0.5)}, []T{1, n, 1}, []T{0}, NewRay(h, h*p*(1+pos)*T(0.5)), NewRay(T(0), lag/h)))
			check(t, within(math.Abs(float64(seidelValues(s)[i])-o), k*eps[T]()*num(row[9])), "surface route P", file, row, s)
		}
	}
	check(t, r.Rows == expected && r.ErrorRows == expectedErrors, "row counts", file, r)
	check(t, len(counts) == 2, "function counts", counts)
	t.Logf("%s: %+v", file, r)
}

// Given both precisions, when replayed and checked, all Seidel contracts hold.
func TestSurfaceSeidelSystemSeidelStopShiftSeidelThinLensSeidelBestFormShape(t *testing.T) {
	seidelTests[float64](t)
	seidelTests[float32](t)
}

func seidelTests[T Float](t *testing.T) {
	replayModule(t, seidelCall[T], "surface_seidel", "spherical,coma,astigmatism,petzval,distortion", []int{184}, []int{9})
	seidelDataReplay[T](t, "data/system_seidel", 199, 19)
	seidelDataReplay[T](t, "data/thin_lens_seidel", 758, 34)
	surfaceSeidelErrors[T](t)
	systemSeidelProperties[T](t)
	stationarySeidel[T](t)
}

// Given equal indices, a flat surface or a chief through center, when summed, the respective terms vanish.
func TestSurfaceSeidelZeroProperties(t *testing.T) {
	marginal, chief := NewRay(0.02, -0.03), NewRay(0.01, 0.04)
	for _, c := range []float64{-4, 0, 2} {
		assertValues(t, seidelValues(must(SurfaceSeidel(c, 1.5, 1.5, marginal, chief))), make([]float64, 5), 0, 0)
		s := must(SurfaceSeidel(c, 1, 1.5, marginal, NewRay(0.015, -0.015*c)))
		assertValues(t, []float64{s.Coma, s.Astigmatism, s.Distortion}, []float64{0, 0, 0}, 0, 0)
		s = must(SurfaceSeidel(c, 1, 1.5, marginal, chief))
		e := (chief.Height*c + chief.Slope) / (marginal.Height*c + marginal.Slope)
		assertValues(t, []float64{s.Coma, s.Astigmatism}, []float64{e * s.Spherical, e * e * s.Spherical}, 1e-13, 0)
	}
	check(t, abs(must(SurfaceSeidel(0, 1, 1.5, marginal, chief)).Petzval) <= 0, "flat Petzval")
	s := must(SurfaceSeidel(2, 1, 1.5, NewRay(0.02, -0.04), chief))
	check(t, isFinite(s.Distortion) && abs(s.Distortion) > 0 && abs(s.Spherical) <= 0, "marginal through center", s)
	assertWidths(t, "surface_seidel", "2;1;1.5;0.02;-0.03;0.01;0.04", seidelCall[float64], seidelCall[float32])
}

// Given two thin-lens surfaces, when traced, sums stay finite and Petzval follows the Lagrange invariant.
func TestSurfaceSeidelThinLensPetzval(t *testing.T) {
	marginal, chief := NewRay(0.02, -0.03), NewRay(0.01, 0.04)
	for _, c := range [][2]float64{{2, -3}, {-2, 3}, {0, -4}} {
		first := must(SurfaceSeidel(c[0], 1, 1.5, marginal, chief))
		m := must(CurvedInterface(c[0], 1, 1.5))
		mr, cr := must(TraceRay(m, marginal)), must(TraceRay(m, chief))
		second := must(SurfaceSeidel(c[1], 1.5, 1, mr, cr))
		for i, v := range seidelValues(first) {
			check(t, isFinite(v+seidelValues(second)[i]), "finite sum")
		}
		lag := marginal.Height*(chief.Height*c[0]+chief.Slope) - chief.Height*(marginal.Height*c[0]+marginal.Slope)
		lag2 := 1.5 * (mr.Height*(cr.Height*c[1]+cr.Slope) - cr.Height*(mr.Height*c[1]+mr.Slope))
		assertValues(t, []float64{lag2, first.Petzval + second.Petzval}, []float64{lag, lag * lag * 0.5 * (c[0] - c[1]) / 1.5}, 1e-13, 0)
	}
}

// Given multiple invalid inputs, when called, errors.As identifies the first Rust argument for either precision.
func surfaceSeidelErrors[T Float](t *testing.T) {
	for i, name := range []string{"curvature", "index_before", "index_after", "marginal", "marginal", "chief", "chief"} {
		for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
			a := []T{2, 1, 1.5, 0.02, -0.03, 0.01, 0.04}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, e := seidelCall("surface_seidel", a)
			var input *InvalidInputError
			check(t, errors.As(e, &input) && input.Name == name, name, a, e)
		}
	}
	for _, i := range []int{1, 2} {
		for _, bad := range []T{0, -1} {
			a := []T{2, 1, 1.5, 0.02, -0.03, 0.01, 0.04}
			a[i] = bad
			_, e := seidelCall("surface_seidel", a)
			check(t, errorMatches(e, []string{"", "index_before", "index_after"}[i]), e)
		}
	}
	huge := T(math.MaxFloat32)
	if !is32[T]() {
		huge = fromF64[T](math.MaxFloat64)
	}
	_, e := SurfaceSeidel(huge, T(1), T(1.5), NewRay(T(0.02), T(-0.03)), NewRay(T(0.02), T(-0.03)))
	var noValue *NoValueError
	check(t, errors.As(e, &noValue), "overflow", e)
}

// Given one surface, when summed then shifted and shifted back, recover the surface sums.
func systemSeidelProperties[T Float](t *testing.T) {
	marginal, chief := NewRay(T(1), T(0.01)), NewRay(T(0.4), T(-0.1))
	s := must(SystemSeidel([]T{0.02}, []T{1, 1.5}, nil, marginal, chief))
	assertValues(t, seidelValues(s), seidelValues(must(SurfaceSeidel(T(0.02), 1, 1.5, marginal, chief))), 0, 0)
	scale := 0.0
	for _, v := range seidelValues(s) {
		scale += math.Abs(float64(v))
	}
	for _, e := range []T{-2, -0.5, 0, 0.3, 1} {
		restored := must(StopShiftSeidel(must(StopShiftSeidel(s, e)), -e))
		assertValues(t, seidelValues(restored), seidelValues(s), 0, 128*eps[T]()*scale)
		shiftedChief := NewRay(T(e*marginal.Height)+chief.Height, T(e*marginal.Slope)+chief.Slope)
		direct := must(SystemSeidel([]T{0.02}, []T{1, 1.5}, nil, marginal, shiftedChief))
		assertValues(t, seidelValues(must(StopShiftSeidel(s, e))), seidelValues(direct), 0, 128*eps[T]()*scale)
	}
}

// Given either power sign, when shape is prescribed, the spherical derivative vanishes and symmetric shapes agree.
func stationarySeidel[T Float](t *testing.T) {
	z := must(ThinLensSeidel(T(1), 1.5, 2, -1, 0, 1))
	assertValues(t, []T{z.Spherical, z.Coma, z.Astigmatism}, []T{0, 0, 1}, 0, 0)
	axial := must(ThinLensSeidel(T(-1), 1.5, 2, -1, 1, 0))
	assertValues(t, []T{axial.Coma, axial.Astigmatism}, []T{0, 0}, 0, 0)
	for _, n := range []float64{1.4, 1.5, 1.9} {
		for _, y := range []float64{-2, 0, 2} {
			x := must(BestFormShape(T(n), T(y)))
			derivative := T(2*(n+2)/(n*(n-1)*(n-1)))*x + T(4*(n+1)*y/(n*(n-1)))
			check(t, math.Abs(float64(derivative)) <= 128*eps[T](), n, y, x, derivative)
			for _, p := range []T{-0.1, 0.1} {
				left := must(ThinLensSeidel(p, T(n), x-0.5, T(y), 1, 0.1))
				right := must(ThinLensSeidel(p, T(n), x+0.5, T(y), 1, 0.1))
				check(t, math.Abs(float64(left.Spherical-right.Spherical)) <= 128*eps[T](), left, right)
			}
		}
	}
}

// pendingGo lists each Rust function with uncertain numbers (the `_u` and `_propagate` forms) that Go does
// not have yet. The Go row for uncertain numbers empties it. The test fails when a Rust function is missing
// in Go and not in this list, and also when a name here has a Go function or is no longer in Rust.
var pendingGo = map[string]bool{
	"rayleigh_range_u":                    true,
	"rayleigh_range_propagate":            true,
	"beam_radius_u":                       true,
	"beam_radius_propagate":               true,
	"wavefront_curvature_u":               true,
	"wavefront_curvature_propagate":       true,
	"gouy_phase_u":                        true,
	"gouy_phase_propagate":                true,
	"divergence_half_angle_u":             true,
	"divergence_half_angle_propagate":     true,
	"waist_from_beam_u":                   true,
	"waist_from_beam_propagate":           true,
	"rayleigh_range_m2_u":                 true,
	"rayleigh_range_m2_propagate":         true,
	"divergence_half_angle_m2_u":          true,
	"divergence_half_angle_m2_propagate":  true,
	"gouy_phase_hermite_gauss_u":          true,
	"gouy_phase_hermite_gauss_propagate":  true,
	"gouy_phase_laguerre_gauss_u":         true,
	"gouy_phase_laguerre_gauss_propagate": true,
	"thick_lens_matrix_u":                 true,
	"thick_lens_matrix_propagate":         true,
	"thick_lens_focal_length_u":           true,
	"thick_lens_focal_length_propagate":   true,
	"thin_lens_image_u":                   true,
	"thin_lens_image_propagate":           true,
	"abbe_number_u":                       true,
	"abbe_number_propagate":               true,
	"partial_dispersion_u":                true,
	"partial_dispersion_propagate":        true,
	"axial_colour_u":                      true,
	"axial_colour_propagate":              true,
	"achromat_powers_u":                   true,
	"achromat_powers_propagate":           true,
	"propagation_u":                       true,
	"propagation_propagate":               true,
	"thin_lens_u":                         true,
	"thin_lens_propagate":                 true,
	"curved_mirror_u":                     true,
	"curved_mirror_propagate":             true,
	"curved_interface_u":                  true,
	"curved_interface_propagate":          true,
	"grin_medium_u":                       true,
	"grin_medium_propagate":               true,
	"real_refract_u":                      true,
	"real_refract_propagate":              true,
	"real_transfer_u":                     true,
	"real_transfer_propagate":             true,
	"secondary_spectrum_u":                true,
	"secondary_spectrum_propagate":        true,
	"surface_seidel_u":                    true,
	"surface_seidel_propagate":            true,
	"stop_shift_seidel_u":                 true,
	"stop_shift_seidel_propagate":         true,
	"thin_lens_seidel_u":                  true,
	"thin_lens_seidel_propagate":          true,
	"best_form_shape_u":                   true,
	"best_form_shape_propagate":           true,
}

// Given all public Rust modules, when scanned before cfg(test), every free function has an explicit Go function value.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"transform_q": TransformQ[float64], "waist_after_system": WaistAfterSystem[float64], "mode_overlap": ModeOverlap[float64], "mode_matching_distances": ModeMatchingDistances[float64],
		"cardinal_points": NewCardinalPoints[float64], "system_image": SystemImage[float64], "matrix_from_cardinal": MatrixFromCardinal[float64], "g_parameter": GParameter[float64],
		"cavity_waist": CavityWaist[float64], "mirror_spot_radii": MirrorSpotRadii[float64], "gouy_phase_one_pass": GouyPhaseOnePass[float64], "round_trip_stability": RoundTripStability[float64],
		"round_trip_q": RoundTripQ[float64], "round_trip_gouy": RoundTripGouy[float64], "rayleigh_range": RayleighRange[float64], "beam_radius": BeamRadius[float64],
		"wavefront_curvature": WavefrontCurvature[float64], "gouy_phase": GouyPhase[float64], "divergence_half_angle": DivergenceHalfAngle[float64], "waist_from_beam": WaistFromBeam[float64],
		"rayleigh_range_m2": RayleighRangeM2[float64], "divergence_half_angle_m2": DivergenceHalfAngleM2[float64], "gouy_phase_hermite_gauss": GouyPhaseHermiteGauss[float64], "gouy_phase_laguerre_gauss": GouyPhaseLaguerreGauss[float64],
		"thick_lens_matrix": ThickLensMatrix[float64], "thick_lens_focal_length": ThickLensFocalLength[float64], "thin_lens_image": ThinLensImage[float64], "abbe_number": AbbeNumber[float64],
		"partial_dispersion": PartialDispersion[float64], axialPublished: AxialColour[float64], "achromat_powers": AchromatPowers[float64], "secondary_spectrum": SecondarySpectrum[float64],
		"propagation": Propagation[float64], "thin_lens": ThinLens[float64], "curved_mirror": CurvedMirror[float64], "curved_interface": CurvedInterface[float64],
		"compose": Compose[float64], "grin_medium": GrinMedium[float64], "matrix_power": MatrixPower[float64], "system_matrix": SystemMatrix[float64],
		"trace_ray": TraceRay[float64], "real_refract": RealRefract[float64], "real_transfer": RealTransfer[float64], "determinant": Determinant[float64],
		"surface_seidel": SurfaceSeidel[float64], "system_seidel": SystemSeidel[float64], "stop_shift_seidel": StopShiftSeidel[float64], "thin_lens_seidel": ThinLensSeidel[float64],
		"best_form_shape": BestFormShape[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"beam", "cardinal", "cavity", "gaussian", "gaussian_u", "gaussian_u2", "lens", "lens_u", "matrix", "matrix_u", "seidel", "seidel_u"} {
		source := strings.SplitN(string(must(fs.ReadFile(repoDir(t, "src"), module+".rs"))), "#[cfg(test)]", 2)[0]
		for _, m := range pattern.FindAllStringSubmatch(source, -1) {
			names[m[1]] = true
		}
	}
	check(t, len(names)-len(pendingGo) == 49 && len(ports) == 49, "public function count", len(names), len(pendingGo), len(ports))
	for name := range names {
		f, ok := ports[name]
		if pendingGo[name] {
			check(t, !ok, "pendingGo name has a Go function", name)
			continue
		}
		check(t, ok && reflect.TypeOf(f).Kind() == reflect.Func, "missing Go function", name)
	}
	for name := range pendingGo {
		check(t, names[name], "pendingGo name is not in Rust", name)
	}
	for name := range ports {
		check(t, names[name], "extra Go mapping", name)
	}
}
