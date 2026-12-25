package paraxial

import "math"

// MaxOrder is the largest order accepted for l, m, p and |l| in the mode functions.
const MaxOrder uint32 = 10_000

type modeBeam struct{ w, curv, psi, k float64 }

func newModeBeam(w0, wavelength, index, z float64) (modeBeam, error) {
	zr := math.Pi * index * w0 * (w0 / wavelength)
	if math.IsInf(zr, 0) || math.IsNaN(zr) || zr <= 0 {
		return modeBeam{}, &NoValueError{Reason: "the Rayleigh range is not a finite positive value"}
	}
	h := math.Hypot(z, zr)
	return modeBeam{
		w:    w0 * math.Hypot(1, z/zr),
		curv: (z / h) / h,
		psi:  math.Atan2(z, zr),
		k:    2 * math.Pi * index / wavelength,
	}, nil
}

func checkOrder(name string, order uint32) error {
	if order > MaxOrder {
		return &InvalidInputError{Name: name, Reason: "must not be greater than MAX_ORDER (10000)"}
	}
	return nil
}

func hermiteNormalised(order uint32, s float64) float64 {
	f0 := math.Pow(2/math.Pi, 0.25) * math.Exp(-0.5*s*s)
	if order == 0 {
		return f0
	}
	f1 := math.Sqrt2 * s * f0
	for j := uint32(1); j < order; j++ {
		jf := float64(j)
		next := math.Sqrt(2/(jf+1))*s*f1 - math.Sqrt(jf/(jf+1))*f0
		f0, f1 = f1, next
	}
	return f1
}

func laguerreNormalised(p, a uint32, t float64) float64 {
	var g0 float64
	switch {
	case a == 0:
		g0 = math.Exp(-0.5 * t)
	case t > 0:
		e := -0.5 * t
		for k := uint32(1); k <= a; k++ {
			e += 0.5 * math.Log(t/float64(k))
		}
		g0 = math.Exp(e)
	}
	if p == 0 {
		return g0
	}
	af := float64(a)
	g1 := (1 + af - t) * g0 / math.Sqrt(1+af)
	for n := uint32(1); n < p; n++ {
		nf := float64(n)
		next := ((2*nf+1+af-t)*g1 - math.Sqrt(nf*(nf+af))*g0) / math.Sqrt((nf+1)*(nf+1+af))
		g0, g1 = g1, next
	}
	return g1
}

func modePair[T Float](magnitude, phase float64) (Complex[T], error) {
	re, im := T(magnitude*math.Cos(phase)), T(magnitude*math.Sin(phase))
	if !isFinite(re) || !isFinite(im) {
		return Complex[T]{}, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return NewComplex(re, im), nil
}

func modeSquare[T Float](magnitude float64) (T, error) {
	v := T(magnitude * magnitude)
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
	}
	return v, nil
}

func checkModeBeam[T Float](waist, wavelength, index T) error {
	if err := checkPositive("waist_radius", waist); err != nil {
		return err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return err
	}
	return checkPositive("index", index)
}

func hermiteParts[T Float](l, m uint32, x, y, z, waist, wavelength, index T) (mag, phase float64, err error) {
	if err = checkOrder("l", l); err != nil {
		return
	}
	if err = checkOrder("m", m); err != nil {
		return
	}
	for _, c := range []struct {
		n string
		v T
	}{{"x", x}, {"y", y}, {"z", z}} {
		if err = checkFinite(c.n, c.v); err != nil {
			return
		}
	}
	if err = checkModeBeam(waist, wavelength, index); err != nil {
		return
	}
	b, err := newModeBeam(float64(waist), float64(wavelength), float64(index), float64(z))
	if err != nil {
		return
	}
	xf, yf := float64(x), float64(y)
	s := math.Sqrt2 / b.w
	mag = hermiteNormalised(l, s*xf) * hermiteNormalised(m, s*yf) / b.w
	phase = -0.5*b.k*(xf*xf+yf*yf)*b.curv + float64(l+m+1)*b.psi
	return
}

// HermiteGaussAmplitude returns the complex field of the Hermite-Gauss mode (l, m) at (x, y, z).
// Lengths share one unit and the field has the inverse unit (total power 1). z is measured from
// the waist, waistRadius is the 1/e^2 intensity radius, wavelength is the vacuum value and index
// is dimensionless. Time factor exp(-i k z) is left out; the Gouy phase is +(l+m+1) atan(z/zR).
// It returns ErrInvalidInput for an order above MaxOrder, a nonfinite x, y or z, or a nonfinite
// or nonpositive waistRadius, wavelength or index, and ErrNoValue for a nonfinite result.
func HermiteGaussAmplitude[T Float](l, m uint32, x, y, z, waistRadius, wavelength, index T) (Complex[T], error) {
	mag, phase, err := hermiteParts(l, m, x, y, z, waistRadius, wavelength, index)
	if err != nil {
		return Complex[T]{}, err
	}
	return modePair[T](mag, phase)
}

// HermiteGaussIntensity returns the intensity of the Hermite-Gauss mode (l, m), in length^-2.
// Inputs and errors are those of HermiteGaussAmplitude.
func HermiteGaussIntensity[T Float](l, m uint32, x, y, z, waistRadius, wavelength, index T) (T, error) {
	mag, _, err := hermiteParts(l, m, x, y, z, waistRadius, wavelength, index)
	if err != nil {
		return 0, err
	}
	return modeSquare[T](mag)
}

func laguerreParts[T Float](p uint32, l int32, r, phi, z, waist, wavelength, index T) (mag, phase float64, err error) {
	if err = checkOrder("p", p); err != nil {
		return
	}
	abs := int64(l)
	if abs < 0 {
		abs = -abs
	}
	if abs > MaxOrder {
		err = &InvalidInputError{Name: "l", Reason: "must not be greater than MAX_ORDER (10000) in size"}
		return
	}
	a := uint32(abs & 0xFFFF)
	if err = checkFinite("r", r); err != nil {
		return
	}
	if r < 0 {
		err = &InvalidInputError{Name: "r", Reason: "must not be less than 0"}
		return
	}
	if err = checkFinite("phi", phi); err != nil {
		return
	}
	if err = checkFinite("z", z); err != nil {
		return
	}
	if err = checkModeBeam(waist, wavelength, index); err != nil {
		return
	}
	b, err := newModeBeam(float64(waist), float64(wavelength), float64(index), float64(z))
	if err != nil {
		return
	}
	rf := float64(r)
	t := 2 * (rf / b.w) * (rf / b.w)
	mag = math.Sqrt(2/math.Pi) / b.w * laguerreNormalised(p, a, t)
	phase = -0.5*b.k*rf*rf*b.curv - float64(l)*float64(phi) + (2*float64(p)+float64(a)+1)*b.psi
	return
}

// LaguerreGaussAmplitude returns the complex field of the Laguerre-Gauss mode (p, l) at radius r
// and angle phi (radians) with z from the waist. r must not be negative. Other inputs, units, sign
// rule and errors are those of HermiteGaussAmplitude; the Gouy phase is +(2p+|l|+1) atan(z/zR).
func LaguerreGaussAmplitude[T Float](p uint32, l int32, r, phi, z, waistRadius, wavelength, index T) (Complex[T], error) {
	mag, phase, err := laguerreParts(p, l, r, phi, z, waistRadius, wavelength, index)
	if err != nil {
		return Complex[T]{}, err
	}
	return modePair[T](mag, phase)
}

// LaguerreGaussIntensity returns the intensity of the Laguerre-Gauss mode (p, l), in length^-2.
// Inputs and errors are those of LaguerreGaussAmplitude.
func LaguerreGaussIntensity[T Float](p uint32, l int32, r, phi, z, waistRadius, wavelength, index T) (T, error) {
	mag, _, err := laguerreParts(p, l, r, phi, z, waistRadius, wavelength, index)
	if err != nil {
		return 0, err
	}
	return modeSquare[T](mag)
}

// EllipticalGaussAmplitude returns the complex field of a beam with its own waist and focus
// position on each axis (waistX, waistY, z0X, z0Y). Each axis carries half of the Gouy phase.
// Units, sign rule and errors are those of HermiteGaussAmplitude.
func EllipticalGaussAmplitude[T Float](x, y, z, waistX, waistY, z0X, z0Y, wavelength, index T) (Complex[T], error) {
	for _, c := range []struct {
		n string
		v T
	}{{"x", x}, {"y", y}, {"z", z}} {
		if err := checkFinite(c.n, c.v); err != nil {
			return Complex[T]{}, err
		}
	}
	for _, c := range []struct {
		n string
		v T
	}{{"waist_x", waistX}, {"waist_y", waistY}} {
		if err := checkPositive(c.n, c.v); err != nil {
			return Complex[T]{}, err
		}
	}
	if err := checkFinite("z0_x", z0X); err != nil {
		return Complex[T]{}, err
	}
	if err := checkFinite("z0_y", z0Y); err != nil {
		return Complex[T]{}, err
	}
	if err := checkPositive("wavelength", wavelength); err != nil {
		return Complex[T]{}, err
	}
	if err := checkPositive("index", index); err != nil {
		return Complex[T]{}, err
	}
	wl, n, zf := float64(wavelength), float64(index), float64(z)
	bx, err := newModeBeam(float64(waistX), wl, n, zf-float64(z0X))
	if err != nil {
		return Complex[T]{}, err
	}
	by, err := newModeBeam(float64(waistY), wl, n, zf-float64(z0Y))
	if err != nil {
		return Complex[T]{}, err
	}
	xf, yf := float64(x), float64(y)
	mag := math.Sqrt(2/math.Pi) / math.Sqrt(bx.w*by.w) * math.Exp(-(xf/bx.w)*(xf/bx.w)-(yf/by.w)*(yf/by.w))
	phase := -0.5*bx.k*xf*xf*bx.curv - 0.5*by.k*yf*yf*by.curv + (bx.psi+by.psi)/2
	return modePair[T](mag, phase)
}
