package paraxial

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-paraxial-rust/go/internal/fixture"
)

func opt(s string) (float64, bool) { v, ok, e := fixture.Float(s); return must(v, e), ok }
func num(s string) float64         { v, _ := opt(s); return v }
func mapped[A, B any](a []A, f func(A) B) []B {
	b := make([]B, len(a))
	for i, v := range a {
		b[i] = f(v)
	}
	return b
}
func args[T Float](s string) []T { return mapped(must(fixture.Floats(s, ";")), fromF64[T]) }
func within(e, b float64) bool   { return e <= b }
func eps[T Float]() float64      { return float64(epsilon[T]()) }
func near[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}
func complexArg[T Float](a []T) Complex[T] { return NewComplex(a[0], a[1]) }
func matrix[T Float](a []T) RayMatrix[T]   { return NewRayMatrix(a[0], a[1], a[2], a[3]) }
func ray[T Float](a []T) Ray[T]            { return NewRay(a[0], a[1]) }
func waist[T Float](a []T) Waist[T]        { return NewWaist(a[0], a[1]) }
func matrices[T Float](a []T) []RayMatrix[T] {
	m := make([]RayMatrix[T], (len(a)+3)/4)
	for i := range m {
		m[i] = matrix(a[i*4:])
	}
	return m
}

func abcd[T Float](m RayMatrix[T]) map[string]T {
	return map[string]T{"a": m.A, "b": m.B, "c": m.C, "d": m.D}
}

func field[T Float](v string, f map[string]T) T {
	x, ok := f[v]
	if !ok {
		panic("no field " + v)
	}
	return x
}

type replayReport struct {
	Rows, ErrorRows, XRows int
	Worst                  float64
}
type replaySink interface {
	Errorf(string, ...any)
	Logf(string, ...any)
}
type replayFailures []string

func (f *replayFailures) Errorf(format string, a ...any) { *f = append(*f, fmt.Sprintf(format, a...)) }
func (*replayFailures) Logf(string, ...any)              {}
func finish(t replaySink, f replayFailures) {
	if len(f) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(f, "\n"))
	}
}

func errorMatches(e error, want string) bool {
	var input *InvalidInputError
	if want != "NoValue" {
		want = "InvalidInput:" + strings.TrimPrefix(want, "InvalidInput:")
	}
	return (want == "NoValue" && errors.Is(e, ErrNoValue)) || (strings.HasPrefix(want, "InvalidInput:") && errors.As(e, &input) && input.Name == strings.TrimPrefix(want, "InvalidInput:"))
}

// replay checks O: |y-o|<=k*eps*scale (exact when scale is zero).
// X uses bound+|x-o| for values.tsv; data files retain their independent checks.
// Arguments round to T; errors match kind and input name; all failures accumulate.
func replay[T Float](t replaySink, file, name, variants string, f func([]T) ([]T, error)) replayReport {
	file, rows := replayTable[T](file)
	r, failures := replayReport{}, replayFailures{}
	for _, row := range rows {
		if row[0] != name {
			continue
		}
		c := append([]string{"-"}, row[1:]...)
		switch {
		case strings.HasPrefix(file, "fixtures/"):
			c = []string{row[1], row[2], row[3], row[4], row[6], row[7], row[8]}
		case strings.Contains(file, "mode_matching"):
			c = append([]string{"-"}, row[2:]...)
		}
		r.Rows++
		y, e := f(args[T](c[1]))
		at := fmt.Sprintf("%s %s variant=%s args=%s", file, name, c[0], c[1])
		switch {
		case c[2] != "-":
			r.ErrorRows++
			check(&failures, errorMatches(e, c[2]), "%s expected %s got %v", at, c[2], e)
		case e != nil:
			check(&failures, false, "%s unexpected error %v", at, e)
		default:
			if variants != "" {
				y = []T{y[slices.Index(strings.Split(variants, ","), c[0])]}
			}
			o, s, k, x := args[float64](c[3]), args[float64](c[4]), args[float64](c[5]), args[float64](c[6])
			if len(y) != len(o) {
				check(&failures, false, "bad field count", at)
				continue
			}
			for i, v := range y {
				unit, delta, bound := eps[T]()*s[i], math.Abs(float64(v)-o[i]), k[i%len(k)]*(eps[T]()*s[i])
				if unit > 0 {
					r.Worst = math.Max(r.Worst, delta/unit)
				}
				ok := within(delta, bound) && (!strings.HasPrefix(file, "data/") || (k[i%len(k)] >= 16 && isFinite(s[i])))
				if len(x) > 0 {
					r.XRows++
					ok = replayX(file, name, c[1], x, o, s, i, float64(v), bound) && ok
				}
				check(&failures, ok, "%s field %d got %g oracle %g bound %g (O/X)", at, i, v, o[i], bound)
			}
		}
	}
	check(&failures, r.Rows > 0, "no rows of %s", name)
	finish(t, failures)
	t.Logf("%s %s: %+v", file, name, r)
	return r
}

func replayX(file, name, input string, x, o, s []float64, i int, y, bound float64) bool {
	switch {
	case strings.HasPrefix(file, "fixtures/"):
		return within(math.Abs(y-x[i]), bound+math.Abs(x[i]-o[i]))
	case name == "mode_overlap":
		return within(math.Abs(y-x[i]), bound)
	case name == "mode_matching_distances":
		a := args[float64](input)
		return within(math.Abs(x[0]-a[1]), 1e-12*a[1]) && within(math.Abs(x[1]), 1e-40)
	default:
		return within(math.Abs(x[i]-o[i]), 1e-6*math.Max(s[i], 1))
	}
}

func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func check(t replaySink, ok bool, detail ...any) {
	if !ok {
		t.Errorf("%v", detail)
	}
}

func replayModule[T Float](t *testing.T, call func(string, []T) ([]T, error), names, variants string, rows, errors []int) {
	for i, name := range strings.Fields(names) {
		file, fields := "fixtures/values", strings.Fields(variants)[i]
		if strings.Contains(fields, "/") {
			file, fields = fields, ""
		}
		r := replay(t, file, name, fields, func(a []T) ([]T, error) { return call(name, a) })
		check(t, r.Rows == rows[i] && r.ErrorRows == errors[i], name, r)
	}
}

func assertValues[T Float](t *testing.T, got, want []T, relative, absolute float64) {
	t.Helper()
	check(t, len(got) == len(want), "field count")
	for i, v := range got {
		check(t, within(math.Abs(float64(v)-float64(want[i])), relative*math.Abs(float64(want[i]))+absolute), i, got, want)
	}
}

func assertWidths(t *testing.T, name, input string, f64 func(string, []float64) ([]float64, error), f32 func(string, []float32) ([]float32, error)) {
	assertValues(t, mapped(must(f32(name, args[float32](input))), toF64[float32]), must(f64(name, args[float64](input))), 1e-5, 0)
}

func TestReplayHelpers(t *testing.T) {
	_, present := opt("-")
	check(t, !present && within(num("1.5"), 2) && !within(math.NaN(), 1) && eps[float32]() > eps[float64](), "numeric helpers")
	check(t, near(field("c", abcd(matrix([]float64{1, 2, 3, 4}))), 3, 0) && len(matrices([]float32{1, 0, 0, 1, 2, 0, 0, 2})) == 2 && len(args[float32]("-")) == 0 && near(ray([]float32{3, 4}).Slope, float32(4), 0), "structured helpers")
}

func replayTable[T Float](file string) (string, [][]string) {
	if is32[T]() {
		file += "_f32"
	}
	table := must(fixture.Read("../tests/" + file + ".tsv"))
	rows := table.Rows
	if strings.HasPrefix(file, "data/") {
		rows = append([][]string{table.Columns}, rows...)
	}
	return file, rows
}

func each[T any](values []T, f func(T)) {
	for _, v := range values {
		f(v)
	}
}

// errorCalls routes each fixture function with error rows to its module dispatcher.
var errorCalls = map[string]string{
	"transform_q": "beam", "waist_after_system": "beam",
	"cardinal_points": "cardinal",
	"g_parameter":     "cavity", "cavity_waist": "cavity", "mirror_spot_radii": "cavity", "gouy_phase_one_pass": "cavity",
	"rayleigh_range": "gaussian", "beam_radius": "gaussian", "wavefront_curvature": "gaussian", "gouy_phase": "gaussian",
	"divergence_half_angle": "gaussian", "waist_from_beam": "gaussian",
	"thick_lens_matrix": "lens", "thick_lens_focal_length": "lens", "thin_lens_image": "lens",
	"propagation": "matrix", "thin_lens": "matrix", "curved_mirror": "matrix", "curved_interface": "matrix",
	"compose": "matrix", "system_matrix": "matrix", "trace_ray": "matrix", "determinant": "matrix",
	"surface_seidel": "seidel",
}

func errorCall[T Float](module string) func(string, []T) ([]T, error) {
	return map[string]func(string, []T) ([]T, error){
		"beam": beamCall[T], "cardinal": cardinalCall[T], "cavity": cavityCall[T], "gaussian": gaussianCall[T],
		"lens": lensCall[T], "matrix": matrixCall[T], "seidel": seidelCall[T],
	}[module]
}

// errorRowCheck checks one error row: the concrete type, the reported input (the first input
// that fails in the validation order of the oracle), a reason and the display text.
func errorRowCheck(e error, want string) string {
	var input *InvalidInputError
	var none *NoValueError
	switch {
	case want == "NoValue":
		if !errors.As(e, &none) || errors.Is(e, ErrInvalidInput) {
			return fmt.Sprintf("want NoValueError, got %T %v", e, e)
		}
		if none.Reason == "" || e.Error() != "no value: "+none.Reason {
			return fmt.Sprintf("no-value reason %q, text %q", none.Reason, e.Error())
		}
	case strings.HasPrefix(want, "InvalidInput:"):
		if !errors.As(e, &input) || errors.Is(e, ErrNoValue) {
			return fmt.Sprintf("want InvalidInputError, got %T %v", e, e)
		}
		if name := strings.TrimPrefix(want, "InvalidInput:"); input.Name != name {
			return fmt.Sprintf("validation order: reported %q, fixture %q", input.Name, name)
		}
		if input.Reason == "" || e.Error() != "invalid input "+input.Name+": "+input.Reason {
			return fmt.Sprintf("invalid-input reason %q, text %q", input.Reason, e.Error())
		}
	default:
		return "unknown fixture error " + want
	}
	return ""
}

// errorReplay checks every error row of the fixture stream, one call each.
func errorReplay[T Float](t replaySink) int {
	file, rows := replayTable[T]("fixtures/values")
	failures, count := replayFailures{}, 0
	for _, row := range rows {
		if row[3] == "-" {
			continue
		}
		count++
		module, ok := errorCalls[row[0]]
		if !ok {
			check(&failures, false, file, row[0], "error row of a function with no error route")
			continue
		}
		_, e := errorCall[T](module)(row[0], args[T](row[2]))
		if e == nil {
			check(&failures, false, file, row[0], row[2], "no error, fixture", row[3])
			continue
		}
		if msg := errorRowCheck(e, row[3]); msg != "" {
			check(&failures, false, file, row[0], row[2], msg)
		}
		_, again := errorCall[T](module)(row[0], args[T](row[2]))
		check(&failures, again != nil && again.Error() == e.Error(), file, row[0], row[2], "error differs on a second call")
	}
	check(&failures, count > 0, file, "no error rows")
	finish(t, failures)
	return count
}

func TestReplayErrorRowsReasonAndOrder(t *testing.T) {
	t.Logf("error rows f64 %d, f32 %d", errorReplay[float64](t), errorReplay[float32](t))
}

func TestErrorRowCheckRejectsWrongReasonOrOrder(t *testing.T) {
	for _, c := range []struct {
		e    error
		want string
		ok   bool
	}{
		{&InvalidInputError{Name: "length", Reason: "must be finite"}, "InvalidInput:length", true},
		{&InvalidInputError{Name: "curvature", Reason: "must be finite"}, "InvalidInput:length", false},
		{&InvalidInputError{Name: "length"}, "InvalidInput:length", false},
		{&NoValueError{Reason: "no image"}, "NoValue", true},
		{&NoValueError{}, "NoValue", false},
		{&NoValueError{Reason: "x"}, "InvalidInput:length", false},
		{&InvalidInputError{Name: "length", Reason: "x"}, "NoValue", false},
		{ErrNoValue, "NoValue", false},
		{&NoValueError{Reason: "x"}, "Other", false},
	} {
		check(t, (errorRowCheck(c.e, c.want) == "") == c.ok, c.e, c.want)
	}
}
