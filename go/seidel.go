package paraxial

import "cmp"

func seidelFields[T Float](s SeidelSums[T]) error {
	return finiteFields(s.Spherical, s.Coma, s.Astigmatism, s.Petzval, s.Distortion)
}

// SurfaceSeidel returns the five spherical-surface sums: -A²h Δ(u/n),
// -A Abar h Δ(u/n), -Abar²h Δ(u/n), -H²c Δ(1/n), and
// Abar hbar c (2h Abar-hbar A) Δ(1/n)-Abar³h Δ(1/n²), where
// A=n(hc+u), Abar=n(hbar c+ubar), H=h Abar-hbar A.
// Curvature is inverse length; heights and sums are length; indices and slopes
// are dimensionless. Rays precede refraction. ErrInvalidInput names the first
// nonfinite input or nonpositive index; nonfinite sums give ErrNoValue.
func SurfaceSeidel[T Float](curvature T, indexBefore T, indexAfter T, marginal Ray[T], chief Ray[T]) (SeidelSums[T], error) {
	if e := cmp.Or(checkFinite("curvature", curvature), checkPositive("index_before", indexBefore), checkPositive("index_after", indexAfter), checkRay("marginal", marginal), checkRay("chief", chief)); e != nil {
		return SeidelSums[T]{}, e
	}
	c, n, n2 := curvature, indexBefore, indexAfter
	h, u, hb, ub := marginal.Height, marginal.Slope, chief.Height, chief.Slope
	a := n * (T(h*c) + u)
	ab := n * (T(hb*c) + ub)
	nn := n * n2
	dn := (n - n2) / nn
	dn2 := T((n-n2)*(n+n2)) / T(nn*nn)
	du := T(a*dn2) - T(T(h*c)*dn)
	lag := T(ab*h) - T(a*hb)
	hab := h * ab
	s := SeidelSums[T]{
		Spherical: -(a * a * h * du), Coma: -(a * ab * h * du), Astigmatism: -(ab * ab * h * du),
		Petzval:    -(lag * lag * c * dn),
		Distortion: T(ab*hb*c*((hab+hab)-T(hb*a))*dn) - T(ab*ab*ab*h*dn2),
	}
	return s, seidelFields(s)
}

func checkSeidelSystem[T Float](curvatures, indices, gaps []T, marginal, chief Ray[T]) error {
	for _, c := range curvatures {
		if e := checkFinite("curvatures", c); e != nil {
			return e
		}
	}
	if len(indices) == 0 || len(indices)-1 != len(curvatures) {
		return &InvalidInputError{Name: "indices", Reason: "expected s + 1 indices"}
	}
	for _, n := range indices {
		if e := checkPositive("indices", n); e != nil {
			return e
		}
	}
	if len(gaps) != max(len(curvatures)-1, 0) {
		return &InvalidInputError{Name: "gaps", Reason: "expected s - 1 gaps, or none for s = 0"}
	}
	for _, g := range gaps {
		if e := checkFinite("gaps", g); e != nil {
			return e
		}
	}
	return cmp.Or(checkRay("marginal", marginal), checkRay("chief", chief))
}

func advanceSeidelRays[T Float](c, n, n2, gap T, marginal, chief Ray[T]) (Ray[T], Ray[T], error) {
	m, e := CurvedInterface(c, n, n2)
	if e != nil {
		return Ray[T]{}, Ray[T]{}, e
	}
	space, e := Propagation(gap)
	if e != nil {
		return Ray[T]{}, Ray[T]{}, e
	}
	marginal, e = TraceRay(m, marginal)
	if e != nil {
		return Ray[T]{}, Ray[T]{}, e
	}
	marginal, e = TraceRay(space, marginal)
	if e != nil {
		return Ray[T]{}, Ray[T]{}, e
	}
	chief, e = TraceRay(m, chief)
	if e != nil {
		return Ray[T]{}, Ray[T]{}, e
	}
	chief, e = TraceRay(space, chief)
	return marginal, chief, e
}

// SystemSeidel returns the traversal-order sum of SurfaceSeidel, refracting
// and propagating both rays between surfaces. Curvatures are inverse length,
// gaps and heights are signed length, slopes and positive indices dimensionless;
// all five sums are length. An empty system returns zeros with one index.
// ErrInvalidInput names the first invalid curvature, indices (s+1), gaps
// (max(s-1,0)), or ray, in that order; nonfinite results give ErrNoValue.
func SystemSeidel[T Float](curvatures []T, indices []T, gaps []T, marginal Ray[T], chief Ray[T]) (SeidelSums[T], error) {
	if e := checkSeidelSystem(curvatures, indices, gaps, marginal, chief); e != nil {
		return SeidelSums[T]{}, e
	}
	var total SeidelSums[T]
	for i, c := range curvatures {
		s, e := SurfaceSeidel(c, indices[i], indices[i+1], marginal, chief)
		if e != nil {
			return SeidelSums[T]{}, e
		}
		total.Spherical += s.Spherical
		total.Coma += s.Coma
		total.Astigmatism += s.Astigmatism
		total.Petzval += s.Petzval
		total.Distortion += s.Distortion
		if e = seidelFields(total); e != nil {
			return SeidelSums[T]{}, e
		}
		if i < len(gaps) {
			marginal, chief, e = advanceSeidelRays(c, indices[i], indices[i+1], gaps[i], marginal, chief)
			if e != nil {
				return SeidelSums[T]{}, e
			}
		}
	}
	return total, nil
}

// StopShiftSeidel applies chief′=chief+e marginal, with dimensionless e and
// length-valued sums. I and IV stay fixed; II′=II+e I; III′=III+2e II+e²I;
// V′=V+e(3III+IV)+3e²II+e³I. Nonfinite input sums give ErrNoValue first,
// then nonfinite e gives ErrInvalidInput; nonfinite output gives ErrNoValue.
func StopShiftSeidel[T Float](sums SeidelSums[T], e T) (SeidelSums[T], error) {
	if err := seidelFields(sums); err != nil {
		return SeidelSums[T]{}, err
	}
	if err := checkFinite("e", e); err != nil {
		return SeidelSums[T]{}, err
	}
	s := sums
	e2 := e * e
	shifted := SeidelSums[T]{
		Spherical:   s.Spherical,
		Coma:        s.Coma + T(e*s.Spherical),
		Astigmatism: T(s.Astigmatism+T(T(2)*e*s.Coma)) + T(e2*s.Spherical),
		Petzval:     s.Petzval,
		Distortion:  T(T(s.Distortion+T(e*(T(T(3)*s.Astigmatism)+s.Petzval)))+T(T(3)*e2*s.Coma)) + T(e2*e*s.Spherical),
	}
	return shifted, seidelFields(shifted)
}

func checkSeidelLensIndex[T Float](n T) error {
	return cmp.Or(checkFinite("lens_index", n), invalidWhen(n <= 1, "lens_index", "must be greater than 1"))
}

// ThinLensSeidel returns a thin lens in air with its stop at the lens:
// I=h⁴p³/4 [n²/(n-1)²+(n+2)X²/(n(n-1)²)+4(n+1)XY/(n(n-1))+(3n+2)Y²/n],
// II=h²p²H/2 [(n+1)X/(n(n-1))+(2n+1)Y/n], III=H²p, IV=H²p/n, V=0.
// Here p is inverse length; h, H and sums are length; n, X=(c1+c2)/(c1-c2)
// and Y=(u+u′)/(u-u′) are dimensionless. ErrInvalidInput names the first
// nonfinite input, zero power, or index <=1; nonfinite sums give ErrNoValue.
func ThinLensSeidel[T Float](power T, lensIndex T, shape T, position T, height T, lagrange T) (SeidelSums[T], error) {
	if e := cmp.Or(checkNonZero("power", power), checkSeidelLensIndex(lensIndex), checkFinite("shape", shape), checkFinite("position", position), checkFinite("height", height), checkFinite("lagrange", lagrange)); e != nil {
		return SeidelSums[T]{}, e
	}
	n := lensIndex
	d := n - 1
	ratio := n / d
	hp := height * height * power
	bracket := T(T(T(ratio*ratio)+T((n+2)/(n*d*d)*shape*shape))+T(T(4)*(n+1)/T(n*d)*shape*position)) + T((T(T(3)*n)+2)/n*position*position)
	sums := SeidelSums[T]{
		Spherical:   hp * hp * power * (bracket / 4),
		Coma:        hp * power * lagrange * T(0.5) * (T((n+1)/T(n*d)*shape) + T((T(T(2)*n)+1)/n*position)),
		Astigmatism: lagrange * lagrange * power,
		Petzval:     lagrange * lagrange * power / n,
	}
	return sums, seidelFields(sums)
}

// BestFormShape returns -2(n-1)((n+1)/(n+2))Y, the stationary shape of the
// spherical bracket for either power sign. Index n, position Y and result are
// dimensionless. ErrInvalidInput names the first nonfinite input or index <=1;
// an overflowing shape gives ErrNoValue.
func BestFormShape[T Float](lensIndex T, position T) (T, error) {
	if e := cmp.Or(checkSeidelLensIndex(lensIndex), checkFinite("position", position)); e != nil {
		return 0, e
	}
	n := lensIndex
	v := -((n - 1) * ((n + 1) / (n + 2)) * position) * 2
	return v, finiteFields(v)
}
