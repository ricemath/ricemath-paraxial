package paraxial

import "math"

var specMatch = spec{names: []string{"waist_in", "waist_out", "focal_length", "wavelength", "index"}, positive: []bool{true, true, true, true, true}, edge: []float64{0, 0, 0, 0, 0}}

// DistanceResult holds the two distances of ModeMatchingDistances with their uncertainty.
type DistanceResult[T Float] struct {
	DistanceIn, DistanceOut Result[T]
}

func modeMatchingCore[T Float](x, sd []T, corr [][]T, full bool) (DistanceResult[T], error) {
	// the shared engine gives the checks, plain call and output finish; the gradient is the dual one.
	var gap dual
	res, err := runMany(&specMatch, x, sd, corr, full,
		func() ([]T, error) {
			a, b, e := ModeMatchingDistances(x[0], x[1], x[2], x[3], x[4])
			return []T{a, b}, e
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			f := i[2]
			f0 := dualConst(math.Pi, 5).mul(i[4]).mul(i[0]).mul(i[1].div(i[3]))
			gap = f.sub(f0)
			xx := gap.sqrt().mul(f.sqrt()).mul(dualConst(1, 5).add(f0.div(f)).sqrt())
			return [][]float64{f.add(i[0].div(i[1]).mul(xx)).g, f.add(i[1].div(i[0]).mul(xx)).g}
		})
	if err != nil {
		return DistanceResult[T]{}, err
	}
	u := make([]float64, len(sd))
	for i := range u {
		u[i] = toF64(sd[i])
	}
	for k := range res {
		if res[k].Err == nil && res[k].Warning == nil && gap.v-2*gap.sigma(u) <= 0 {
			res[k].Warning = &Warning{Kind: NearLimit, Input: "focal_length"}
		}
	}
	return DistanceResult[T]{DistanceIn: res[0], DistanceOut: res[1]}, nil
}

// ModeMatchingDistancesU is ModeMatchingDistances with measured inputs, in the same order.
func ModeMatchingDistancesU[T Float](waistIn, waistOut, focalLength, wavelength, index Measured[T]) (DistanceResult[T], error) {
	x, s := splitMeasured(waistIn, waistOut, focalLength, wavelength, index)
	return modeMatchingCore(x, s, nil, false)
}

// ModeMatchingDistancesPropagate is ModeMatchingDistances with slices and a correlation matrix.
func ModeMatchingDistancesPropagate[T Float](values, stdDevs []T, corr [][]T) (DistanceResult[T], error) {
	return modeMatchingCore(values, stdDevs, corr, true)
}
