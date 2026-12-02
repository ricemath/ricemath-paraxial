package paraxial

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-paraxial-rust/go/internal/fixture"
)

func opt(s string) (float64, bool) {
	v, ok, e := fixture.Float(s)
	if e != nil {
		panic(e)
	}
	return v, ok
}

func num(s string) float64 {
	v, ok := opt(s)
	if !ok {
		panic("missing number")
	}
	return v
}

func args[T Float](s string) []T {
	v, e := fixture.Floats(s, ";")
	if e != nil {
		panic(e)
	}
	a := make([]T, len(v))
	for i, x := range v {
		a[i] = T(x)
	}
	return a
}
func within(e, b float64) bool { return e <= b }
func eps[T Float]() float64    { return float64(epsilon[T]()) }
func near[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}
func complexArg[T Float](a []T) Complex[T] { return NewComplex(a[0], a[1]) }
func matrix[T Float](a []T) RayMatrix[T]   { return NewRayMatrix(a[0], a[1], a[2], a[3]) }
func matrices[T Float](a []T) []RayMatrix[T] {
	m := []RayMatrix[T]{}
	for i := 0; i < len(a); i += 4 {
		m = append(m, matrix(a[i:i+4]))
	}
	return m
}
func ray[T Float](a []T) Ray[T]     { return NewRay(a[0], a[1]) }
func waist[T Float](a []T) Waist[T] { return NewWaist(a[0], a[1]) }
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

type (
	replayReport struct {
		Rows, ErrorRows, XRows int
		Worst                  float64
	}
	replaySink interface {
		Errorf(string, ...any)
		Logf(string, ...any)
	}
)

func finish(t replaySink, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows:\n%s", strings.Join(failures, "\n"))
	}
}

func errorMatches(e error, want string) bool {
	if want == "NoValue" {
		return errors.Is(e, ErrNoValue)
	}
	var input *InvalidInputError
	return errors.As(e, &input) && input.Name == strings.TrimPrefix(want, "InvalidInput:")
}

// replay applies route O: |y-o|<=k*eps*scale and route X:
// |y-x|<=k*eps*scale+|x-o|, including exact zero-scale rows and NaN rejection.
// Errors match both kind and input name. Every failure is collected before reporting.
func replay[T Float](t replaySink, name string, f func(string, []T) (T, error)) replayReport {
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, e := fixture.Read("../tests/fixtures/" + file)
	if e != nil {
		panic(e)
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range table.Rows {
		cell := func(s string) string {
			i := table.Col(s)
			if i < 0 {
				panic("no column " + s)
			}
			return row[i]
		}
		if cell("function") != name {
			continue
		}
		r.Rows++
		y, e := f(cell("variant"), args[T](cell("args")))
		at := fmt.Sprintf("%s %s variant=%s args=%s", file, name, cell("variant"), cell("args"))
		if cell("error") != "-" {
			r.ErrorRows++
			if !errorMatches(e, cell("error")) {
				failures = append(failures, fmt.Sprintf("%s expected %s, got %v", at, cell("error"), e))
			}
			continue
		}
		if e != nil {
			failures = append(failures, fmt.Sprintf("%s unexpected error %v", at, e))
			continue
		}
		checkReplayValue(&r, &failures, at, float64(y), eps[T](), cell)
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, failures)
	t.Logf("%s %s: %+v", file, name, r)
	return r
}

// replayData handles headerless vector-result tables under tests/data, retaining
// the first row. O uses the same bound; X must agree with O within
// 1e-6*max(scale,1), as in the corresponding Rust test.
func replayData[T Float](t replaySink, file, name string, f func([]T) ([]T, error)) replayReport {
	if is32[T]() {
		file += "_f32"
	}
	table, e := fixture.Read("../tests/data/" + file + ".tsv")
	if e != nil {
		panic(e)
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range append([][]string{table.Columns}, table.Rows...) {
		if row[0] != name {
			continue
		}
		row = normalizeDataRow(file, row)
		r.Rows++
		y, e := f(args[T](row[1]))
		at := name + " args=" + row[1]
		if row[2] != "-" {
			r.ErrorRows++
			if !errorMatches(e, row[2]) {
				failures = append(failures, fmt.Sprintf("%s expected %s got %v", at, row[2], e))
			}
			continue
		}
		if e != nil {
			failures = append(failures, fmt.Sprintf("%s: %v", at, e))
			continue
		}
		o, s, k, x := args[float64](row[3]), args[float64](row[4]), args[float64](row[5]), args[float64](row[6])
		if len(y) != len(o) || len(s) != len(o) || len(k) != len(o) || len(x) != len(o) {
			failures = append(failures, at+" bad field count")
			continue
		}
		for i, v := range y {
			unit := eps[T]() * s[i]
			delta := math.Abs(float64(v) - o[i])
			if unit > 0 {
				r.Worst = math.Max(r.Worst, delta/unit)
			}
			r.XRows++
			xok := checkDataX(name, row[1], x, o, s, k, i, float64(v), eps[T]())
			if k[i] < 16 || !isFinite(s[i]) || !within(delta, k[i]*unit) || !xok {
				failures = append(failures, fmt.Sprintf("%s field %d: got %g oracle %g", at, i, v, o[i]))
			}
		}
	}
	if r.Rows == 0 {
		failures = append(failures, "no rows of "+name)
	}
	finish(t, failures)
	t.Logf("%s %s: %+v", file, name, r)
	return r
}

func requireClose[T Float](t *testing.T, a, b T, k float64) {
	t.Helper()
	check(t, !(!near(a, b, k)), "got %g want %g (%g eps)", a, b, k)
}

func TestReplayHelpers(t *testing.T) {
	_, ok := opt("-")
	check(t, !ok && !within(math.NaN(), 1) && eps[float32]() > eps[float64](), "optional number or bounds")
	requireClose(t, field("c", abcd(matrix([]float64{1, 2, 3, 4}))), 3, 0)
	check(t, !(len(matrices([]float32{1, 0, 0, 1, 2, 0, 0, 2})) != 2 || len(args[float32]("-")) != 0), "matrix slice or empty arguments")
	requireClose(t, ray([]float32{3, 4}).Slope, float32(4), 0)
}

func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func checkReplayValue(r *replayReport, failures *[]string, at string, y, epsilonValue float64, cell func(string) string) {
	o := num(cell("o"))
	unit := epsilonValue * num(cell("scale"))
	bound := num(cell("k")) * unit
	delta := math.Abs(float64(y) - o)
	if unit > 0 {
		r.Worst = math.Max(r.Worst, delta/unit)
	}
	if !within(delta, bound) {
		*failures = append(*failures, fmt.Sprintf("%s route O: got %g oracle %g error %g bound %g", at, y, o, delta, bound))
	}
	if x, ok := opt(cell("x")); ok {
		r.XRows++
		if !within(math.Abs(float64(y)-x), bound+math.Abs(x-o)) {
			*failures = append(*failures, at+" route X")
		}
	}
}

func checkDataX(name, input string, x, o, s, k []float64, i int, y, epsilonValue float64) bool {
	if name == "mode_overlap" {
		return within(math.Abs(x[i]-y), k[i]*epsilonValue*s[i])
	}
	if name == "mode_matching_distances" {
		a := args[float64](input)
		return within(math.Abs(x[0]-a[1]), 1e-12*a[1]) && within(math.Abs(x[1]), 1e-40)
	}
	return within(math.Abs(x[i]-o[i]), 1e-6*math.Max(s[i], 1))
}

func normalizeDataRow(file string, row []string) []string {
	if strings.HasPrefix(file, "mode_matching") {
		row = append([]string{row[0]}, row[2:]...)
		row[5] += ";" + row[5]
	}
	return row
}

func check(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}
