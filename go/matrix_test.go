package paraxial

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func matrixEntries[T Float](m RayMatrix[T]) []T { return []T{m.A, m.B, m.C, m.D} }
func matrixCall[T Float](name string, a []T) ([]T, error) {
	var m RayMatrix[T]
	var e error
	switch name {
	case "propagation":
		m, e = Propagation(a[0])
	case "thin_lens":
		m, e = ThinLens(a[0])
	case "curved_mirror":
		m, e = CurvedMirror(a[0])
	case "curved_interface":
		m, e = CurvedInterface(a[0], a[1], a[2])
	case "compose":
		m, e = Compose(matrix(a[:4]), matrix(a[4:]))
	case "system_matrix":
		m, e = SystemMatrix(matrices(a))
	case "trace_ray":
		r, err := TraceRay(matrix(a[:4]), ray(a[4:]))
		return []T{r.Height, r.Slope}, err
	case "real_refract":
		r, err := RealRefract(a[0], a[1], a[2], ray(a[3:]))
		return []T{r.Height, r.Slope}, err
	case "real_transfer":
		r, err := RealTransfer(a[0], ray(a[1:]))
		return []T{r.Height, r.Slope}, err
	case "determinant":
		return scalarResult(Determinant(matrix(a)))
	default:
		panic(name)
	}
	return matrixEntries(m), e
}

// Given generated fixtures, when matrix functions run, then O/X bounds and error names hold.
func matrixReplay[T Float](t *testing.T) {
	lensRows, systemRows, lensErrors, systemErrors := 40, 34, 4, 2
	if is32[T]() {
		lensRows, systemRows, lensErrors, systemErrors = 37, 31, 5, 3
	}
	replayModule(t, matrixCall[T], "propagation thin_lens curved_mirror curved_interface compose system_matrix trace_ray determinant", "a,b,c,d a,b,c,d a,b,c,d a,b,c,d a,b,c,d a,b,c,d height,slope -", []int{27, lensRows, 27, 87, 52, systemRows, 46, 16}, []int{3, lensErrors, 3, 7, 4, systemErrors, 4, 4})
}

func TestComposeCurvedInterfaceCurvedMirrorDeterminantPropagationReplay(t *testing.T) {
	matrixReplay[float64](t)
	matrixReplay[float32](t)
}

func dataMatrixReplay[T Float](t *testing.T, name string) {
	file, rows := replayTable[T]("data/" + name)
	report := replayReport{}
	counts := map[string]int{}
	for _, row := range rows {
		counts[row[0]]++
		report.Rows++
		var y []T
		var e error
		var oracle, scale, k, cross []float64
		if name == "grin_power" {
			a := args[T](row[1])
			var m RayMatrix[T]
			if row[0] == "grin_medium" {
				m, e = GrinMedium(a[0], a[1])
			} else {
				n, err := strconv.ParseUint(row[2], 10, 32)
				if err != nil {
					t.Fatal(err)
				}
				m, e = MatrixPower(matrix(a), uint32(n))
			}
			y = matrixEntries(m)
			oracle, scale, k, cross = args[float64](row[4]), args[float64](row[5]), args[float64](row[6]), args[float64](row[7])
		} else {
			y, e = matrixCall(row[0], args[T](row[2]))
			if row[0] == "real_transfer" {
				check(t, e != nil || math.Float64bits(float64(y[1])) == math.Float64bits(float64(args[T](row[2])[2])), "transfer slope unchanged")
			}
			i := 0
			if strings.HasSuffix(row[1], ".slope") {
				i = 1
			}
			y = []T{y[i]}
			oracle, scale, k, cross = args[float64](row[4]), args[float64](row[6]), args[float64](row[7]), args[float64](row[8])
		}
		if row[3] != "-" {
			report.ErrorRows++
			check(t, errorMatches(e, row[3]), file, row, e)
			continue
		}
		if e != nil {
			t.Errorf("%s %v: %v", file, row, e)
			continue
		}
		for i, v := range y {
			s := scale[i%len(scale)]
			bound := k[i%len(k)] * eps[T]() * s
			delta := math.Abs(float64(v) - oracle[i])
			check(t, within(delta, bound) && k[i%len(k)] >= 16 && isFinite(bound), file, row, v)
			check(t, within(math.Abs(cross[i]-oracle[i]), 1e-6*math.Max(s, 1)) && within(math.Abs(float64(v)-cross[i]), bound+math.Abs(cross[i]-oracle[i])), "route X", file, row)
			report.XRows++
			if s > 0 {
				report.Worst = math.Max(report.Worst, delta/(eps[T]()*s))
			}
		}
	}
	if name == "grin_power" {
		check(t, len(counts) == 2 && counts["grin_medium"] >= 20 && counts["matrix_power"] >= 20, "GRIN counts", counts)
	} else {
		check(t, report.Rows == 272 && report.ErrorRows == 62, "real ray counts", report)
	}
	t.Logf("%s: %+v", file, report)
}

func TestGrinMediumMatrixPowerRealRefractReplay(t *testing.T) {
	dataMatrixReplay[float64](t, "grin_power")
	dataMatrixReplay[float32](t, "grin_power")
	dataMatrixReplay[float64](t, "real_ray")
	dataMatrixReplay[float32](t, "real_ray")
}

func compareMatrix[T Float](t *testing.T, p, q RayMatrix[T], k float64) {
	for i, a := range matrixEntries(p) {
		b := matrixEntries(q)[i]
		check(t, within(math.Abs(float64(a-b)), k*eps[T]()*(1+math.Max(math.Abs(float64(a)), math.Abs(float64(b))))), p, q)
	}
}

func grinIdentities[T Float](t *testing.T) {
	for _, l := range []T{-2, 0, 1e-9, 0.25, 3} {
		for _, g := range []T{0, 1e-9, 0.5, 2} {
			m := must(GrinMedium(l, g))
			check(t, near(must(Determinant(m)), T(1), 16), "GRIN determinant")
			for _, n := range []uint32{0, 1, 2, 7, 1000} {
				compareMatrix(t, must(MatrixPower(m, n)), must(GrinMedium(l*T(n), g)), 4096)
			}
			compareMatrix(t, must(MatrixPower(m, 1)), m, 0)
			compareMatrix(t, must(MatrixPower(m, 18)), must(Compose(must(MatrixPower(m, 7)), must(MatrixPower(m, 11)))), 128)
		}
	}
	maximum := math.MaxFloat64
	if is32[T]() {
		maximum = math.MaxFloat32
	}
	m := must(Propagation(T(maximum)))
	compareMatrix(t, must(MatrixPower(m, 1)), m, 0)
	compareMatrix(t, must(GrinMedium(T(maximum), T(0))), m, 0)
	m = NewRayMatrix(T(1), T(0.5), T(0), T(0.5))
	compareMatrix(t, must(MatrixPower(m, 18)), must(Compose(must(MatrixPower(m, 7)), must(MatrixPower(m, 11)))), 128)
}

func TestGrinMediumMatrixPowerIdentities(t *testing.T) {
	grinIdentities[float64](t)
	grinIdentities[float32](t)
}

func TestPropagationAddsAndThinLensFocuses(t *testing.T) {
	compareMatrix(t, must(Compose(must(Propagation(0.75)), must(Propagation(0.5)))), must(Propagation(1.25)), 0)
	for _, f := range []float64{0.05, 0.5, 3, -2} {
		r := must(TraceRay(must(Compose(must(Propagation(f)), must(ThinLens(f)))), NewRay(0.01, 0.0)))
		check(t, math.Abs(r.Height) <= 4*eps[float64]()*0.01 && near(r.Slope, -0.01/f, 2), f, r)
	}
}

func TestDeterminantsMultiply(t *testing.T) {
	s := must(CurvedInterface(0.02, 1.0, 1.5))
	v := must(CurvedInterface(-0.02, 1.5, 1.0))
	check(t, near(must(Determinant(s)), 1.0/1.5, 2), "interface determinant")
	check(t, near(must(Determinant(must(SystemMatrix([]RayMatrix[float64]{s, must(Propagation(0.005)), v})))), 1.0, 8), "system determinant")
	for _, m := range []RayMatrix[float64]{must(ThinLens(0.2)), must(CurvedMirror(-0.7))} {
		check(t, near(must(Determinant(m)), 1.0, 0), m)
	}
	a, b := NewRayMatrix(1.0, 2.0, 3.0, 4.0), NewRayMatrix(5.0, 6.0, 7.0, 8.0)
	check(t, near(must(Determinant(must(Compose(a, b)))), must(Determinant(a))*must(Determinant(b)), 0), "product determinant")
}

func TestCurvedMirrorEquivalencesAndF32(t *testing.T) {
	compareMatrix(t, must(CurvedMirror(0.25)), must(ThinLens(2.0)), 0)
	compareMatrix(t, must(CurvedInterface(float32(0), 1.5, 1.5)), RayMatrixIdentity[float32](), 0)
	a, b, c := must(ThinLens(0.3)), must(Propagation(0.2)), must(CurvedInterface(0.05, 1.0, 1.6))
	compareMatrix(t, must(Compose(must(Compose(c, b)), a)), must(Compose(c, must(Compose(b, a)))), 8)
	p := must(SystemMatrix([]RayMatrix[float64]{a, b, c}))
	q := must(SystemMatrix([]RayMatrix[float32]{must(ThinLens(float32(0.3))), must(Propagation(float32(0.2))), must(CurvedInterface(float32(0.05), 1, 1.6))}))
	assertValues(t, mapped(matrixEntries(q), toF64[float32]), matrixEntries(p), 1e-6, 1e-6)
}

func TestComposeProductOrder(t *testing.T) {
	s, f := NewRayMatrix(1.0, 2.0, 3.0, 4.0), NewRayMatrix(5.0, 6.0, 7.0, 8.0)
	want := NewRayMatrix(19.0, 22.0, 43.0, 50.0)
	compareMatrix(t, product(s, f), want, 0)
	compareMatrix(t, must(Compose(s, f)), want, 0)
	compareMatrix(t, must(SystemMatrix([]RayMatrix[float64]{f, s})), want, 0)
	compareMatrix(t, must(SystemMatrix[float32](nil)), RayMatrixIdentity[float32](), 0)
}

// Given invalid inputs, the first failing argument retains the Rust error kind and name.
func TestPropagationComposeErrorsNameTheArgument(t *testing.T) {
	bad, good := NewRayMatrix(1.0, 0.0, math.NaN(), 1.0), RayMatrixIdentity[float64]()
	tests := []struct {
		name string
		run  func() error
	}{
		{"distance", func() error { _, e := Propagation(math.NaN()); return e }},
		{"distance", func() error { _, e := Propagation(math.Inf(1)); return e }},
		{"distance", func() error { _, e := Propagation(math.Inf(-1)); return e }},
		{"first", func() error { _, e := Compose(good, bad); return e }},
		{"second", func() error { _, e := Compose(bad, bad); return e }},
		{"ray", func() error { _, e := TraceRay(good, NewRay(math.Inf(1), 0.0)); return e }},
		{"index_after", func() error { _, e := CurvedInterface(float32(0.1), 1, 0); return e }},
		{"focal_length", func() error { _, e := ThinLens(0.0); return e }},
		{"elements", func() error { _, e := SystemMatrix([]RayMatrix[float64]{good, bad}); return e }},
	}
	for _, tt := range tests {
		var input *InvalidInputError
		e := tt.run()
		check(t, errors.As(e, &input) && input.Name == tt.name, tt.name, e)
	}
	_, e := ThinLens(float32(1e-40))
	check(t, errors.Is(e, ErrNoValue), e)
	_, e = CurvedMirror(math.MaxFloat64)
	check(t, errors.Is(e, ErrNoValue), e)
}

func TestRealRefractParaxialLimit(t *testing.T) {
	for _, v := range [][3]float64{{0.5, 1, 1.5}, {-0.3, 1.5, 1}, {1, 1, 2}} {
		for _, r := range []Ray[float64]{NewRay(1e-6, 2e-6), NewRay(-3e-6, 1e-6), NewRay(2e-6, -4e-6)} {
			exact := must(RealRefract(v[0], v[1], v[2], r))
			approx := must(TraceRay(must(CurvedInterface(v[0], v[1], v[2])), r))
			assertValues(t, []float64{exact.Height, exact.Slope}, []float64{approx.Height, approx.Slope}, 0, 1e-16)
		}
	}
}

func TestRealRefractReversedRayTracesBack(t *testing.T) {
	for _, v := range [][5]float64{{0.5, 1, 1.5, 0.8, 0.3}, {-1, 1, 1.7, 0.4, -0.2}} {
		r := must(RealRefract(v[0], v[1], v[2], NewRay(v[3], v[4])))
		b := must(RealRefract(-v[0], v[2], v[1], NewRay(r.Height, -r.Slope)))
		assertValues(t, []float64{b.Height, b.Slope}, []float64{v[3], -v[4]}, 0, 1e-13)
	}
}

func TestRealRefractPlaneObeysSnell(t *testing.T) {
	for _, v := range [][3]float64{{1, 1.5, 0.7}, {1.5, 1, 0.3}, {1, 2, -1.5}} {
		r := must(RealRefract(0.0, v[0], v[1], NewRay(0.25, v[2])))
		sin := func(s float64) float64 { return s / math.Sqrt(1+s*s) }
		check(t, math.Abs(v[1]*sin(r.Slope)-v[0]*sin(v[2])) <= 1e-15 && math.Abs(r.Height-0.25) <= 1e-15, v, r)
	}
}

func TestRealTransferReturns(t *testing.T) {
	r := NewRay(0.3, 0.4)
	there := must(RealTransfer(2.5, r))
	back := must(RealTransfer(-2.5, there))
	check(t, math.Abs(there.Height-1.3) <= 1e-15 && math.Abs(back.Height-r.Height) <= 1e-15 && math.Float64bits(back.Slope) == math.Float64bits(r.Slope), there, back)
	_, e := RealTransfer(math.NaN(), r)
	check(t, errorMatches(e, "distance"), e)
}
