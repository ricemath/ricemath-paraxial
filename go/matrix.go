package paraxial

import (
	"cmp"
	"math"
)

// product computes second*first, rounding products before sums to avoid fusion.
func product[T Float](s, f RayMatrix[T]) RayMatrix[T] {
	return NewRayMatrix(T(s.A*f.A)+T(s.B*f.C), T(s.A*f.B)+T(s.B*f.D), T(s.C*f.A)+T(s.D*f.C), T(s.C*f.B)+T(s.D*f.D))
}

func matrixValue[T Float](m RayMatrix[T], inputErrors ...error) (RayMatrix[T], error) {
	if e := cmp.Or(inputErrors...); e != nil {
		return RayMatrix[T]{}, e
	}
	return m, finiteFields(m.A, m.B, m.C, m.D)
}

func rayValue[T Float](r Ray[T], inputErrors ...error) (Ray[T], error) {
	if e := cmp.Or(inputErrors...); e != nil {
		return Ray[T]{}, e
	}
	return r, finiteFields(r.Height, r.Slope)
}

// Propagation returns [[1,distance],[0,1]] (signed length); nonfinite distance gives ErrInvalidInput.
func Propagation[T Float](distance T) (RayMatrix[T], error) {
	return matrixValue(NewRayMatrix(T(1), distance, T(0), T(1)), checkFinite("distance", distance))
}

// ThinLens returns [[1,0],[-1/f,1]] (signed focal length f); nonfinite/zero f gives ErrInvalidInput, overflow ErrNoValue.
func ThinLens[T Float](focalLength T) (RayMatrix[T], error) {
	return matrixValue(NewRayMatrix(T(1), T(0), -(T(1)/focalLength), T(1)), checkNonZero("focal_length", focalLength))
}

// CurvedMirror returns unfolded [[1,0],[-2*c,1]] (inverse length c, concave positive); nonfinite c gives ErrInvalidInput, overflow ErrNoValue.
func CurvedMirror[T Float](curvature T) (RayMatrix[T], error) {
	return matrixValue(NewRayMatrix(T(1), T(0), -(curvature*T(2)), T(1)), checkFinite("curvature", curvature))
}

// CurvedInterface returns [[1,0],[(n1-n2)*c/n2,n1/n2]]: c is inverse length (centre after surface positive), n dimensionless.
// Nonfinite curvature or nonpositive/nonfinite indices give ErrInvalidInput; overflow gives ErrNoValue.
func CurvedInterface[T Float](curvature T, indexBefore T, indexAfter T) (RayMatrix[T], error) {
	return matrixValue(NewRayMatrix(T(1), T(0), T((indexBefore-indexAfter)*curvature)/indexAfter, indexBefore/indexAfter), checkFinite("curvature", curvature), checkPositive("index_before", indexBefore), checkPositive("index_after", indexAfter))
}

// Compose returns second*first, with first met first. A/D are dimensionless, B length, C inverse length.
// Nonfinite inputs give ErrInvalidInput (second before first); nonfinite outputs give ErrNoValue.
func Compose[T Float](second RayMatrix[T], first RayMatrix[T]) (RayMatrix[T], error) {
	return matrixValue(product(second, first), checkMatrix("second", second), checkMatrix("first", first))
}

// GrinMedium returns [[cos(gL),L*sinc(gL)],[-g*sin(gL),cos(gL)]]: L is length, g nonnegative inverse length.
// Nonfinite inputs/negative g give ErrInvalidInput; nonfinite gL/output gives ErrNoValue; g=0 gives propagation.
func GrinMedium[T Float](length T, gradient T) (RayMatrix[T], error) {
	if e := cmp.Or(checkFinite("length", length), checkFinite("gradient", gradient), invalidWhen(gradient < 0, "gradient", "must be nonnegative")); e != nil {
		return RayMatrix[T]{}, e
	}
	if abs(gradient) <= 0 {
		return Propagation(length)
	}
	x := gradient * length
	if e := finiteFields(x); e != nil {
		return RayMatrix[T]{}, e
	}
	s, c := T(math.Sin(float64(x))), T(math.Cos(float64(x)))
	sinc := s / x
	if abs(x) < T(1e-4) {
		sinc = T(1) - T(x*x)/T(6)
	}
	return matrixValue(NewRayMatrix(c, length*sinc, -gradient*s, c))
}

// MatrixPower returns m^n by binary exponentiation (identity for n=0, exactly m for n=1); A/D/n dimensionless, B length, C inverse length.
// Nonfinite m gives ErrInvalidInput even for n=0; intermediate overflow gives ErrNoValue.
func MatrixPower[T Float](m RayMatrix[T], n uint32) (RayMatrix[T], error) {
	if e := checkMatrix("m", m); e != nil {
		return RayMatrix[T]{}, e
	}
	if n == 1 {
		return m, nil
	}
	result, power := RayMatrixIdentity[T](), m
	var e error
	for n > 0 && e == nil {
		if n&1 != 0 {
			result, e = matrixValue(product(power, result))
		}
		n >>= 1
		if n > 0 && e == nil {
			power, e = matrixValue(product(power, power))
		}
	}
	return matrixValue(result, e)
}

// SystemMatrix returns elements[last]*...*elements[0] (empty: identity); A/D dimensionless, B length, C inverse length.
// All inputs are checked before multiplication.
// Nonfinite elements give ErrInvalidInput named elements; nonfinite output gives ErrNoValue.
func SystemMatrix[T Float](elements []RayMatrix[T]) (RayMatrix[T], error) {
	for _, e := range elements {
		if err := checkMatrix("elements", e); err != nil {
			return RayMatrix[T]{}, err
		}
	}
	m := RayMatrixIdentity[T]()
	for _, e := range elements {
		m = product(e, m)
	}
	return matrixValue(m)
}

// TraceRay returns (A*y+B*u,C*y+D*u), height in length units, slope dimensionless.
// Nonfinite m or ray gives ErrInvalidInput in that order; nonfinite output gives ErrNoValue.
func TraceRay[T Float](m RayMatrix[T], ray Ray[T]) (Ray[T], error) {
	return rayValue(NewRay(T(m.A*ray.Height)+T(m.B*ray.Slope), T(m.C*ray.Height)+T(m.D*ray.Slope)), checkMatrix("m", m), checkRay("ray", ray))
}

// RealRefract returns vertex-plane Snell refraction: d'=mu*d+g*n, g=(1-mu²)/(cos(r)+mu*cos(i)).
// Curvature is inverse length, indices dimensionless, height length, slope tan(U). Nonfinite inputs
// or nonpositive indices give ErrInvalidInput in argument order; missed near sphere branch,
// total internal reflection, backward incidence/output or nonfinite results give ErrNoValue.
func RealRefract[T Float](curvature T, indexBefore T, indexAfter T, ray Ray[T]) (Ray[T], error) {
	if e := cmp.Or(checkFinite("curvature", curvature), checkPositive("index_before", indexBefore), checkPositive("index_after", indexAfter), checkRay("ray", ray)); e != nil {
		return Ray[T]{}, e
	}
	c, y, t := curvature, ray.Height, ray.Slope
	m := T(1) / sqrt(T(1)+T(t*t))
	l := t * m
	b := m - T(T(c*y)*l)
	disc := T(b*b) - T(T(c*y)*T(c*y))
	if disc < 0 || b <= 0 {
		return Ray[T]{}, &NoValueError{Reason: "the ray does not meet the near branch of the sphere"}
	}
	s := T(T(c*y)*y) / (b + sqrt(disc))
	py, pz := y+T(s*l), s*m
	ny, nz := T(0)-T(c*py), T(1)-T(c*pz)
	cosI, sinI := T(l*ny)+T(m*nz), T(l*nz)-T(m*ny)
	mu := indexBefore / indexAfter
	k := T(1) - T(T(mu*mu)*T(sinI*sinI))
	if cosI <= 0 || k < 0 {
		return Ray[T]{}, &NoValueError{Reason: "total internal reflection or no forward incidence"}
	}
	cosR := sqrt(k)
	g := (T((indexAfter-indexBefore)*(indexAfter+indexBefore)) / T(indexAfter*indexAfter)) / (cosR + T(mu*cosI))
	dy, dz := T(mu*l)+T(g*ny), T(mu*m)+T(g*nz)
	if dz <= 0 {
		return Ray[T]{}, &NoValueError{Reason: "the refracted ray is not travelling forward"}
	}
	slope := dy / dz
	return rayValue(NewRay(py-T(pz*slope), slope))
}

// RealTransfer returns (y+distance*slope,slope) for slope tan(U), distance/height in length units.
// Nonfinite distance/ray gives ErrInvalidInput in argument order; nonfinite output gives ErrNoValue.
func RealTransfer[T Float](distance T, ray Ray[T]) (Ray[T], error) {
	return rayValue(NewRay(ray.Height+T(distance*ray.Slope), ray.Slope), checkFinite("distance", distance), checkRay("ray", ray))
}

// Determinant returns dimensionless A*D-B*C (n1/n2); nonfinite m gives ErrInvalidInput, nonfinite output ErrNoValue.
func Determinant[T Float](m RayMatrix[T]) (T, error) {
	if e := checkMatrix("m", m); e != nil {
		return 0, e
	}
	return cavityValue(T(m.A*m.D) - T(m.B*m.C))
}
