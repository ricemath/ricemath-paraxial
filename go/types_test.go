package paraxial

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-paraxial-rust/go/internal/fixture"
)

func sameBits[T Float](t *testing.T, got, want T) {
	t.Helper()
	if math.Float64bits(float64(got)) != math.Float64bits(float64(want)) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

func TestRayMatrixConstructors(t *testing.T) {
	m := NewRayMatrix(1.5, -2.0, 0.25, 1.0)
	sameBits(t, m.A, 1.5)
	sameBits(t, m.B, -2.0)
	sameBits(t, m.C, 0.25)
	sameBits(t, m.D, 1.0)
	i := RayMatrixIdentity[float32]()
	sameBits(t, i.A, 1)
	sameBits(t, i.B, 0)
	sameBits(t, i.C, 0)
	sameBits(t, i.D, 1)
}

func TestRayComplexWaistConstructors(t *testing.T) {
	r := NewRay(float32(1), float32(0.5))
	sameBits(t, r.Height, 1)
	sameBits(t, r.Slope, 0.5)
	q := NewComplex(1.0, -2.0)
	sameBits(t, q.Re, 1)
	sameBits(t, q.Im, -2)
	w := NewWaist(1e-3, -0.5)
	sameBits(t, w.Radius, 1e-3)
	sameBits(t, w.Position, -0.5)
	// Constructors preserve invalid inputs for validation by the consuming function.
	sameBits(t, NewRay(math.Inf(1), 0).Height, math.Inf(1))
	sameBits(t, NewComplex(0.0, -1.0).Im, -1)
	sameBits(t, NewWaist(-1.0, math.Copysign(0, -1)).Position, math.Copysign(0, -1))
}

func TestImageCardinalPointsSeidelSums(t *testing.T) {
	i := Image[float64]{Distance: -2, Magnification: 0.5}
	sameBits(t, i.Distance, -2)
	sameBits(t, i.Magnification, 0.5)
	c := CardinalPoints[float32]{Power: 1, FrontFocalPoint: 2, BackFocalPoint: 3, FrontPrincipalPoint: 4, BackPrincipalPoint: 5, FrontNodalPoint: 6, BackNodalPoint: 7}
	for j, v := range []float32{c.Power, c.FrontFocalPoint, c.BackFocalPoint, c.FrontPrincipalPoint, c.BackPrincipalPoint, c.FrontNodalPoint, c.BackNodalPoint} {
		sameBits(t, v, float32(j+1))
	}
	s := SeidelSums[float64]{Spherical: 1, Coma: 2, Astigmatism: 3, Petzval: 4, Distortion: 5}
	for j, v := range []float64{s.Spherical, s.Coma, s.Astigmatism, s.Petzval, s.Distortion} {
		sameBits(t, v, float64(j+1))
	}
}

func TestRayMatrixComplexWaistFixtureInputs(t *testing.T) {
	replayTypeInputs[float64](t, "values.tsv")
	replayTypeInputs[float32](t, "values_f32.tsv")
}

func replayTypeInputs[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	counts := make(map[string]int)
	for _, row := range table.Rows {
		name := row[table.Col("function")]
		switch name {
		case "trace_ray", "transform_q", "waist_after_system":
		default:
			continue
		}
		a, err := fixture.Floats(row[table.Col("args")], ";")
		if err != nil {
			t.Fatal(err)
		}
		m := NewRayMatrix(T(a[0]), T(a[1]), T(a[2]), T(a[3]))
		for j, v := range []T{m.A, m.B, m.C, m.D} {
			sameBits(t, v, T(a[j]))
		}
		x, y := T(a[4]), T(a[5])
		switch name {
		case "trace_ray":
			r := NewRay(x, y)
			sameBits(t, r.Height, x)
			sameBits(t, r.Slope, y)
		case "transform_q":
			q := NewComplex(x, y)
			sameBits(t, q.Re, x)
			sameBits(t, q.Im, y)
		case "waist_after_system":
			w := NewWaist(x, y)
			sameBits(t, w.Radius, x)
			sameBits(t, w.Position, y)
		}
		counts[name]++
	}
	for _, name := range []string{"trace_ray", "transform_q", "waist_after_system"} {
		if counts[name] == 0 {
			t.Fatalf("no fixture inputs for %s", name)
		}
		t.Logf("%s: %s constructor input replay: %d rows", file, name, counts[name])
	}
}

func TestRayFloatHelpers(t *testing.T) {
	testFloatHelpers[float32](t)
	testFloatHelpers[float64](t)
	type named32 float32
	type named64 float64
	if !is32[named32]() || is32[named64]() {
		t.Fatal("named float widths")
	}
	sameBits(t, epsilon[float32](), float32(0x1p-23))
	sameBits(t, epsilon[float64](), 0x1p-52)
}

func testFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	nan, inf, negzero := T(math.NaN()), T(math.Inf(1)), T(math.Copysign(0, -1))
	sameBits(t, fromF64[T](0.1), T(0.1))
	sameBits(t, toF64(T(0.5)), 0.5)
	sameBits(t, abs(negzero), T(0))
	sameBits(t, abs(T(-2.5)), T(2.5))
	sameBits(t, sqrt(T(9)), T(3))
	sameBits(t, atan2(T(1), T(0)), T(math.Pi/2))
	sameBits(t, hypot(T(3), T(4)), T(5))
	if !isFinite(hypot(T(3e30), T(4e30))) || isFinite(inf) || isFinite(nan) || !isNaN(nan) {
		t.Fatal("float flags or hypot overflow")
	}
	sameBits(t, fmin(nan, T(2)), T(2))
	sameBits(t, fmax(nan, T(2)), T(2))
	if !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) {
		t.Fatal("second NaN must win")
	}
	sameBits(t, fmin(T(1), T(2)), T(1))
	sameBits(t, fmax(T(1), T(2)), T(2))
	sameBits(t, fmin(T(0), negzero), negzero)
	sameBits(t, fmax(negzero, T(0)), T(0))
}

func TestRayMatrixValidation(t *testing.T) {
	testValidation[float32](t)
	testValidation[float64](t)
}

func testValidation[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, tc := range []struct {
		err          error
		name, reason string
	}{
		{checkFinite("z", nan), "z", "must be finite"},
		{checkPositive("radius", inf), "radius", "must be finite"},
		{checkPositive("radius", T(-1)), "radius", "must be greater than 0"},
		{checkPositive("radius", T(0)), "radius", "must be greater than 0"},
		{checkNonZero("f", T(math.Copysign(0, -1))), "f", "must not be 0"},
		{checkNonZero("f", nan), "f", "must be finite"},
		{checkRay("r", NewRay(T(0), inf)), "r", "the height and the slope must be finite"},
		{checkRay("r", NewRay(nan, T(0))), "r", "the height and the slope must be finite"},
	} {
		var got *InvalidInputError
		if !errors.As(tc.err, &got) || got.Name != tc.name || got.Reason != tc.reason || !errors.Is(tc.err, ErrInvalidInput) {
			t.Fatalf("validation: %v", tc.err)
		}
	}
	for j := range 4 {
		a := [4]T{1, 2, 3, 4}
		a[j] = nan
		err := checkMatrix("m", NewRayMatrix(a[0], a[1], a[2], a[3]))
		var got *InvalidInputError
		if !errors.As(err, &got) || got.Name != "m" || got.Reason != "each element must be finite" {
			t.Fatalf("matrix element %d: %v", j, err)
		}
	}
	for _, err := range []error{checkFinite("z", T(-1)), checkPositive("r", T(1e-30)), checkNonZero("f", T(-1e-30)), checkMatrix("m", RayMatrixIdentity[T]()), checkRay("r", NewRay(T(0), T(0)))} {
		if err != nil {
			t.Fatal(err)
		}
	}
}
