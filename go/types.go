package paraxial

// RayMatrix maps (y,u) to (A*y+B*u,C*y+D*u). Fields are unchecked;
// consuming functions return ErrInvalidInput for nonfinite elements.
type RayMatrix[T Float] struct {
	A T // A is the dimensionless height per height.
	B T // B is the height per slope, in length units.
	C T // C is the slope per height, in inverse length units.
	D T // D is the dimensionless slope per slope.
}

// NewRayMatrix returns [[a,b],[c,d]]; b has length units, c inverse length,
// and a and d are dimensionless. It performs no validation and returns no error.
func NewRayMatrix[T Float](a, b, c, d T) RayMatrix[T] {
	return RayMatrix[T]{A: a, B: b, C: c, D: d}
}

// RayMatrixIdentity returns [[1,0],[0,1]], a system of zero length.
// It has no inputs, unit restrictions or errors.
func RayMatrixIdentity[T Float]() RayMatrix[T] { return NewRayMatrix(T(1), T(0), T(0), T(1)) }

// Ray holds (y,dy/dz) in the medium, without validation.
// Consuming functions return ErrInvalidInput for nonfinite fields.
type Ray[T Float] struct {
	Height T // Height is y above the axis, in length units.
	Slope  T // Slope is dy/dz, dimensionless (the paraxial angle in radians).
}

// NewRay returns (height,slope), with height in length units and slope dy/dz
// dimensionless. It performs no validation and returns no error.
func NewRay[T Float](height, slope T) Ray[T] { return Ray[T]{Height: height, Slope: slope} }

// Complex holds Re+i*Im; for q=z+i*zR both fields have length units.
// It is unchecked; beam functions reject nonfinite fields or Im <= 0.
type Complex[T Float] struct {
	Re T // Re is the real part (length for q).
	Im T // Im is the imaginary part (length for q).
}

// NewComplex returns re+i*im; q components use length units.
// It performs no validation and returns no error, even when im <= 0.
func NewComplex[T Float](re, im T) Complex[T] { return Complex[T]{Re: re, Im: im} }

// Waist holds a Gaussian beam waist, without validation. Consuming functions
// reject a nonpositive radius or nonfinite fields with ErrInvalidInput.
type Waist[T Float] struct {
	Radius   T // Radius is w0, the 1/e^2 intensity radius, in length units.
	Position T // Position is the signed length from the reference plane; negative is before it.
}

// NewWaist returns a waist with radius w0 and signed position, in the same
// length unit. It performs no validation and returns no error.
func NewWaist[T Float](radius, position T) Waist[T] {
	return Waist[T]{Radius: radius, Position: position}
}

// Image holds a thin-lens image, 1/f=1/s+1/sPrime. It is a data value;
// the computing function reports ErrNoValue for nonfinite results.
type Image[T Float] struct {
	Distance      T // Distance is sPrime behind the lens, in length units; negative is virtual.
	Magnification T // Magnification is the dimensionless transverse ratio -sPrime/s.
}

// CardinalPoints holds system power and cardinal coordinates along propagation.
// Front coordinates refer to the input plane, back coordinates to the output.
// It is a data value; the computing function reports ErrNoValue for an afocal system.
type CardinalPoints[T Float] struct {
	Power               T // Power is P in inverse length; focal lengths are n1/P and n2/P.
	FrontFocalPoint     T // FrontFocalPoint is F, in length units.
	BackFocalPoint      T // BackFocalPoint is FPrime, in length units.
	FrontPrincipalPoint T // FrontPrincipalPoint is H, in length units.
	BackPrincipalPoint  T // BackPrincipalPoint is HPrime, in length units.
	FrontNodalPoint     T // FrontNodalPoint is N, in length units.
	BackNodalPoint      T // BackNodalPoint is NPrime, in length units.
}

// SeidelSums holds S_I through S_V of a surface, or sums over surfaces.
// All five sums have length units for height/slope rays and dimensionless indices.
// This data type performs no validation and produces no errors.
type SeidelSums[T Float] struct {
	Spherical   T // Spherical is S_I, spherical aberration.
	Coma        T // Coma is S_II, coma.
	Astigmatism T // Astigmatism is S_III, astigmatism.
	Petzval     T // Petzval is S_IV, Petzval field curvature.
	Distortion  T // Distortion is S_V, distortion.
}
