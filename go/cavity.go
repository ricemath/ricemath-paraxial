package paraxial

import (
	"cmp"
	"math"
)

type cavityTerms[T Float] struct {
	u1, g1, g2, p, q, den T
	confocal              bool
}

func cavityFactors[T Float](length, c1, c2 T) (cavityTerms[T], error) {
	u1, u2 := T(length*c1), T(length*c2)
	g1, g2 := 1-u1, 1-u2
	p, s, m := T(g1*g2), u1+u2, T(u1*u2)
	q, den := s-m, s-(m+m)
	confocal := abs(g1) <= 0 && abs(g2) <= 0
	if confocal || (p > 0 && q > 0) {
		return cavityTerms[T]{u1, g1, g2, p, q, den, confocal}, nil
	}
	return cavityTerms[T]{}, &NoValueError{Reason: "the cavity is not stable"}
}

func checkCavity[T Float](length, c1, c2 T) error {
	return cmp.Or(checkPositive("length", length), checkFinite("curvature_1", c1), checkFinite("curvature_2", c2))
}

// GParameter returns dimensionless g=1-length*curvature. Length is positive,
// curvature finite in inverse length. Invalid inputs give ErrInvalidInput;
// a nonfinite result gives ErrNoValue.
func GParameter[T Float](length T, curvature T) (T, error) {
	if e := cmp.Or(checkPositive("length", length), checkFinite("curvature", curvature)); e != nil {
		return 0, e
	}
	return cavityValue(T(1) - T(length*curvature))
}

func cavityValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not finite"}
	}
	return v, nil
}

// CavityWaist returns w0=sqrt((lambda*L/pi)*sqrt(p*q)/|den|) and
// position=L*g2*(1-g1)/den, where p=g1*g2, q=1-p, den=g1+g2-2*p.
// Lengths share a unit; curvatures use inverse length. Invalid inputs give
// ErrInvalidInput; instability or nonfinite fields give ErrNoValue.
// The symmetric confocal limit has w0=sqrt(lambda*L/(2*pi)), position=L/2.
func CavityWaist[T Float](length T, curvature1 T, curvature2 T, wavelength T) (Waist[T], error) {
	if e := cmp.Or(checkCavity(length, curvature1, curvature2), checkPositive("wavelength", wavelength)); e != nil {
		return Waist[T]{}, e
	}
	t, e := cavityFactors(length, curvature1, curvature2)
	if e != nil {
		return Waist[T]{}, e
	}
	var radius, position T
	if t.confocal {
		radius = sqrt(T((wavelength*length)/T(math.Pi)) * T(0.5))
		position = length * T(0.5)
	} else {
		radius = sqrt(T((wavelength*length)/T(math.Pi)) * T(T(sqrt(t.p)*sqrt(t.q))/abs(t.den)))
		position = T(length*T(t.g2*t.u1)) / t.den
	}
	return NewWaist(radius, position), finiteFields(radius, position)
}

// MirrorSpotRadii returns w1=sqrt((lambda*L/pi)*sqrt(g2/(g1*(1-g1*g2))));
// w2 exchanges g1 and g2. Lengths share a unit, curvatures use inverse length.
// Invalid inputs give ErrInvalidInput; instability/nonfinite fields give ErrNoValue.
// The symmetric confocal limit gives both spots sqrt(lambda*L/pi).
func MirrorSpotRadii[T Float](length T, curvature1 T, curvature2 T, wavelength T) (T, T, error) {
	if e := cmp.Or(checkCavity(length, curvature1, curvature2), checkPositive("wavelength", wavelength)); e != nil {
		return 0, 0, e
	}
	t, e := cavityFactors(length, curvature1, curvature2)
	if e != nil {
		return 0, 0, e
	}
	k := T(wavelength*length) / T(math.Pi)
	var x, y T
	if t.confocal {
		x = sqrt(k)
		y = x
	} else {
		x = sqrt(k * sqrt(t.g2/T(t.g1*t.q)))
		y = sqrt(k * sqrt(t.g1/T(t.g2*t.q)))
	}
	return x, y, finiteFields(x, y)
}

// GouyPhaseOnePass returns atan2(sqrt(1-g1*g2),sign(g1)*sqrt(g1*g2))
// in radians. Length is positive; curvatures are finite in inverse length.
// Invalid inputs give ErrInvalidInput; instability/nonfinite phase give ErrNoValue.
func GouyPhaseOnePass[T Float](length T, curvature1 T, curvature2 T) (T, error) {
	if e := checkCavity(length, curvature1, curvature2); e != nil {
		return 0, e
	}
	t, e := cavityFactors(length, curvature1, curvature2)
	if e != nil {
		return 0, e
	}
	root := sqrt(t.p)
	if t.g1 < 0 {
		root = -root
	}
	return cavityValue(atan2(sqrt(t.q), root))
}

// RoundTripStability returns dimensionless t=(A+D)/2 for a caller-supplied
// determinant-one matrix. B uses length, C inverse length.
// Nonfinite elements give ErrInvalidInput; |t|>=1 or B=0 gives ErrNoValue.
func RoundTripStability[T Float](m RayMatrix[T]) (T, error) {
	if e := checkMatrix("m", m); e != nil {
		return 0, e
	}
	trace := T(m.A*T(0.5)) + T(m.D*T(0.5))
	if abs(trace) >= 1 || abs(m.B) <= 0 {
		return 0, &NoValueError{Reason: "the round-trip matrix has no stable mode"}
	}
	return trace, nil
}

// RoundTripQ returns q in length units, with 1/q=(D-A)/(2*B)-i*sqrt(1-t²)/|B|,
// t=(A+D)/2, for a determinant-one matrix. Nonfinite elements give ErrInvalidInput;
// instability, B=0 or a nonrepresentable positive mode gives ErrNoValue.
func RoundTripQ[T Float](m RayMatrix[T]) (Complex[T], error) {
	t, e := RoundTripStability(m)
	if e != nil {
		return Complex[T]{}, e
	}
	s := sqrt(T(1-t) * T(1+t))
	h := T(m.D*T(0.5)) - T(m.A*T(0.5))
	norm := hypot(h, s)
	re, im := T((m.B/norm)*(h/norm)), T((abs(m.B)/norm)*(s/norm))
	if e := finiteFields(re, im); e != nil {
		return Complex[T]{}, e
	}
	if im <= 0 {
		return Complex[T]{}, &NoValueError{Reason: "the mode has no representable positive imaginary part"}
	}
	return NewComplex(re, im), nil
}

// RoundTripGouy returns atan2(sqrt(1-t²),t) for B>0, otherwise 2*pi minus
// that phase, in radians. Matrix units are as in RoundTripStability.
// Nonfinite elements give ErrInvalidInput; instability or B=0 gives ErrNoValue.
func RoundTripGouy[T Float](m RayMatrix[T]) (T, error) {
	t, e := RoundTripStability(m)
	if e != nil {
		return 0, e
	}
	phase := atan2(sqrt(T(1-t)*T(1+t)), t)
	if m.B > 0 {
		return phase, nil
	}
	return T(T(2)*T(math.Pi)) - phase, nil
}
