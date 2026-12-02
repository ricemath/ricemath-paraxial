package paraxial

import "cmp"

func checkLens[T Float](c1, c2, thickness, n, n0 T) error {
	if e := checkNamed(checkFinite[T], "curvature_1 curvature_2 thickness", c1, c2, thickness); e != nil {
		return e
	}
	if thickness < 0 {
		return &InvalidInputError{Name: "thickness", Reason: "must be at least 0"}
	}
	return checkNamed(checkPositive[T], "lens_index medium_index", n, n0)
}

func lensPowers[T Float](c1, c2, t, n, n0 T) (T, T, T) {
	p1, p2 := (n-n0)*c1, (n0-n)*c2
	p := T(p1+p2) - T(T(t*p1)*p2)/n
	return p1, p2, p
}

// ThickLensMatrix returns [[1-t*P1/n,t*n0/n],[-P/n0,1-t*P2/n]],
// where P1=(n-n0)*c1, P2=(n0-n)*c2, P=P1+P2-t*P1*P2/n.
// Curvatures are inverse lengths, thickness a nonnegative length, and indices
// positive and dimensionless. Nonfinite or out-of-domain inputs give
// ErrInvalidInput; nonfinite matrix elements give ErrNoValue. Zero power is allowed.
func ThickLensMatrix[T Float](curvature1 T, curvature2 T, thickness T, lensIndex T, mediumIndex T) (RayMatrix[T], error) {
	if e := checkLens(curvature1, curvature2, thickness, lensIndex, mediumIndex); e != nil {
		return RayMatrix[T]{}, e
	}
	p1, p2, p := lensPowers(curvature1, curvature2, thickness, lensIndex, mediumIndex)
	a, b := T(1)-T(thickness*p1)/lensIndex, T(thickness*mediumIndex)/lensIndex
	c, d := -(p / mediumIndex), T(1)-T(thickness*p2)/lensIndex
	return NewRayMatrix(a, b, c, d), finiteFields(a, b, c, d)
}

// ThickLensFocalLength returns n0/P, where P=(n-n0)*c1+(n0-n)*c2
// -t*((n-n0)*c1)*((n0-n)*c2)/n. The result and nonnegative thickness
// share a length unit; curvatures are inverse lengths and indices positive,
// dimensionless. Nonfinite or out-of-domain inputs give ErrInvalidInput;
// zero power or a nonfinite result gives ErrNoValue.
func ThickLensFocalLength[T Float](curvature1 T, curvature2 T, thickness T, lensIndex T, mediumIndex T) (T, error) {
	if e := checkLens(curvature1, curvature2, thickness, lensIndex, mediumIndex); e != nil {
		return 0, e
	}
	_, _, p := lensPowers(curvature1, curvature2, thickness, lensIndex, mediumIndex)
	return cavityValue(mediumIndex / p)
}

// ThinLensImage returns sPrime=s*f/(s-f), magnification=f/(f-s),
// using ratios to avoid product overflow. All distances share one length unit;
// magnification is dimensionless. A real object before the lens has positive s.
// Nonfinite inputs or zero f give ErrInvalidInput. An image at infinity (s=f)
// or nonfinite result fields give ErrNoValue.
func ThinLensImage[T Float](focalLength T, objectDistance T) (Image[T], error) {
	if e := cmp.Or(checkNonZero("focal_length", focalLength), checkFinite("object_distance", objectDistance)); e != nil {
		return Image[T]{}, e
	}
	var distance T
	if abs(objectDistance) >= abs(focalLength) {
		distance = focalLength / (T(1) - focalLength/objectDistance)
	} else {
		distance = objectDistance / (objectDistance/focalLength - T(1))
	}
	image := Image[T]{Distance: distance, Magnification: focalLength / (focalLength - objectDistance)}
	return image, finiteFields(image.Distance, image.Magnification)
}

// AbbeNumber returns (indexD-1)/(indexF-indexC), dimensionless.
// Indices must be positive and finite; either dispersion sign is accepted.
// Invalid indices or equal F/C indices (index_c) give ErrInvalidInput;
// a nonfinite result gives ErrNoValue.
func AbbeNumber[T Float](indexD T, indexF T, indexC T) (T, error) {
	if e := checkNamed(checkPositive[T], "index_d index_f index_c", indexD, indexF, indexC); e != nil {
		return 0, e
	}
	if e := checkNonZero("index_c", indexF-indexC); e != nil {
		return 0, e
	}
	return cavityValue((indexD - T(1)) / (indexF - indexC))
}

// PartialDispersion returns (indexShort-indexLong)/(indexF-indexC), dimensionless.
// Indices must be positive and finite; short and long may be equal.
// Invalid indices or equal F/C indices (index_c) give ErrInvalidInput;
// a nonfinite result gives ErrNoValue.
func PartialDispersion[T Float](indexShort T, indexLong T, indexF T, indexC T) (T, error) {
	if e := checkNamed(checkPositive[T], "index_short index_long index_f index_c", indexShort, indexLong, indexF, indexC); e != nil {
		return 0, e
	}
	if e := checkNonZero("index_c", indexF-indexC); e != nil {
		return 0, e
	}
	return cavityValue((indexShort - indexLong) / (indexF - indexC))
}

// AxialColour returns fC-fF=focalLength/abbe in the focal length unit.
// Both arguments must be finite and nonzero (either sign is accepted).
// Invalid inputs give ErrInvalidInput; a nonfinite result gives ErrNoValue.
func AxialColour[T Float](focalLength T, abbe T) (T, error) {
	if e := checkNamed(checkNonZero[T], "focal_length abbe", focalLength, abbe); e != nil {
		return 0, e
	}
	return cavityValue(focalLength / abbe)
}

// AchromatPowers returns (P*V1/(V1-V2),-P*V2/(V1-V2)) for a contact doublet.
// Power and results are inverse lengths; Abbe numbers are dimensionless.
// Nonfinite/zero arguments or equal Abbe numbers (abbe_2) give ErrInvalidInput;
// nonfinite component powers give ErrNoValue. Either Abbe sign is accepted.
func AchromatPowers[T Float](power T, abbe1 T, abbe2 T) (T, T, error) {
	if e := checkNamed(checkNonZero[T], "power abbe_1 abbe_2", power, abbe1, abbe2); e != nil {
		return 0, 0, e
	}
	if abs(abbe1-abbe2) <= 0 {
		return 0, 0, &InvalidInputError{Name: "abbe_2", Reason: "must differ from abbe_1"}
	}
	p1, p2 := T(power*abbe1)/(abbe1-abbe2), T(-power*abbe2)/(abbe1-abbe2)
	return p1, p2, finiteFields(p1, p2)
}

// SecondarySpectrum returns focalLength*(partial1-partial2)/(abbe1-abbe2)
// in the focal length unit; partial dispersions and Abbe numbers are dimensionless.
// Nonfinite inputs, zero focal length/Abbe numbers, or equal Abbe numbers
// (abbe_2) give ErrInvalidInput; a nonfinite result gives ErrNoValue.
func SecondarySpectrum[T Float](focalLength T, partial1 T, abbe1 T, partial2 T, abbe2 T) (T, error) {
	if e := cmp.Or(checkNonZero("focal_length", focalLength), checkFinite("partial_1", partial1), checkNonZero("abbe_1", abbe1), checkFinite("partial_2", partial2), checkNonZero("abbe_2", abbe2)); e != nil {
		return 0, e
	}
	if abs(abbe1-abbe2) <= 0 {
		return 0, &InvalidInputError{Name: "abbe_2", Reason: "must differ from abbe_1"}
	}
	return cavityValue(T(focalLength*(partial1-partial2)) / (abbe1 - abbe2))
}
