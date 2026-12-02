package paraxial

import "testing"

func TestNewCardinalPointsThinLens(t *testing.T) {
	c, err := NewCardinalPoints(NewRayMatrix(1.0, 0, -2, 1), 1, 1)
	if err != nil || !close(c.Power, 2, 4) || !close(c.FrontFocalPoint, -0.5, 4) {
		t.Fatalf("thin lens: %v %v", c, err)
	}
}
