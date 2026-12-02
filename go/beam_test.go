package paraxial

import "testing"

func TestTransformQIdentity(t *testing.T) {
	q := NewComplex(-1.25, 0.5)
	out, err := TransformQ(RayMatrixIdentity[float64](), q)
	if err != nil || !close(out.Re, q.Re, 0) || !close(out.Im, q.Im, 0) {
		t.Fatalf("identity: %v %v", out, err)
	}
}
