package paraxial

import (
	"cmp"
	"math"
)

// RayleighRange returns pi*index*waistRadius²/wavelength in length units.
// Radius and vacuum wavelength share a unit; index is dimensionless.
// Nonpositive/nonfinite inputs give ErrInvalidInput; nonfinite results give ErrNoValue.
func RayleighRange[T Float](waistRadius T, wavelength T, index T) (T, error) {
	if e := checkNamed(checkPositive[T], "waist_radius wavelength index", waistRadius, wavelength, index); e != nil {
		return 0, e
	}
	k := T(math.Pi) * index
	return cavityValue(T(k*waistRadius) * (waistRadius / wavelength))
}

// BeamRadius returns waistRadius*hypot(1,z/rayleighRange) in the inputs' length
// unit. Radius/range must be positive and finite, z finite; violations give
// ErrInvalidInput. A nonfinite result gives ErrNoValue.
func BeamRadius[T Float](waistRadius T, rayleighRange T, z T) (T, error) {
	if e := cmp.Or(checkNamed(checkPositive[T], "waist_radius rayleigh_range", waistRadius, rayleighRange), checkFinite("z", z)); e != nil {
		return 0, e
	}
	return cavityValue(waistRadius * hypot(T(1), z/rayleighRange))
}

// WavefrontCurvature returns z/(z²+rayleighRange²) in inverse length, zero
// at the waist. Invalid range (nonpositive/nonfinite) or nonfinite z gives
// ErrInvalidInput; a nonfinite result gives ErrNoValue.
func WavefrontCurvature[T Float](rayleighRange T, z T) (T, error) {
	if e := cmp.Or(checkPositive("rayleigh_range", rayleighRange), checkFinite("z", z)); e != nil {
		return 0, e
	}
	h := hypot(z, rayleighRange)
	return cavityValue((z / h) / h)
}

// GouyPhase returns atan2(z,rayleighRange) in radians; lengths share a unit.
// Invalid range (nonpositive/nonfinite) or nonfinite z gives ErrInvalidInput;
// a nonfinite result gives ErrNoValue.
func GouyPhase[T Float](rayleighRange T, z T) (T, error) {
	if e := cmp.Or(checkPositive("rayleigh_range", rayleighRange), checkFinite("z", z)); e != nil {
		return 0, e
	}
	return cavityValue(atan2(z, rayleighRange))
}

// DivergenceHalfAngle returns wavelength/(pi*index*waistRadius) in radians.
// Radius and vacuum wavelength share a unit; index is dimensionless.
// Nonpositive/nonfinite inputs give ErrInvalidInput; nonfinite results give ErrNoValue.
func DivergenceHalfAngle[T Float](waistRadius T, wavelength T, index T) (T, error) {
	if e := checkNamed(checkPositive[T], "waist_radius wavelength index", waistRadius, wavelength, index); e != nil {
		return 0, e
	}
	k := T(math.Pi) * index
	return cavityValue(wavelength / T(k*waistRadius))
}

// WaistFromBeam inverts 1/q=curvature-i*wavelength/(pi*index*beamRadius²),
// returning radius=sqrt(wavelength*Im(q)/(pi*index)), position=-Re(q).
// Lengths share a unit; curvature is inverse length. Nonpositive/nonfinite
// radius, wavelength or index, or nonfinite curvature gives ErrInvalidInput;
// nonfinite result fields give ErrNoValue.
func WaistFromBeam[T Float](beamRadius T, curvature T, wavelength T, index T) (Waist[T], error) {
	if e := cmp.Or(checkPositive("beam_radius", beamRadius), checkFinite("curvature", curvature), checkNamed(checkPositive[T], "wavelength index", wavelength, index)); e != nil {
		return Waist[T]{}, e
	}
	k := T(math.Pi) * index
	b := (wavelength / T(k*beamRadius)) / beamRadius
	h := hypot(curvature, b)
	zq, zr := (curvature/h)/h, (b/h)/h
	radius, position := T(sqrt(wavelength/k)*sqrt(zr)), -zq
	return NewWaist(radius, position), finiteFields(radius, position)
}

func checkM2Inputs[T Float](waistRadius, wavelength, index, m2 T) error {
	return cmp.Or(checkNamed(checkPositive[T], "waist_radius wavelength index", waistRadius, wavelength, index), checkFinite("m2", m2), invalidWhen(m2 < 1, "m2", "must be at least 1"))
}

// RayleighRangeM2 returns pi*index*waistRadius²/(m2*wavelength) in length units.
// Lengths share a unit; index and m2 are dimensionless. Invalid positive inputs
// or m2 that is nonfinite or below 1 give ErrInvalidInput; a nonfinite result gives ErrNoValue.
func RayleighRangeM2[T Float](waistRadius T, wavelength T, index T, m2 T) (T, error) {
	if e := checkM2Inputs(waistRadius, wavelength, index, m2); e != nil {
		return 0, e
	}
	k := T(math.Pi) * index
	return cavityValue(T(T(k*waistRadius)*(waistRadius/wavelength)) / m2)
}

// DivergenceHalfAngleM2 returns m2*wavelength/(pi*index*waistRadius) in radians.
// Lengths share a unit; index and m2 are dimensionless. Invalid positive inputs
// or m2 that is nonfinite or below 1 give ErrInvalidInput; a nonfinite result gives ErrNoValue.
func DivergenceHalfAngleM2[T Float](waistRadius T, wavelength T, index T, m2 T) (T, error) {
	if e := checkM2Inputs(waistRadius, wavelength, index, m2); e != nil {
		return 0, e
	}
	k := T(math.Pi) * index
	return cavityValue(T(m2*wavelength) / T(k*waistRadius))
}

// GouyPhaseHermiteGauss returns (m+n+1)*atan2(z,rayleighRange) in radians.
// Lengths share a unit; all uint32 orders are supported. Invalid range or z
// gives ErrInvalidInput; a nonfinite result gives ErrNoValue.
func GouyPhaseHermiteGauss[T Float](rayleighRange T, z T, m uint32, n uint32) (T, error) {
	phase, e := GouyPhase(rayleighRange, z)
	if e != nil {
		return 0, e
	}
	return cavityValue(T(float64(m)+float64(n)+1) * phase)
}

// GouyPhaseLaguerreGauss returns (2*p+|l|+1)*atan2(z,rayleighRange) in radians.
// Lengths share a unit; every order including minimum int32 is supported.
// Invalid range or z gives ErrInvalidInput; nonfinite results give ErrNoValue.
func GouyPhaseLaguerreGauss[T Float](rayleighRange T, z T, p uint32, l int32) (T, error) {
	phase, e := GouyPhase(rayleighRange, z)
	if e != nil {
		return 0, e
	}
	return cavityValue(T(2*float64(p)+math.Abs(float64(l))+1) * phase)
}
