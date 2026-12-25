package paraxial

// MeasuredMatrix is a ray matrix whose four entries have an uncertainty.
type MeasuredMatrix[T Float] struct {
	A, B, C, D Measured[T]
}

var (
	specDeterminant = spec{names: []string{"a", "b", "c", "d"}, positive: []bool{false, false, false, false}, edge: []float64{0, 0, 0, 0}}
	specCompose     = spec{
		names:    []string{"second.a", "second.b", "second.c", "second.d", "first.a", "first.b", "first.c", "first.d"},
		positive: make([]bool, 8), edge: make([]float64, 8),
	}
)

func determinantCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specDeterminant, x, s, r, full,
		func() (T, error) { return Determinant(RayMatrix[T]{A: x[0], B: x[1], C: x[2], D: x[3]}) },
		func(v []float64, _ float64) []float64 { return []float64{v[3], -v[2], -v[1], v[0]} })
}

// DeterminantU is Determinant with a measured matrix.
func DeterminantU[T Float](m MeasuredMatrix[T]) (Result[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D)
	return determinantCore(x, s, nil, false)
}

// DeterminantPropagate is Determinant with the entries a, b, c, d as slices and a correlation matrix.
func DeterminantPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return determinantCore(values, stdDevs, corr, true)
}

func composeCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specCompose, x, s, r, full,
		func() ([]T, error) {
			return plainMatrix(Compose(RayMatrix[T]{A: x[0], B: x[1], C: x[2], D: x[3]}, RayMatrix[T]{A: x[4], B: x[5], C: x[6], D: x[7]}))
		},
		func(v, _ []float64) [][]float64 {
			sa, sb, sc, sd, fa, fb, fc, fd := v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7]
			return [][]float64{
				{fa, fc, 0, 0, sa, 0, sb, 0},
				{fb, fd, 0, 0, 0, sa, 0, sb},
				{0, 0, fa, fc, sc, 0, sd, 0},
				{0, 0, fb, fd, 0, sc, 0, sd},
			}
		}))
}

// ComposeU is Compose with measured matrices.
func ComposeU[T Float](second, first MeasuredMatrix[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(second.A, second.B, second.C, second.D, first.A, first.B, first.C, first.D)
	return composeCore(x, s, nil, false)
}

// ComposePropagate is Compose with the entries second a..d then first a..d as slices and a correlation matrix.
func ComposePropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return composeCore(values, stdDevs, corr, true)
}
