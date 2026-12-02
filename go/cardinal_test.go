package paraxial

import (
	"math"
	"testing"
)

func cardinalValues[T Float](c CardinalPoints[T]) []T {
	return []T{c.Power, c.FrontFocalPoint, c.BackFocalPoint, c.FrontPrincipalPoint, c.BackPrincipalPoint, c.FrontNodalPoint, c.BackNodalPoint}
}

func cardinalReplay[T Float](t *testing.T) {
	names := []string{"power", "front_focal_point", "back_focal_point", "front_principal_point", "back_principal_point", "front_nodal_point", "back_nodal_point"}
	r := replay(t, "cardinal_points", func(v string, a []T) (T, error) {
		c, e := NewCardinalPoints(matrix(a), a[4], a[5])
		if e != nil {
			return 0, e
		}
		for i, n := range names {
			if n == v {
				return cardinalValues(c)[i], nil
			}
		}
		panic(v)
	})
	if r.Rows != 79 || r.ErrorRows != 9 {
		t.Fatalf("%+v", r)
	}
	for _, name := range []string{"system_image", "matrix_from_cardinal"} {
		r := replayData(t, "system_image", name, func(a []T) ([]T, error) {
			if name == "system_image" {
				v, e := SystemImage(matrix(a), a[4])
				return []T{v.Distance, v.Magnification}, e
			}
			m, e := MatrixFromCardinal(a[0], a[1], a[2], a[3], a[4])
			return []T{m.A, m.B, m.C, m.D}, e
		})
		if r.Rows < 20 {
			t.Fatalf("%s: %+v", name, r)
		}
	}
}
func TestCardinalReplay(t *testing.T) { cardinalReplay[float64](t); cardinalReplay[float32](t) }
func TestNewCardinalPointsProperties(t *testing.T) {
	for _, f := range []float64{0.125, 0.3, 2, -0.5} {
		c, e := NewCardinalPoints(NewRayMatrix(1.0, 0, -1/f, 1), 1, 1)
		if e != nil {
			t.Fatal(e)
		}
		for i, w := range []float64{1 / f, -f, f, 0, 0, 0, 0} {
			requireClose(t, cardinalValues(c)[i], w, 4)
		}
	}
	m := NewRayMatrix(1-0.07/0.3, 0.02+0.07*(1-0.02/0.3), -1/0.3, 1-0.02/0.3)
	c, e := NewCardinalPoints(m, 1, 1)
	if e != nil {
		t.Fatal(e)
	}
	if math.Abs(-m.C*c.FrontFocalPoint+m.D) > 1e-14 {
		t.Fatal("front focus")
	}
	requireClose(t, c.FrontNodalPoint, c.FrontPrincipalPoint, 0)
	requireClose(t, c.BackNodalPoint, c.BackPrincipalPoint, 0)
	m = NewRayMatrix(1+0.2*(-0.5/1.5/0.02), 0.2/1.5, -0.5/1.5/0.02, 1/1.5)
	c, e = NewCardinalPoints(m, 1, 1.5)
	if e != nil {
		t.Fatal(e)
	}
	for _, d := range []float64{-0.25, 0.125} {
		shift, e := NewCardinalPoints(NewRayMatrix(m.A, m.B-m.A*d, m.C, m.D-m.C*d), 1, 1.5)
		if e != nil {
			t.Fatal(e)
		}
		want := cardinalValues(c)
		for _, i := range []int{1, 3, 5} {
			want[i] -= d
		}
		for i, x := range cardinalValues(shift) {
			if !within(math.Abs(x-want[i]), 16*eps[float64]()*(math.Abs(want[i])+1/math.Abs(m.C))) {
				t.Fatal("shift", i)
			}
		}
	}
	c, e = NewCardinalPoints(NewRayMatrix(1.0, 0, -0.5/1.5/0.02, 1/1.5), 1, 1.5)
	if e != nil {
		t.Fatal(e)
	}
	requireClose(t, c.BackFocalPoint-c.BackPrincipalPoint, 1.5/c.Power, 4)
	requireClose(t, c.FrontPrincipalPoint-c.FrontFocalPoint, 1/c.Power, 4)
	for _, v := range []float64{0, math.Copysign(0, -1), 0x1p-1022} {
		_, e = NewCardinalPoints(NewRayMatrix(4.0, 0, v, 1), 1, 1)
		if !errorMatches(e, "NoValue") {
			t.Fatal(e)
		}
	}
	_, e = NewCardinalPoints(NewRayMatrix(1.0, 0, -2, 1), 1, math.MaxFloat64)
	if !errorMatches(e, "NoValue") {
		t.Fatal(e)
	}
	for _, a := range []struct {
		m    RayMatrix[float64]
		n, q float64
		name string
	}{{NewRayMatrix(1.0, math.NaN(), 0, 1), 0, 0, "m"}, {RayMatrixIdentity[float64](), 0, 0, "index_in"}, {RayMatrixIdentity[float64](), 1, math.Inf(1), "index_out"}} {
		_, e = NewCardinalPoints(a.m, a.n, a.q)
		if !errorMatches(e, "InvalidInput:"+a.name) {
			t.Fatal(e)
		}
	}
}

func TestMatrixFromCardinalSystemImageProperties(t *testing.T) {
	for _, p := range []float64{-3, 0.125, 2} {
		for _, a := range [][4]float64{{0, 0, 1, 1}, {-0.25, 0.125, 1, 1.5}, {0.5, -0.25, 1.75, 1}} {
			h, k, n, q := a[0], a[1], a[2], a[3]
			m, e := MatrixFromCardinal(p, h, k, n, q)
			if e != nil {
				t.Fatal(e)
			}
			c, e := NewCardinalPoints(m, n, q)
			if e != nil {
				t.Fatal(e)
			}
			for i, v := range []float64{c.Power, c.FrontPrincipalPoint, c.BackPrincipalPoint, m.A*m.D - m.B*m.C} {
				w := []float64{p, h, k, n / q}[i]
				if !within(math.Abs(v-w), 64*eps[float64]()*(1+math.Abs(v)+math.Abs(w))) {
					t.Fatal(v, w)
				}
			}
		}
	}
	for _, f := range []float64{-2, 0.25, 3} {
		for _, s := range []float64{-3, 0, 0.125, 0.5, 4} {
			v, e := SystemImage(NewRayMatrix(1.0, 0, -1/f, 1), s)
			if e != nil {
				t.Fatal(e)
			}
			want := f / (s - f)
			requireClose(t, v.Distance, s*want, 64)
			requireClose(t, v.Magnification, -want, 64)
		}
	}
}

func TestNewCardinalPointsThinLens(t *testing.T) {
	c, err := NewCardinalPoints(NewRayMatrix(1.0, 0, -2, 1), 1, 1)
	if err != nil || !close(c.Power, 2, 4) || !close(c.FrontFocalPoint, -0.5, 4) {
		t.Fatalf("thin lens: %v %v", c, err)
	}
}

func TestNewCardinalPointsF32AgreesWithF64(t *testing.T) {
	a, e := NewCardinalPoints(NewRayMatrix(0.75, 0.125, -2, 0.5), 1, 1.5)
	if e != nil {
		t.Fatal(e)
	}
	b, e := NewCardinalPoints(NewRayMatrix(float32(0.75), 0.125, -2, 0.5), 1, 1.5)
	if e != nil {
		t.Fatal(e)
	}
	for i, x := range cardinalValues(b) {
		w := cardinalValues(a)[i]
		if !within(math.Abs(float64(x)-w), 1e-5*math.Abs(w)) {
			t.Fatal(x, w)
		}
	}
}
