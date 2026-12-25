package paraxial

// MeasuredSeidelSums holds five Seidel sums that each have an uncertainty.
type MeasuredSeidelSums[T Float] struct {
	Spherical, Coma, Astigmatism, Petzval, Distortion Measured[T]
}

// SeidelResult holds the five Seidel sums with the uncertainty of each.
type SeidelResult[T Float] struct {
	Spherical, Coma, Astigmatism, Petzval, Distortion Result[T]
}

var (
	specSurfaceSeidel = spec{
		names:    []string{"curvature", "index_before", "index_after", "marginal_height", "marginal_slope", "chief_height", "chief_slope"},
		positive: []bool{false, true, true, false, false, false, false}, edge: make([]float64, 7),
	}
	specStopShiftSeidel = spec{
		names:    []string{"spherical", "coma", "astigmatism", "petzval", "distortion", "e"},
		positive: make([]bool, 6), edge: make([]float64, 6),
	}
	specThinLensSeidel = spec{
		names:    []string{"power", "lens_index", "shape", "position", "height", "lagrange"},
		positive: []bool{false, true, false, false, false, false}, edge: []float64{0, 1, 0, 0, 0, 0},
	}
)

func seidelOut[T Float](res []Result[T], err error) (SeidelResult[T], error) {
	if err != nil {
		return SeidelResult[T]{}, err
	}
	return SeidelResult[T]{res[0], res[1], res[2], res[3], res[4]}, nil
}

func plainSeidel[T Float](s SeidelSums[T], err error) ([]T, error) {
	return []T{s.Spherical, s.Coma, s.Astigmatism, s.Petzval, s.Distortion}, err
}

func dualRowsOf(o ...dual) [][]float64 {
	r := make([][]float64, len(o))
	for i := range o {
		r[i] = o[i].g
	}
	return r
}

func surfaceSeidelCore[T Float](x, s []T, r [][]T, full bool) (SeidelResult[T], error) {
	return seidelOut(runMany(&specSurfaceSeidel, x, s, r, full,
		func() ([]T, error) {
			return plainSeidel(SurfaceSeidel(x[0], x[1], x[2], Ray[T]{Height: x[3], Slope: x[4]}, Ray[T]{Height: x[5], Slope: x[6]}))
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			c, n, n2, h, u, hb, ub := i[0], i[1], i[2], i[3], i[4], i[5], i[6]
			a := n.mul(h.mul(c).add(u))
			ab := n.mul(hb.mul(c).add(ub))
			nn := n.mul(n2)
			dn := n.sub(n2).div(nn)
			dn2 := n.sub(n2).mul(n.add(n2)).div(nn.mul(nn))
			du := a.mul(dn2).sub(h.mul(c).mul(dn))
			lag := ab.mul(h).sub(a.mul(hb))
			hab := h.mul(ab)
			return dualRowsOf(
				a.mul(a).mul(h).mul(du).neg(),
				a.mul(ab).mul(h).mul(du).neg(),
				ab.mul(ab).mul(h).mul(du).neg(),
				lag.mul(lag).mul(c).mul(dn).neg(),
				ab.mul(hb).mul(c).mul(hab.add(hab).sub(hb.mul(a))).mul(dn).sub(ab.mul(ab).mul(ab).mul(h).mul(dn2)),
			)
		}))
}

// SurfaceSeidelU is SurfaceSeidel with measured inputs.
func SurfaceSeidelU[T Float](curvature, indexBefore, indexAfter Measured[T], marginal, chief MeasuredRay[T]) (SeidelResult[T], error) {
	x, s := splitMeasured(curvature, indexBefore, indexAfter, marginal.Height, marginal.Slope, chief.Height, chief.Slope)
	return surfaceSeidelCore(x, s, nil, false)
}

// SurfaceSeidelPropagate is SurfaceSeidel with slices (curvature, index_before, index_after,
// marginal height, marginal slope, chief height, chief slope) and a correlation matrix.
func SurfaceSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error) {
	return surfaceSeidelCore(values, stdDevs, corr, true)
}

func stopShiftSeidelCore[T Float](x, s []T, r [][]T, full bool) (SeidelResult[T], error) {
	return seidelOut(runMany(&specStopShiftSeidel, x, s, r, full,
		func() ([]T, error) {
			return plainSeidel(StopShiftSeidel(SeidelSums[T]{x[0], x[1], x[2], x[3], x[4]}, x[5]))
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			s0, s1, s2, s3, s4, e := i[0], i[1], i[2], i[3], i[4], i[5]
			two, three := dualConst(2, 6), dualConst(3, 6)
			e2 := e.mul(e)
			return dualRowsOf(
				s0,
				s1.add(e.mul(s0)),
				s2.add(two.mul(e).mul(s1)).add(e2.mul(s0)),
				s3,
				s4.add(e.mul(three.mul(s2).add(s3))).add(three.mul(e2).mul(s1)).add(e2.mul(e).mul(s0)),
			)
		}))
}

// StopShiftSeidelU is StopShiftSeidel with measured sums and a measured e.
func StopShiftSeidelU[T Float](sums MeasuredSeidelSums[T], e Measured[T]) (SeidelResult[T], error) {
	x, s := splitMeasured(sums.Spherical, sums.Coma, sums.Astigmatism, sums.Petzval, sums.Distortion, e)
	return stopShiftSeidelCore(x, s, nil, false)
}

// StopShiftSeidelPropagate is StopShiftSeidel with slices (the five sums, e) and a correlation matrix.
func StopShiftSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error) {
	return stopShiftSeidelCore(values, stdDevs, corr, true)
}

func thinLensSeidelCore[T Float](x, s []T, r [][]T, full bool) (SeidelResult[T], error) {
	return seidelOut(runMany(&specThinLensSeidel, x, s, r, full,
		func() ([]T, error) { return plainSeidel(ThinLensSeidel(x[0], x[1], x[2], x[3], x[4], x[5])) },
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			power, n, shape, pos, height, lag := i[0], i[1], i[2], i[3], i[4], i[5]
			one, two, three, four := dualConst(1, 6), dualConst(2, 6), dualConst(3, 6), dualConst(4, 6)
			d := n.sub(one)
			ratio := n.div(d)
			hp := height.mul(height).mul(power)
			t1 := ratio.mul(ratio)
			t2 := n.add(two).div(n.mul(d).mul(d)).mul(shape).mul(shape)
			t3 := four.mul(n.add(one)).div(n.mul(d)).mul(shape).mul(pos)
			t4 := three.mul(n).add(two).div(n).mul(pos).mul(pos)
			bracket := t1.add(t2).add(t3).add(t4)
			comaIn := n.add(one).div(n.mul(d)).mul(shape).add(two.mul(n).add(one).div(n).mul(pos))
			return dualRowsOf(
				hp.mul(hp).mul(power).mul(bracket.div(four)),
				hp.mul(power).mul(lag).scale(0.5).mul(comaIn),
				lag.mul(lag).mul(power),
				lag.mul(lag).mul(power).div(n),
				dualConst(0, 6),
			)
		}))
}

// ThinLensSeidelU is ThinLensSeidel with measured inputs.
func ThinLensSeidelU[T Float](power, lensIndex, shape, position, height, lagrange Measured[T]) (SeidelResult[T], error) {
	x, s := splitMeasured(power, lensIndex, shape, position, height, lagrange)
	return thinLensSeidelCore(x, s, nil, false)
}

// ThinLensSeidelPropagate is ThinLensSeidel with slices (power, lens_index, shape, position,
// height, lagrange) and a correlation matrix.
func ThinLensSeidelPropagate[T Float](values, stdDevs []T, corr [][]T) (SeidelResult[T], error) {
	return thinLensSeidelCore(values, stdDevs, corr, true)
}
