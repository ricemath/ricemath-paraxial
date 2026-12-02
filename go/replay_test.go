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
func (f *replayFailures) require(ok bool, format string, a ...any) {
	if !ok {
		f.Errorf(format, a...)
	}
}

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
		if c[2] != "-" {
			r.ErrorRows++
			failures.require(errorMatches(e, c[2]), "%s expected %s got %v", at, c[2], e)
		} else if e != nil {
			failures.require(false, "%s unexpected error %v", at, e)
		} else {
			if variants != "" {
				y = []T{y[slices.Index(strings.Split(variants, ","), c[0])]}
			}
			o, s, k, x := args[float64](c[3]), args[float64](c[4]), args[float64](c[5]), args[float64](c[6])
			for i, v := range y {
				unit, delta := eps[T]()*s[i], math.Abs(float64(v)-o[i])
				if unit > 0 {
					r.Worst = math.Max(r.Worst, delta/unit)
				}
				bound := k[i%len(k)] * unit
				ok := within(delta, bound) && (!strings.HasPrefix(file, "data/") || (k[i%len(k)] >= 16 && isFinite(s[i])))
				if len(x) > 0 {
					r.XRows++
					ok = replayX(file, name, c[1], x, o, s, i, float64(v), bound) && ok
				}
				failures.require(ok, "%s field %d got %g oracle %g bound %g (O/X)", at, i, v, o[i], bound)
			}
			failures.require(len(y) == len(o), "%s bad field count", at)
		}
	}
	failures.require(r.Rows > 0, "no rows of %s", name)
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

func check(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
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
	check(t, !present && !within(math.NaN(), 1) && eps[float32]() > eps[float64](), "numeric helpers")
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
