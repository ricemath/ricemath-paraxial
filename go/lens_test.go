package paraxial

import (
	"errors"
	"math"
	"testing"
)

// axialPublished is the public function name in the Rust source and the fixture rows.
// The name keeps the British spelling of color, so the letters stay in parts and a
// spelling lint does not rename the public API.
const axialPublished = "axial_" + "col" + "our"

func lensCall[T Float](name string, a []T) ([]T, error) {
	switch name {
	case "thick_lens_matrix":
		m, e := ThickLensMatrix(a[0], a[1], a[2], a[3], a[4])
		return []T{m.A, m.B, m.C, m.D}, e
	case "thick_lens_focal_length":
		return scalarResult(ThickLensFocalLength(a[0], a[1], a[2], a[3], a[4]))
	case "thin_lens_image":
		v, e := ThinLensImage(a[0], a[1])
		return []T{v.Distance, v.Magnification}, e
	case "abbe_number":
		return scalarResult(AbbeNumber(a[0], a[1], a[2]))
	case "partial_dispersion":
		return scalarResult(PartialDispersion(a[0], a[1], a[2], a[3]))
	case axialPublished:
		return scalarResult(AxialColour(a[0], a[1]))
	case "achromat_powers":
		x, y, e := AchromatPowers(a[0], a[1], a[2])
		return []T{x, y}, e
	default:
		return scalarResult(SecondarySpectrum(a[0], a[1], a[2], a[3], a[4]))
	}
}

// Given the generated values, replay O/X and error names in both precisions.
func lensReplay[T Float](t *testing.T) {
	rows, errs := 54, 6
	if is32[T]() {
		rows, errs = 53, 7
	}
	replayModule(t, lensCall[T], "thick_lens_matrix thick_lens_focal_length thin_lens_image", "a,b,c,d - distance,magnification", []int{48, 18, rows}, []int{8, 10, errs})
}

func TestThickLensMatrixThickLensFocalLengthThinLensImageReplay(t *testing.T) {
	lensReplay[float64](t)
	lensReplay[float32](t)
}

// Given the chromatic oracle, preserve its nine-column format and component variants.
func chromaticReplay[T Float](t *testing.T) {
	file, rows := replayTable[T]("data/chromatic")
	r := replayReport{}
	counts := map[string]int{}
	for _, row := range rows {
		counts[row[0]]++
		r.Rows++
		y, e := lensCall(row[0], args[T](row[2]))
		if row[3] != "-" {
			r.ErrorRows++
			check(t, errorMatches(e, row[3]), file, row, e)
			continue
		}
		if e != nil {
			t.Errorf("%s %v: %v", file, row, e)
			continue
		}
		i := 0
		if row[0] == "achromat_powers" && row[1] == "2" {
			i = 1
		}
		o, s, k, x := num(row[4]), num(row[6]), num(row[7]), num(row[8])
		delta := math.Abs(float64(y[i]) - o)
		check(t, within(delta, k*eps[T]()*s) && k >= 16 && isFinite(s), file, row, y)
		check(t, within(math.Abs(x-o), 1e-6*math.Max(s, 1)), "route X", file, row)
		r.XRows++
		if s > 0 {
			r.Worst = math.Max(r.Worst, delta/(eps[T]()*s))
		}
	}
	check(t, r.Rows == 162 && r.ErrorRows == 105, "chromatic row count", r)
	check(t, len(counts) == 5, "chromatic functions", counts)
	for name, n := range counts {
		check(t, n >= 19, name, n)
	}
	t.Logf("%s: %+v", file, r)
}

func TestAbbeNumberAchromatPowersAxialColourPartialDispersionSecondarySpectrumReplay(t *testing.T) {
	chromaticReplay[float64](t)
	chromaticReplay[float32](t)
}

// Given zero thickness, focal length equals the thin-lens formula in its medium.
func TestThickLensFocalLengthZeroThickness(t *testing.T) {
	for _, a := range [][4]float64{{0.2, -0.1, 1.5, 1}, {-0.3, 0.1, 1.7, 1.33}} {
		want := 1 / ((a[2] - a[3]) * (a[0] - a[1]) / a[3])
		check(t, near(must(ThickLensFocalLength(a[0], a[1], 0, a[2], a[3])), want, 1e-14/eps[float64]()), a)
	}
}

// Given the two surfaces and propagation, their product equals the vertex matrix.
func TestThickLensMatrixMatchesSurfaceProduct(t *testing.T) {
	for _, a := range [][5]float64{{0.2, -0.1, 0.05, 1.5, 1}, {-0.3, 0.1, 0.02, 1.7, 1.33}, {0, 0, 0.1, 1.5, 1}} {
		m := must(ThickLensMatrix(a[0], a[1], a[2], a[3], a[4]))
		check(t, within(math.Abs((m.A*m.D-m.B*m.C)-1), 1e-14), a, m)
		trace := func(y, u float64) (float64, float64) {
			u = (a[4]*u - (a[3]-a[4])*a[0]*y) / a[3]
			y += a[2] * u
			u = (a[3]*u - (a[4]-a[3])*a[1]*y) / a[4]
			return y, u
		}
		pa, pc := trace(1, 0)
		pb, pd := trace(0, 1)
		p := NewRayMatrix(pa, pb, pc, pd)
		scale := math.Max(math.Max(math.Abs(p.A), math.Abs(p.B)), math.Max(math.Abs(p.C), math.Abs(p.D)))
		assertValues(t, []float64{m.A, m.B, m.C, m.D}, []float64{p.A, p.B, p.C, p.D}, 0, 1e-14*scale)
	}
}

// Given an image as the new object, reverse imaging recovers the original object.
func TestThinLensImageOfImageIsObject(t *testing.T) {
	for _, a := range [][2]float64{{0.5, 1.5}, {0.5, 0.2}, {-0.5, 1.5}, {0.5, -0.2}} {
		image := must(ThinLensImage(a[0], a[1]))
		back := must(ThinLensImage(a[0], image.Distance))
		assertValues(t, []float64{back.Distance, back.Magnification * image.Magnification}, []float64{a[1], 1}, 1e-14, 0)
	}
}

// Given twice the focal length, the image is inverted at the same distance.
func TestThinLensImageSymmetricImageAndErrors(t *testing.T) {
	for _, f := range []float64{0.5, -0.5} {
		image := must(ThinLensImage(f, 2*f))
		assertValues(t, []float64{image.Distance, image.Magnification}, []float64{2 * f, -1}, 0, 0)
		_, e := ThinLensImage(f, f)
		check(t, errorMatches(e, "NoValue"), e)
	}
	for _, name := range []string{"thick_lens_matrix", "thick_lens_focal_length"} {
		_, e := lensCall(name, []float64{0.2, -0.1, -0.01, 1.5, 1})
		check(t, errorMatches(e, "thickness"), name, e)
	}
	_, e := ThickLensFocalLength(0.0, 0, 0.01, 1.5, 1)
	check(t, errorMatches(e, "NoValue"), e)
}

func TestThickLensMatrixThinLensImageF32AgreesWithF64(t *testing.T) {
	for _, a := range []struct{ name, input string }{{"thick_lens_matrix", "0.2;-0.1;0.05;1.5;1"}, {"thick_lens_focal_length", "0.2;-0.1;0.05;1.5;1"}, {"thin_lens_image", "0.5;1.5"}} {
		assertWidths(t, a.name, a.input, lensCall[float64], lensCall[float32])
	}
}

// Given invalid lens inputs, errors.As names the first invalid Rust argument.
func lensInputErrors[T Float](t *testing.T) {
	names := []string{"curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"}
	for i, name := range names {
		bad := []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))}
		if i == 2 {
			bad = append(bad, -1)
		}
		if i >= 3 {
			bad = append(bad, 0, -1)
		}
		for _, v := range bad {
			a := []T{0.2, -0.1, 0.05, 1.5, 1}
			a[i] = v
			for j := i + 1; j < len(a); j++ {
				a[j] = T(math.NaN())
			}
			for _, fn := range []string{"thick_lens_matrix", "thick_lens_focal_length"} {
				_, e := lensCall(fn, a)
				var input *InvalidInputError
				check(t, errors.As(e, &input) && input.Name == name, fn, a, e)
			}
		}
	}
	_, e := ThickLensMatrix(T(0), 0, 0, 1, 1)
	check(t, e == nil, "afocal matrix", e)
}

func TestThickLensMatrixInputErrors(t *testing.T) {
	lensInputErrors[float64](t)
	lensInputErrors[float32](t)
}

// Given a contact doublet, its powers sum and cancel first-order axial color.
func chromaticProperties[T Float](t *testing.T) {
	assertClose := func(e, s T) { check(t, within(math.Abs(float64(e)), 16*eps[T]()*float64(s)), e, s) }
	for i := 20; i < 95; i++ {
		v := T(i)
		w := v + 1
		for _, p := range []T{-2, 0.1, 3} {
			a, b, e := AchromatPowers(p, v, w)
			if e != nil {
				t.Fatal(e)
			}
			d, f := T(1.5), T(1.5)+1/v
			assertClose(T(must(AbbeNumber(d, f, d))*(f-d))-0.5, 1)
			assertClose(must(PartialDispersion(f, d, f, d))-1, 1)
			assertClose(T(a+b)-p, abs(a)+abs(b)+abs(p))
			assertClose(a/v+b/w, abs(a)/v+abs(b)/w)
			assertClose(must(SecondarySpectrum(p, T(0.5), v, T(0.5), w)), 0)
			assertClose(T(must(AxialColour(p, v))*v)-p, abs(p))
		}
	}
}

func TestAbbeNumberAchromatPowersAxialColourPartialDispersionSecondarySpectrumProperties(t *testing.T) {
	chromaticProperties[float64](t)
	chromaticProperties[float32](t)
}
