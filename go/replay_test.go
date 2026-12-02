package paraxial

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strconv"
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

func num(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func args[T Float](s string) []T {
	v := must(fixture.Floats(s, ";"))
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
	if !ok && v != "-" {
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

// replay checks O: |y-o|<=k*eps*scale (exact for zero scale), and
// X: |y-x|<=k*eps*scale+|x-o|. The callback receives rounded T arguments.
func replay[T Float](t replaySink, name string, f func(string, []T) (T, error)) replayReport {
	return replayFile(t, "fixtures/values", name, func(v string, a []T) ([]T, error) { y, e := f(v, a); return []T{y}, e })
}
func replayData[T Float](t replaySink, file, name string, f func([]T) ([]T, error)) replayReport {
	return replayFile(t, "data/"+file, name, func(_ string, a []T) ([]T, error) { return f(a) })
}
func replayFile[T Float](t replaySink, file, name string, f func(string, []T) ([]T, error)) replayReport {
	if is32[T]() {
		file += "_f32"
	}
	table := must(fixture.Read("../tests/" + file + ".tsv"))
	rows := table.Rows
	vector := strings.HasPrefix(file, "data/")
	if vector {
		rows = append([][]string{table.Columns}, rows...)
	}
	r := replayReport{}
	failures := []string{}
	for _, row := range rows {
		if row[0] != name {
			continue
		}
		// Canonical layout: variant,args,error,o,scale,k,x. Data tables have no header.
		var c []string
		if vector {
			if strings.Contains(file, "mode_matching") {
				row = append([]string{row[0]}, row[2:]...)
			}
			c = append([]string{"-"}, row[1:]...)
		} else {
			c = []string{row[1], row[2], row[3], row[4], row[6], row[7], row[8]}
		}
		r.Rows++
		y, e := f(c[0], args[T](c[1]))
		at := fmt.Sprintf("%s %s variant=%s args=%s", file, name, c[0], c[1])
		switch {
		case c[2] != "-":
			r.ErrorRows++
			if !errorMatches(e, c[2]) {
				failures = append(failures, fmt.Sprintf("%s expected %s got %v", at, c[2], e))
			}
		case e != nil:
			failures = append(failures, fmt.Sprintf("%s unexpected error %v", at, e))
		default:
			o, s, k := args[float64](c[3]), args[float64](c[4]), args[float64](c[5])
			if len(y) != len(o) || len(s) != len(o) || (len(k) != 1 && len(k) != len(o)) {
				failures = append(failures, at+" bad field count")
				continue
			}
			for i, v := range y {
				unit, delta := eps[T]()*s[i], math.Abs(float64(v)-o[i])
				if unit > 0 {
					r.Worst = math.Max(r.Worst, delta/unit)
				}
				valid := within(delta, k[i%len(k)]*unit)
				if c[6] != "-" {
					r.XRows++
					x := args[float64](c[6])
					if vector {
						valid = valid && k[i%len(k)] >= 16 && isFinite(s[i]) && checkDataX(name, c[1], x, o, s, k, i, float64(v), eps[T]())
					} else {
						valid = valid && within(math.Abs(float64(v)-x[i]), k[i%len(k)]*unit+math.Abs(x[i]-o[i]))
					}
				}
				if !valid {
					failures = append(failures, fmt.Sprintf("%s field %d got %g oracle %g bound %g", at, i, v, o[i], k[i%len(k)]*unit))
				}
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
func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}

func checkDataX(name, input string, x, o, s, k []float64, i int, y, epsilonValue float64) bool {
	if name == "mode_overlap" {
		return within(math.Abs(x[i]-y), k[i%len(k)]*epsilonValue*s[i])
	}
	if name == "mode_matching_distances" {
		a := args[float64](input)
		return within(math.Abs(x[0]-a[1]), 1e-12*a[1]) && within(math.Abs(x[1]), 1e-40)
	}
	return within(math.Abs(x[i]-o[i]), 1e-6*math.Max(s[i], 1))
}

func check(t *testing.T, ok bool, detail ...any) {
	t.Helper()
	if !ok {
		t.Fatal(detail...)
	}
}

func replayModule[T Float](t *testing.T, call func(string, []T) ([]T, error), names []string, variants [][]string, rows, errors []int) {
	for i, name := range names {
		r := replay(t, name, func(v string, a []T) (T, error) {
			y, e := call(name, a)
			if e != nil {
				return 0, e
			}
			return y[slices.Index(variants[i], v)], nil
		})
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
	a := must(f64(name, args[float64](input)))
	b := must(f32(name, args[float32](input)))
	for i, v := range b {
		assertValues(t, []float64{float64(v)}, a[i:i+1], 1e-5, 0)
	}
}

func each[T any](values []T, f func(T)) {
	for _, v := range values {
		f(v)
	}
}
