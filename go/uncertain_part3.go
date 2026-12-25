package paraxial

// CardinalPointsResult holds the seven cardinal quantities with their uncertainty.
type CardinalPointsResult[T Float] struct {
	Power, FrontFocalPoint, BackFocalPoint, FrontPrincipalPoint, BackPrincipalPoint, FrontNodalPoint, BackNodalPoint Result[T]
}

var (
	specSystemImage = spec{names: []string{"m.a", "m.b", "m.c", "m.d", "object_distance"}, positive: make([]bool, 5), edge: make([]float64, 5)}
	specCardinal    = spec{
		names:    []string{"m.a", "m.b", "m.c", "m.d", "index_in", "index_out"},
		positive: []bool{false, false, false, false, true, true}, edge: make([]float64, 6),
	}
	specFromCardinal = spec{
		names:    []string{"power", "front_principal_point", "back_principal_point", "index_in", "index_out"},
		positive: []bool{false, false, false, true, true}, edge: make([]float64, 5),
	}
)

func systemImageCore[T Float](x, s []T, r [][]T, full bool) (ImageResult[T], error) {
	return imageOut(runMany(&specSystemImage, x, s, r, full,
		func() ([]T, error) { return plainImage(SystemImage(matrixOf(x, 0), x[4])) },
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			a, b, c, d, s0 := i[0], i[1], i[2], i[3], i[4]
			den := c.mul(s0).add(d)
			return [][]float64{
				a.mul(s0).add(b).neg().div(den).g,
				a.mul(d).sub(b.mul(c)).div(den).g,
			}
		}))
}

// SystemImageU is SystemImage with a measured matrix and object distance.
func SystemImageU[T Float](m MeasuredMatrix[T], objectDistance Measured[T]) (ImageResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D, objectDistance)
	return systemImageCore(x, s, nil, false)
}

// SystemImagePropagate is SystemImage with slices (a, b, c, d, object distance) and a correlation matrix.
func SystemImagePropagate[T Float](values, stdDevs []T, corr [][]T) (ImageResult[T], error) {
	return systemImageCore(values, stdDevs, corr, true)
}

func cardinalPointsCore[T Float](x, s []T, r [][]T, full bool) (CardinalPointsResult[T], error) {
	res, err := runMany(&specCardinal, x, s, r, full,
		func() ([]T, error) {
			c, e := NewCardinalPoints(matrixOf(x, 0), x[4], x[5])
			return []T{c.Power, c.FrontFocalPoint, c.BackFocalPoint, c.FrontPrincipalPoint, c.BackPrincipalPoint, c.FrontNodalPoint, c.BackNodalPoint}, e
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			a, d, c, n1, n2 := i[0], i[3], i[2], i[4], i[5]
			one := dualConst(1, 6)
			ratio := n1.div(n2)
			return [][]float64{
				n2.mul(c).neg().g, d.div(c).g, a.div(c).neg().g,
				d.sub(ratio).div(c).g, one.sub(a).div(c).g,
				d.sub(one).div(c).g, ratio.sub(a).div(c).g,
			}
		})
	if err != nil {
		return CardinalPointsResult[T]{}, err
	}
	return CardinalPointsResult[T]{res[0], res[1], res[2], res[3], res[4], res[5], res[6]}, nil
}

// CardinalPointsU is CardinalPoints with a measured matrix and measured indices.
func CardinalPointsU[T Float](m MeasuredMatrix[T], indexIn, indexOut Measured[T]) (CardinalPointsResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D, indexIn, indexOut)
	return cardinalPointsCore(x, s, nil, false)
}

// CardinalPointsPropagate is CardinalPoints with slices (a, b, c, d, index in, index out) and a correlation matrix.
func CardinalPointsPropagate[T Float](values, stdDevs []T, corr [][]T) (CardinalPointsResult[T], error) {
	return cardinalPointsCore(values, stdDevs, corr, true)
}

func matrixFromCardinalCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specFromCardinal, x, s, r, full,
		func() ([]T, error) { return plainMatrix(MatrixFromCardinal(x[0], x[1], x[2], x[3], x[4])) },
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			pw, h1, h2, n1, n2 := i[0], i[1], i[2], i[3], i[4]
			ratio := n1.div(n2)
			c := pw.neg().div(n2)
			a := dualConst(1, 5).sub(c.mul(h2))
			d := ratio.add(c.mul(h1))
			b := a.mul(d).sub(ratio).div(c)
			return [][]float64{a.g, b.g, c.g, d.g}
		}))
}

// MatrixFromCardinalU is MatrixFromCardinal with measured inputs, in the same order.
func MatrixFromCardinalU[T Float](power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(power, frontPrincipalPoint, backPrincipalPoint, indexIn, indexOut)
	return matrixFromCardinalCore(x, s, nil, false)
}

// MatrixFromCardinalPropagate is MatrixFromCardinal with slices and a correlation matrix.
func MatrixFromCardinalPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return matrixFromCardinalCore(values, stdDevs, corr, true)
}
