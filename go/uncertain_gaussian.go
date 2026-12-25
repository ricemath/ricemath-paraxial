package paraxial

import "math"

var (
	specBeam3 = spec{[]string{"waist_radius", "wavelength", "index"}, []bool{true, true, true}, []float64{0, 0, 0}, nil}
	specM2    = spec{[]string{"waist_radius", "wavelength", "index", "m2"}, []bool{true, true, true, true}, []float64{0, 0, 0, 1}, nil}
	specZ     = spec{[]string{"rayleigh_range", "z"}, []bool{true, false}, []float64{0, 0}, nil}
	specWaist = spec{[]string{"beam_radius", "curvature", "wavelength", "index"}, []bool{true, false, true, true}, []float64{0, 0, 0, 0}, nil}
	specBeamZ = spec{[]string{"waist_radius", "rayleigh_range", "z"}, []bool{true, true, false}, []float64{0, 0, 0}, nil}
)

func rayleighRangeCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specBeam3, x, s, r, full, func() (T, error) { return RayleighRange(x[0], x[1], x[2]) },
		func(v []float64, zr float64) []float64 { return []float64{2 * zr / v[0], -zr / v[1], zr / v[2]} })
}

// RayleighRangeU is RayleighRange with measured inputs, in the same order.
func RayleighRangeU[T Float](waistRadius, wavelength, index Measured[T]) (Result[T], error) {
	x, s := splitMeasured(waistRadius, wavelength, index)
	return rayleighRangeCore(x, s, nil, false)
}

// RayleighRangePropagate is RayleighRange with values, standard deviations and
// an optional correlation matrix (nil is the identity); the gradient is complete.
func RayleighRangePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return rayleighRangeCore(values, stdDevs, corr, true)
}

func beamRadiusCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specBeamZ, x, s, r, full, func() (T, error) { return BeamRadius(x[0], x[1], x[2]) },
		func(v []float64, w float64) []float64 {
			t := v[2] / v[1]
			q := math.Sqrt(1 + t*t)
			return []float64{w / v[0], -v[0] * t * t / (v[1] * q), v[0] * t / (v[1] * q)}
		})
}

// BeamRadiusU is BeamRadius with measured inputs, in the same order.
func BeamRadiusU[T Float](waistRadius, rayleighRange, z Measured[T]) (Result[T], error) {
	x, s := splitMeasured(waistRadius, rayleighRange, z)
	return beamRadiusCore(x, s, nil, false)
}

// BeamRadiusPropagate is BeamRadius with slices and a correlation matrix.
func BeamRadiusPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return beamRadiusCore(values, stdDevs, corr, true)
}

func wavefrontCurvatureCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specZ, x, s, r, full, func() (T, error) { return WavefrontCurvature(x[0], x[1]) },
		func(v []float64, _ float64) []float64 {
			zr, z := v[0], v[1]
			h2 := z*z + zr*zr
			return []float64{-2 * z * zr / (h2 * h2), (zr*zr - z*z) / (h2 * h2)}
		})
}

// WavefrontCurvatureU is WavefrontCurvature with measured inputs.
func WavefrontCurvatureU[T Float](rayleighRange, z Measured[T]) (Result[T], error) {
	x, s := splitMeasured(rayleighRange, z)
	return wavefrontCurvatureCore(x, s, nil, false)
}

// WavefrontCurvaturePropagate is WavefrontCurvature with slices and a correlation matrix.
func WavefrontCurvaturePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return wavefrontCurvatureCore(values, stdDevs, corr, true)
}

func gouyGradient(v []float64, k float64) []float64 {
	h := math.Hypot(v[0], v[1])
	return []float64{-k * (v[1] / h) / h, k * (v[0] / h) / h}
}

func gouyPhaseCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specZ, x, s, r, full, func() (T, error) { return GouyPhase(x[0], x[1]) },
		func(v []float64, _ float64) []float64 { return gouyGradient(v, 1) })
}

// GouyPhaseU is GouyPhase with measured inputs.
func GouyPhaseU[T Float](rayleighRange, z Measured[T]) (Result[T], error) {
	x, s := splitMeasured(rayleighRange, z)
	return gouyPhaseCore(x, s, nil, false)
}

// GouyPhasePropagate is GouyPhase with slices and a correlation matrix.
func GouyPhasePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return gouyPhaseCore(values, stdDevs, corr, true)
}

func divergenceCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specBeam3, x, s, r, full, func() (T, error) { return DivergenceHalfAngle(x[0], x[1], x[2]) },
		func(v []float64, o float64) []float64 { return []float64{-o / v[0], o / v[1], -o / v[2]} })
}

// DivergenceHalfAngleU is DivergenceHalfAngle with measured inputs.
func DivergenceHalfAngleU[T Float](waistRadius, wavelength, index Measured[T]) (Result[T], error) {
	x, s := splitMeasured(waistRadius, wavelength, index)
	return divergenceCore(x, s, nil, false)
}

// DivergenceHalfAnglePropagate is DivergenceHalfAngle with slices and a correlation matrix.
func DivergenceHalfAnglePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return divergenceCore(values, stdDevs, corr, true)
}

func rayleighM2Core[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specM2, x, s, r, full, func() (T, error) { return RayleighRangeM2(x[0], x[1], x[2], x[3]) },
		func(v []float64, o float64) []float64 { return []float64{2 * o / v[0], -o / v[1], o / v[2], -o / v[3]} })
}

// RayleighRangeM2U is RayleighRangeM2 with measured inputs.
func RayleighRangeM2U[T Float](waistRadius, wavelength, index, m2 Measured[T]) (Result[T], error) {
	x, s := splitMeasured(waistRadius, wavelength, index, m2)
	return rayleighM2Core(x, s, nil, false)
}

// RayleighRangeM2Propagate is RayleighRangeM2 with slices and a correlation matrix.
func RayleighRangeM2Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return rayleighM2Core(values, stdDevs, corr, true)
}

func divergenceM2Core[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specM2, x, s, r, full, func() (T, error) { return DivergenceHalfAngleM2(x[0], x[1], x[2], x[3]) },
		func(v []float64, o float64) []float64 { return []float64{-o / v[0], o / v[1], -o / v[2], o / v[3]} })
}

// DivergenceHalfAngleM2U is DivergenceHalfAngleM2 with measured inputs.
func DivergenceHalfAngleM2U[T Float](waistRadius, wavelength, index, m2 Measured[T]) (Result[T], error) {
	x, s := splitMeasured(waistRadius, wavelength, index, m2)
	return divergenceM2Core(x, s, nil, false)
}

// DivergenceHalfAngleM2Propagate is DivergenceHalfAngleM2 with slices and a correlation matrix.
func DivergenceHalfAngleM2Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return divergenceM2Core(values, stdDevs, corr, true)
}

func hermiteCore[T Float](x, s []T, r [][]T, full bool, m, n uint32) (Result[T], error) {
	k := float64(m) + float64(n) + 1
	return runOne(&specZ, x, s, r, full, func() (T, error) { return GouyPhaseHermiteGauss(x[0], x[1], m, n) },
		func(v []float64, _ float64) []float64 { return gouyGradient(v, k) })
}

// GouyPhaseHermiteGaussU is GouyPhaseHermiteGauss with measured real inputs; m and n stay exact.
func GouyPhaseHermiteGaussU[T Float](rayleighRange, z Measured[T], m, n uint32) (Result[T], error) {
	x, s := splitMeasured(rayleighRange, z)
	return hermiteCore(x, s, nil, false, m, n)
}

// GouyPhaseHermiteGaussPropagate is GouyPhaseHermiteGauss with slices and a correlation matrix.
func GouyPhaseHermiteGaussPropagate[T Float](values, stdDevs []T, corr [][]T, m, n uint32) (Result[T], error) {
	return hermiteCore(values, stdDevs, corr, true, m, n)
}

func laguerreCore[T Float](x, s []T, r [][]T, full bool, p uint32, l int32) (Result[T], error) {
	k := 2*float64(p) + math.Abs(float64(l)) + 1
	return runOne(&specZ, x, s, r, full, func() (T, error) { return GouyPhaseLaguerreGauss(x[0], x[1], p, l) },
		func(v []float64, _ float64) []float64 { return gouyGradient(v, k) })
}

// GouyPhaseLaguerreGaussU is GouyPhaseLaguerreGauss with measured real inputs; p and l stay exact.
func GouyPhaseLaguerreGaussU[T Float](rayleighRange, z Measured[T], p uint32, l int32) (Result[T], error) {
	x, s := splitMeasured(rayleighRange, z)
	return laguerreCore(x, s, nil, false, p, l)
}

// GouyPhaseLaguerreGaussPropagate is GouyPhaseLaguerreGauss with slices and a correlation matrix.
func GouyPhaseLaguerreGaussPropagate[T Float](values, stdDevs []T, corr [][]T, p uint32, l int32) (Result[T], error) {
	return laguerreCore(values, stdDevs, corr, true, p, l)
}

// WaistResult holds the two outputs of WaistFromBeam with their uncertainty.
type WaistResult[T Float] struct {
	Radius, Position Result[T]
}

func waistCore[T Float](x, s []T, r [][]T, full bool) (WaistResult[T], error) {
	res, err := runMany(&specWaist, x, s, r, full,
		func() ([]T, error) {
			w, e := WaistFromBeam(x[0], x[1], x[2], x[3])
			return []T{w.Radius, w.Position}, e
		},
		func(v, o []float64) [][]float64 {
			w, c, l, n := v[0], v[1], v[2], v[3]
			k := l / (math.Pi * n)
			b := k / (w * w)
			h := math.Hypot(c, b)
			h2 := h * h
			h4 := h2 * h2
			zr := b / h2
			db0, db2, db3 := -2*b/w, b/l, -b/n
			a := (c*c - b*b) / h4
			g := -2 * b * c / h4
			twoR := 2 * o[0]
			dk2, dk3 := k/l, -k/n
			radius := []float64{k * (a * db0) / twoR, k * g / twoR, (dk2*zr + k*(a*db2)) / twoR, (dk3*zr + k*(a*db3)) / twoR}
			return [][]float64{radius, {-(g * db0), a, -(g * db2), -(g * db3)}}
		})
	if err != nil {
		return WaistResult[T]{}, err
	}
	return WaistResult[T]{Radius: res[0], Position: res[1]}, nil
}

// WaistFromBeamU is WaistFromBeam with measured inputs.
func WaistFromBeamU[T Float](beamRadius, curvature, wavelength, index Measured[T]) (WaistResult[T], error) {
	x, s := splitMeasured(beamRadius, curvature, wavelength, index)
	return waistCore(x, s, nil, false)
}

// WaistFromBeamPropagate is WaistFromBeam with slices and a correlation matrix.
func WaistFromBeamPropagate[T Float](values, stdDevs []T, corr [][]T) (WaistResult[T], error) {
	return waistCore(values, stdDevs, corr, true)
}
