package paraxial

var (
	specAbbe    = spec{names: []string{"index_d", "index_f", "index_c"}, positive: []bool{true, true, true}, edge: []float64{0, 0, 0}, pole: func(v []float64) (float64, []float64) { return v[1] - v[2], []float64{0, 1, -1} }}
	specPartial = spec{names: []string{"index_short", "index_long", "index_f", "index_c"}, positive: []bool{true, true, true, true}, edge: []float64{0, 0, 0, 0}, pole: func(v []float64) (float64, []float64) { return v[2] - v[3], []float64{0, 0, 1, -1} }}
	specAxial   = spec{names: []string{"focal_length", "abbe"}, positive: []bool{false, false}, edge: []float64{0, 0}, pole: func(v []float64) (float64, []float64) { return v[1], []float64{0, 1} }}
	specAchro   = spec{names: []string{"power", "abbe_1", "abbe_2"}, positive: []bool{false, false, false}, edge: []float64{0, 0, 0}, pole: func(v []float64) (float64, []float64) { return v[1] - v[2], []float64{0, 1, -1} }}
	specBest    = spec{names: []string{"lens_index", "position"}, positive: []bool{true, false}, edge: []float64{1, 0}}
)

func abbeNumberCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specAbbe, x, s, r, full, func() (T, error) { return AbbeNumber(x[0], x[1], x[2]) },
		func(v []float64, o float64) []float64 {
			d := v[1] - v[2]
			return []float64{1 / d, -o / d, o / d}
		})
}

// AbbeNumberU is AbbeNumber with measured inputs, in the same order.
func AbbeNumberU[T Float](indexD, indexF, indexC Measured[T]) (Result[T], error) {
	x, s := splitMeasured(indexD, indexF, indexC)
	return abbeNumberCore(x, s, nil, false)
}

// AbbeNumberPropagate is AbbeNumber with slices and a correlation matrix.
func AbbeNumberPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return abbeNumberCore(values, stdDevs, corr, true)
}

func partialDispersionCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specPartial, x, s, r, full, func() (T, error) { return PartialDispersion(x[0], x[1], x[2], x[3]) },
		func(v []float64, o float64) []float64 {
			d := v[2] - v[3]
			return []float64{1 / d, -1 / d, -o / d, o / d}
		})
}

// PartialDispersionU is PartialDispersion with measured inputs.
func PartialDispersionU[T Float](indexShort, indexLong, indexF, indexC Measured[T]) (Result[T], error) {
	x, s := splitMeasured(indexShort, indexLong, indexF, indexC)
	return partialDispersionCore(x, s, nil, false)
}

// PartialDispersionPropagate is PartialDispersion with slices and a correlation matrix.
func PartialDispersionPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return partialDispersionCore(values, stdDevs, corr, true)
}

func axialColourCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specAxial, x, s, r, full, func() (T, error) { return AxialColour(x[0], x[1]) },
		func(v []float64, o float64) []float64 { return []float64{1 / v[1], -o / v[1]} })
}

// AxialColourU is AxialColour with measured inputs.
func AxialColourU[T Float](focalLength, abbe Measured[T]) (Result[T], error) {
	x, s := splitMeasured(focalLength, abbe)
	return axialColourCore(x, s, nil, false)
}

// AxialColourPropagate is AxialColour with slices and a correlation matrix.
func AxialColourPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return axialColourCore(values, stdDevs, corr, true)
}

// AchromatResult holds the two powers of AchromatPowers with their uncertainty.
type AchromatResult[T Float] struct {
	Power1, Power2 Result[T]
}

func achromatPowersCore[T Float](x, s []T, r [][]T, full bool) (AchromatResult[T], error) {
	res, err := runMany(&specAchro, x, s, r, full,
		func() ([]T, error) {
			a, b, e := AchromatPowers(x[0], x[1], x[2])
			return []T{a, b}, e
		},
		func(v, _ []float64) [][]float64 {
			p, a1, a2 := v[0], v[1], v[2]
			d := a1 - a2
			return [][]float64{
				{a1 / d, -p * a2 / (d * d), p * a1 / (d * d)},
				{-a2 / d, p * a2 / (d * d), -p * a1 / (d * d)},
			}
		})
	if err != nil {
		return AchromatResult[T]{}, err
	}
	return AchromatResult[T]{Power1: res[0], Power2: res[1]}, nil
}

// AchromatPowersU is AchromatPowers with measured inputs.
func AchromatPowersU[T Float](power, abbe1, abbe2 Measured[T]) (AchromatResult[T], error) {
	x, s := splitMeasured(power, abbe1, abbe2)
	return achromatPowersCore(x, s, nil, false)
}

// AchromatPowersPropagate is AchromatPowers with slices and a correlation matrix.
func AchromatPowersPropagate[T Float](values, stdDevs []T, corr [][]T) (AchromatResult[T], error) {
	return achromatPowersCore(values, stdDevs, corr, true)
}

func bestFormShapeCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specBest, x, s, r, full, func() (T, error) { return BestFormShape(x[0], x[1]) },
		func(v []float64, _ float64) []float64 {
			n, p := v[0], v[1]
			q := (n + 1) / (n + 2)
			dq := 1 / ((n + 2) * (n + 2))
			return []float64{-2 * p * (q + (n-1)*dq), -2 * (n - 1) * q}
		})
}

// BestFormShapeU is BestFormShape with measured inputs.
func BestFormShapeU[T Float](lensIndex, position Measured[T]) (Result[T], error) {
	x, s := splitMeasured(lensIndex, position)
	return bestFormShapeCore(x, s, nil, false)
}

// BestFormShapePropagate is BestFormShape with slices and a correlation matrix.
func BestFormShapePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return bestFormShapeCore(values, stdDevs, corr, true)
}
