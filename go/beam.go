package paraxial

import (
	"math"
	"strings"
)

func finiteFields[T Float](v ...T) error {
	for _, x := range v {
		if !isFinite(x) {
			return &NoValueError{Reason: "a result field is not finite"}
		}
	}
	return nil
}

func qLaw[T Float](m RayMatrix[T], q Complex[T]) (Complex[T], error) {
	nr, ni, dr, di := T(m.A*q.Re)+m.B, T(m.A*q.Im), T(m.C*q.Re)+m.D, T(m.C*q.Im)
	if abs(dr) <= 0 && abs(di) <= 0 {
		return Complex[T]{}, &NoValueError{Reason: "C q + D is zero"}
	}
	var re, im T
	if abs(dr) >= abs(di) {
		r := di / dr
		d := dr + T(di*r)
		re = (nr + T(ni*r)) / d
		im = (ni - T(nr*r)) / d
	} else {
		r := dr / di
		d := T(dr*r) + di
		re = (T(nr*r) + ni) / d
		im = (T(ni*r) - nr) / d
	}
	return NewComplex(re, im), finiteFields(re, im)
}

// TransformQ returns q'=(Aq+B)/(Cq+D) using Smith division. q and B use
// length units, C inverse length. Invalid m or q gives ErrInvalidInput;
// a zero denominator or nonfinite result gives ErrNoValue.
func TransformQ[T Float](m RayMatrix[T], q Complex[T]) (Complex[T], error) {
	if e := firstError(checkMatrix("m", m), invalidWhen(!isFinite(q.Re) || !isFinite(q.Im), "q", "both parts must be finite"), invalidWhen(q.Im <= 0, "q", "the imaginary part must be greater than 0")); e != nil {
		return Complex[T]{}, e
	}
	return qLaw(m, q)
}

// WaistAfterSystem applies the q law to -position+i*pi*n*w0²/wavelength,
// returning radius=sqrt(wavelength*Im(q')/(pi*nOut)) and position=-Re(q').
// Lengths share a unit; wavelength is in vacuum, indices dimensionless.
// Invalid inputs give ErrInvalidInput; nonphysical/nonfinite results give ErrNoValue.
func WaistAfterSystem[T Float](m RayMatrix[T], waist Waist[T], wavelength T, indexIn T, indexOut T) (Waist[T], error) {
	if e := firstError(checkMatrix("m", m), invalidWhen(!isFinite(waist.Radius) || waist.Radius <= 0, "waist", "the radius must be finite and greater than 0"), invalidWhen(!isFinite(waist.Position), "waist", "the position must be finite"), checkNamed(checkPositive[T], "wavelength index_in index_out", wavelength, indexIn, indexOut)); e != nil {
		return Waist[T]{}, e
	}
	zr := T(T(T(math.Pi)*indexIn)*waist.Radius) * (waist.Radius / wavelength)
	q, e := qLaw(m, NewComplex(-waist.Position, zr))
	if e != nil {
		return Waist[T]{}, e
	}
	if q.Im <= 0 {
		return Waist[T]{}, &NoValueError{Reason: "the output q has no positive imaginary part"}
	}
	r := T(sqrt(wavelength/T(T(math.Pi)*indexOut)) * sqrt(q.Im))
	return NewWaist(r, -q.Re), finiteFields(r, -q.Re)
}

// ModeOverlap returns 4*Im(q1)*Im(q2)/|q1-conj(q2)|², dimensionless power
// coupling for coaxial beams in one medium and length unit. Invalid q1/q2
// gives ErrInvalidInput; nonfinite results give ErrNoValue.
func ModeOverlap[T Float](q1 Complex[T], q2 Complex[T]) (T, error) {
	if e := firstError(checkQ("q1", q1), checkQ("q2", q2)); e != nil {
		return 0, e
	}
	d, a, b := q1.Re-q2.Re, q1.Im, q2.Im
	if !isFinite(d) {
		d, a, b = T(q1.Re*T(0.5))-T(q2.Re*T(0.5)), T(q1.Im*T(0.5)), T(q2.Im*T(0.5))
	}
	scale := fmax(fmax(abs(d), a), b)
	x, a, b := d/scale, a/scale, b/scale
	norm := hypot(x, a+b)
	r := T(T(2)*a/norm) * T(T(2)*b/norm)
	return fmin(r, T(1)), finiteFields(r)
}

// ModeMatchingDistances returns (f+(w1/w2)X,f+(w2/w1)X), where
// X=sqrt((f-f0)(f+f0)), f0=pi*n*w1*w2/wavelength. All lengths share a unit;
// wavelength is in vacuum. Nonpositive/nonfinite inputs give ErrInvalidInput;
// f<f0 or nonfinite results give ErrNoValue.
func ModeMatchingDistances[T Float](waistIn T, waistOut T, focalLength T, wavelength T, index T) (T, T, error) {
	if e := checkNamed(checkPositive[T], "waist_in waist_out focal_length wavelength index", waistIn, waistOut, focalLength, wavelength, index); e != nil {
		return 0, 0, e
	}
	f0 := T(T(T(math.Pi)*index)*waistIn) * (waistOut / wavelength)
	if e := finiteFields(f0); e != nil {
		return 0, 0, e
	}
	if focalLength < f0 {
		return 0, 0, &NoValueError{Reason: "focal length is below the matching threshold"}
	}
	x := T(sqrt(focalLength-f0)*sqrt(focalLength)) * sqrt(T(1)+f0/focalLength)
	d1, d2 := focalLength+T((waistIn/waistOut)*x), focalLength+T((waistOut/waistIn)*x)
	return d1, d2, finiteFields(d1, d2)
}

// checkNamed retains argument order for groups with the same domain rule.
func checkNamed[T Float](check func(string, T) error, names string, values ...T) error {
	for i, name := range strings.Fields(names) {
		if e := check(name, values[i]); e != nil {
			return e
		}
	}
	return nil
}

func invalidWhen(b bool, name, reason string) error {
	if b {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}
func checkQ[T Float](name string, q Complex[T]) error {
	return invalidWhen(!isFinite(q.Re) || !isFinite(q.Im) || q.Im <= 0, name, "finite parts and positive imaginary part required")
}

// firstError selects the first invalid argument; validators have no side effects.
func firstError(checks ...error) error {
	for _, e := range checks {
		if e != nil {
			return e
		}
	}
	return nil
}
