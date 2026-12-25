package paraxial

import "math"

// MatrixResult holds the four entries of a ray matrix with their uncertainty.
type MatrixResult[T Float] struct {
	A, B, C, D Result[T]
}

func matrixOut[T Float](res []Result[T], err error) (MatrixResult[T], error) {
	if err != nil {
		return MatrixResult[T]{}, err
	}
	return MatrixResult[T]{A: res[0], B: res[1], C: res[2], D: res[3]}, nil
}

var (
	specMirror    = spec{names: []string{"curvature"}, positive: []bool{false}, edge: []float64{0}}
	specInterface = spec{names: []string{"curvature", "index_before", "index_after"}, positive: []bool{false, true, true}, edge: []float64{0, 0, 0}}
	specGrin      = spec{names: []string{"length", "gradient"}, positive: []bool{false, true}, edge: []float64{0, 0}}
)

func plainMatrix[T Float](m RayMatrix[T], err error) ([]T, error) {
	return []T{m.A, m.B, m.C, m.D}, err
}

func curvedMirrorCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specMirror, x, s, r, full,
		func() ([]T, error) { return plainMatrix(CurvedMirror(x[0])) },
		func(_, _ []float64) [][]float64 { return [][]float64{{0}, {0}, {-2}, {0}} }))
}

// CurvedMirrorU is CurvedMirror with a measured curvature.
func CurvedMirrorU[T Float](curvature Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(curvature)
	return curvedMirrorCore(x, s, nil, false)
}

// CurvedMirrorPropagate is CurvedMirror with slices and a correlation matrix.
func CurvedMirrorPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return curvedMirrorCore(values, stdDevs, corr, true)
}

func curvedInterfaceCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specInterface, x, s, r, full,
		func() ([]T, error) { return plainMatrix(CurvedInterface(x[0], x[1], x[2])) },
		func(v, _ []float64) [][]float64 {
			k, n1, n2 := v[0], v[1], v[2]
			return [][]float64{
				{0, 0, 0},
				{0, 0, 0},
				{(n1 - n2) / n2, k / n2, -k * n1 / (n2 * n2)},
				{0, 1 / n2, -n1 / (n2 * n2)},
			}
		}))
}

// CurvedInterfaceU is CurvedInterface with measured inputs, in the same order.
func CurvedInterfaceU[T Float](curvature, indexBefore, indexAfter Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(curvature, indexBefore, indexAfter)
	return curvedInterfaceCore(x, s, nil, false)
}

// CurvedInterfacePropagate is CurvedInterface with slices and a correlation matrix.
func CurvedInterfacePropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return curvedInterfaceCore(values, stdDevs, corr, true)
}

func grinMediumCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specGrin, x, s, r, full,
		func() ([]T, error) { return plainMatrix(GrinMedium(x[0], x[1])) },
		func(v, _ []float64) [][]float64 {
			l, g := v[0], v[1]
			z := g * l
			sn, cs := math.Sin(z), math.Cos(z)
			// d/dg of sin(z)/g; a series where z is small (the seam at gradient 0 is smooth).
			var db float64
			if math.Abs(z) < 1e-3 {
				db = l * l * z * (-1.0/3.0 + z*z/30.0)
			} else {
				db = (z*cs - sn) / (g * g)
			}
			return [][]float64{
				{-g * sn, -l * sn},
				{cs, db},
				{-g * g * cs, -sn - z*cs},
				{-g * sn, -l * sn},
			}
		}))
}

// GrinMediumU is GrinMedium with measured inputs, in the same order.
func GrinMediumU[T Float](length, gradient Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(length, gradient)
	return grinMediumCore(x, s, nil, false)
}

// GrinMediumPropagate is GrinMedium with slices and a correlation matrix.
func GrinMediumPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return grinMediumCore(values, stdDevs, corr, true)
}
