package paraxial

// NewCardinalPoints returns P=-nOut*C, F=D/C, FPrime=-A/C,
// H=(D-nIn/nOut)/C, HPrime=(1-A)/C, N=(D-1)/C, NPrime=(nIn/nOut-A)/C.
// Coordinates are lengths along propagation from their respective planes;
// power is inverse length, indices dimensionless. Invalid inputs give
// ErrInvalidInput; C=0 or nonfinite results give ErrNoValue.
func NewCardinalPoints[T Float](m RayMatrix[T], indexIn T, indexOut T) (CardinalPoints[T], error) {
	if e := checkMatrix("m", m); e != nil {
		return CardinalPoints[T]{}, e
	}
	if e := checkPositive("index_in", indexIn); e != nil {
		return CardinalPoints[T]{}, e
	}
	if e := checkPositive("index_out", indexOut); e != nil {
		return CardinalPoints[T]{}, e
	}
	if abs(m.C) <= 0 {
		return CardinalPoints[T]{}, &NoValueError{Reason: "an afocal system has no finite cardinal points"}
	}
	r := indexIn / indexOut
	c := CardinalPoints[T]{Power: -T(indexOut * m.C), FrontFocalPoint: m.D / m.C, BackFocalPoint: -(m.A / m.C), FrontPrincipalPoint: (m.D - r) / m.C, BackPrincipalPoint: (T(1) - m.A) / m.C, FrontNodalPoint: (m.D - T(1)) / m.C, BackNodalPoint: (r - m.A) / m.C}
	return c, finiteFields(c.Power, c.FrontFocalPoint, c.BackFocalPoint, c.FrontPrincipalPoint, c.BackPrincipalPoint, c.FrontNodalPoint, c.BackNodalPoint)
}

// SystemImage returns distance=-(A*s+B)/(C*s+D), magnification=det(m)/(C*s+D).
// Object distance is positive before the input plane, image distance after
// the output plane, in one length unit. Nonfinite inputs give ErrInvalidInput;
// an infinite image or nonfinite result gives ErrNoValue.
func SystemImage[T Float](m RayMatrix[T], objectDistance T) (Image[T], error) {
	if e := checkMatrix("m", m); e != nil {
		return Image[T]{}, e
	}
	if e := checkFinite("object_distance", objectDistance); e != nil {
		return Image[T]{}, e
	}
	den := T(m.C*objectDistance) + m.D
	if abs(den) <= 0 {
		return Image[T]{}, &NoValueError{Reason: "the image is at infinity"}
	}
	v := Image[T]{Distance: -(T(m.A*objectDistance) + m.B) / den, Magnification: (T(m.A*m.D) - T(m.B*m.C)) / den}
	return v, finiteFields(v.Distance, v.Magnification)
}

// MatrixFromCardinal returns C=-P/nOut, A=1-C*HPrime, D=nIn/nOut+C*H,
// B=(A*D-nIn/nOut)/C. Points use length units, power inverse length, indices
// dimensionless. Invalid inputs give ErrInvalidInput; zero power or
// nonfinite results give ErrNoValue.
func MatrixFromCardinal[T Float](power T, frontPrincipalPoint T, backPrincipalPoint T, indexIn T, indexOut T) (RayMatrix[T], error) {
	for _, v := range []struct {
		name  string
		value T
	}{{"power", power}, {"front_principal_point", frontPrincipalPoint}, {"back_principal_point", backPrincipalPoint}} {
		if e := checkFinite(v.name, v.value); e != nil {
			return RayMatrix[T]{}, e
		}
	}
	if e := checkPositive("index_in", indexIn); e != nil {
		return RayMatrix[T]{}, e
	}
	if e := checkPositive("index_out", indexOut); e != nil {
		return RayMatrix[T]{}, e
	}
	if abs(power) <= 0 {
		return RayMatrix[T]{}, &NoValueError{Reason: "zero power does not determine a finite matrix"}
	}
	r, c := indexIn/indexOut, -power/indexOut
	a, d := T(1)-T(c*backPrincipalPoint), r+T(c*frontPrincipalPoint)
	b := (T(a*d) - r) / c
	return NewRayMatrix(a, b, c, d), finiteFields(a, b, c, d)
}
