package paraxial

// MeasuredRay is a ray whose height and slope have an uncertainty.
type MeasuredRay[T Float] struct {
	Height, Slope Measured[T]
}

// RayResult holds the height and slope of a traced ray with their uncertainty.
type RayResult[T Float] struct {
	Height, Slope Result[T]
}

// ImageResult holds the distance and magnification of an image with their uncertainty.
type ImageResult[T Float] struct {
	Distance, Magnification Result[T]
}

func rayOut[T Float](res []Result[T], err error) (RayResult[T], error) {
	if err != nil {
		return RayResult[T]{}, err
	}
	return RayResult[T]{Height: res[0], Slope: res[1]}, nil
}

func imageOut[T Float](res []Result[T], err error) (ImageResult[T], error) {
	if err != nil {
		return ImageResult[T]{}, err
	}
	return ImageResult[T]{Distance: res[0], Magnification: res[1]}, nil
}

func plainRay[T Float](r Ray[T], err error) ([]T, error) { return []T{r.Height, r.Slope}, err }

func plainImage[T Float](i Image[T], err error) ([]T, error) {
	return []T{i.Distance, i.Magnification}, err
}

func matrixOf[T Float](x []T, at int) RayMatrix[T] {
	return RayMatrix[T]{A: x[at], B: x[at+1], C: x[at+2], D: x[at+3]}
}

var (
	specPropagation = spec{names: []string{"distance"}, positive: []bool{false}, edge: []float64{0}}
	specThinLens    = spec{
		names: []string{"focal_length"}, positive: []bool{false}, edge: []float64{0},
		pole: func(v []float64) (float64, []float64) { return v[0], []float64{1} },
	}
	specRealTransfer = spec{names: []string{"distance", "height", "slope"}, positive: make([]bool, 3), edge: make([]float64, 3)}
	specTraceRay     = spec{names: []string{"m.a", "m.b", "m.c", "m.d", "ray.height", "ray.slope"}, positive: make([]bool, 6), edge: make([]float64, 6)}
	specMatrixPower  = spec{names: []string{"a", "b", "c", "d"}, positive: make([]bool, 4), edge: make([]float64, 4)}
	specThickLens    = spec{
		names:    []string{"curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"},
		positive: []bool{false, false, true, true, true}, edge: make([]float64, 5),
	}
	specThickFocal = spec{
		names:    specThickLens.names,
		positive: specThickLens.positive, edge: specThickLens.edge,
		pole: thickPower,
	}
	specThinLensImage = spec{
		names: []string{"focal_length", "object_distance"}, positive: make([]bool, 2), edge: make([]float64, 2),
		pole: func(v []float64) (float64, []float64) { return v[1] - v[0], []float64{-1, 1} },
	}
	specSecondary = spec{
		names: []string{"focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"}, positive: make([]bool, 5), edge: make([]float64, 5),
		pole: func(v []float64) (float64, []float64) { return v[2] - v[4], []float64{0, 0, 1, 0, -1} },
	}
)

func propagationCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specPropagation, x, s, r, full,
		func() ([]T, error) { return plainMatrix(Propagation(x[0])) },
		func(_, _ []float64) [][]float64 { return [][]float64{{0}, {1}, {0}, {0}} }))
}

// PropagationU is Propagation with a measured distance.
func PropagationU[T Float](distance Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(distance)
	return propagationCore(x, s, nil, false)
}

// PropagationPropagate is Propagation with slices and a correlation matrix.
func PropagationPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return propagationCore(values, stdDevs, corr, true)
}

func thinLensCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specThinLens, x, s, r, full,
		func() ([]T, error) { return plainMatrix(ThinLens(x[0])) },
		func(v, _ []float64) [][]float64 { return [][]float64{{0}, {0}, {1 / (v[0] * v[0])}, {0}} }))
}

// ThinLensU is ThinLens with a measured focal length.
func ThinLensU[T Float](focalLength Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(focalLength)
	return thinLensCore(x, s, nil, false)
}

// ThinLensPropagate is ThinLens with slices and a correlation matrix.
func ThinLensPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return thinLensCore(values, stdDevs, corr, true)
}

func realTransferCore[T Float](x, s []T, r [][]T, full bool) (RayResult[T], error) {
	return rayOut(runMany(&specRealTransfer, x, s, r, full,
		func() ([]T, error) { return plainRay(RealTransfer(x[0], Ray[T]{Height: x[1], Slope: x[2]})) },
		func(v, _ []float64) [][]float64 { return [][]float64{{v[2], 1, v[0]}, {0, 0, 1}} }))
}

// RealTransferU is RealTransfer with measured inputs, in the same order.
func RealTransferU[T Float](distance Measured[T], ray MeasuredRay[T]) (RayResult[T], error) {
	x, s := splitMeasured(distance, ray.Height, ray.Slope)
	return realTransferCore(x, s, nil, false)
}

// RealTransferPropagate is RealTransfer with slices (distance, height, slope) and a correlation matrix.
func RealTransferPropagate[T Float](values, stdDevs []T, corr [][]T) (RayResult[T], error) {
	return realTransferCore(values, stdDevs, corr, true)
}

func traceRayCore[T Float](x, s []T, r [][]T, full bool) (RayResult[T], error) {
	return rayOut(runMany(&specTraceRay, x, s, r, full,
		func() ([]T, error) { return plainRay(TraceRay(matrixOf(x, 0), Ray[T]{Height: x[4], Slope: x[5]})) },
		func(v, _ []float64) [][]float64 {
			a, b, c, d, y, u := v[0], v[1], v[2], v[3], v[4], v[5]
			return [][]float64{{y, u, 0, 0, a, b}, {0, 0, y, u, c, d}}
		}))
}

// TraceRayU is TraceRay with a measured matrix and ray.
func TraceRayU[T Float](m MeasuredMatrix[T], ray MeasuredRay[T]) (RayResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D, ray.Height, ray.Slope)
	return traceRayCore(x, s, nil, false)
}

// TraceRayPropagate is TraceRay with slices (a, b, c, d, height, slope) and a correlation matrix.
func TraceRayPropagate[T Float](values, stdDevs []T, corr [][]T) (RayResult[T], error) {
	return traceRayCore(values, stdDevs, corr, true)
}

// dualMat is a 2x2 matrix whose entries carry a gradient over the four inputs.
type dualMat [4][5]float64

// mulDual multiplies two dual matrices; column 0 is the value, columns 1 to 4 the gradient.
func mulDual(s, f *dualMat) dualMat {
	var out dualMat
	// Row-major product: out[r][c] = s[r][0]*f[0][c] + s[r][1]*f[1][c].
	for r := 0; r < 2; r++ {
		for c := 0; c < 2; c++ {
			p, q := s[2*r], f[c]
			p2, q2 := s[2*r+1], f[2+c]
			var e [5]float64
			e[0] = p[0]*q[0] + p2[0]*q2[0]
			for g := 1; g < 5; g++ {
				e[g] = p[0]*q[g] + p[g]*q[0] + p2[0]*q2[g] + p2[g]*q2[0]
			}
			out[2*r+c] = e
		}
	}
	return out
}

func powerGradient(v []float64, n uint32) [][]float64 {
	var base dualMat
	for i := 0; i < 4; i++ {
		base[i][0] = v[i]
		base[i][1+i] = 1
	}
	if n == 1 {
		return dualRows(&base)
	}
	result := dualMat{{1}, {0}, {0}, {1}}
	power, remaining := base, n
	for remaining > 0 {
		if remaining&1 != 0 {
			result = mulDual(&power, &result)
		}
		remaining >>= 1
		if remaining > 0 {
			power = mulDual(&power, &power)
		}
	}
	return dualRows(&result)
}

func dualRows(m *dualMat) [][]float64 {
	rows := make([][]float64, 4)
	for i := range rows {
		rows[i] = append([]float64(nil), m[i][1:]...)
	}
	return rows
}

func matrixPowerCore[T Float](x, s []T, r [][]T, n uint32, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specMatrixPower, x, s, r, full,
		func() ([]T, error) { return plainMatrix(MatrixPower(matrixOf(x, 0), n)) },
		func(v, _ []float64) [][]float64 { return powerGradient(v, n) }))
}

// MatrixPowerU is MatrixPower with a measured matrix; the integer n is exact.
func MatrixPowerU[T Float](m MeasuredMatrix[T], n uint32) (MatrixResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D)
	return matrixPowerCore(x, s, nil, n, false)
}

// MatrixPowerPropagate is MatrixPower with the entries a, b, c, d as slices and a correlation matrix.
func MatrixPowerPropagate[T Float](values, stdDevs []T, corr [][]T, n uint32) (MatrixResult[T], error) {
	return matrixPowerCore(values, stdDevs, corr, n, true)
}

// thickPower returns the power of a thick lens and its gradient.
func thickPower(v []float64) (power float64, gradient []float64) {
	c1, c2, t, n, nm := v[0], v[1], v[2], v[3], v[4]
	p1, p2 := (n-nm)*c1, (nm-n)*c2
	p := (p1 + p2) - t*p1*p2/n
	return p, []float64{
		(n - nm) * (1 - t*p2/n),
		(nm - n) * (1 - t*p1/n),
		-p1 * p2 / n,
		c1 - c2 - (t*p2/n)*c1 + (t*p1/n)*c2 + t*p1*p2/(n*n),
		-c1 + c2 + (t*p2/n)*c1 - (t*p1/n)*c2,
	}
}

func thickLensMatrixCore[T Float](x, s []T, r [][]T, full bool) (MatrixResult[T], error) {
	return matrixOut(runMany(&specThickLens, x, s, r, full,
		func() ([]T, error) { return plainMatrix(ThickLensMatrix(x[0], x[1], x[2], x[3], x[4])) },
		func(v, _ []float64) [][]float64 {
			c1, c2, t, n, nm := v[0], v[1], v[2], v[3], v[4]
			p1, p2 := (n-nm)*c1, (nm-n)*c2
			p, dp := thickPower(v)
			a := []float64{-t * (n - nm) / n, 0, -p1 / n, -t*c1/n + t*p1/(n*n), t * c1 / n}
			b := []float64{0, 0, nm / n, -t * nm / (n * n), t / n}
			c := []float64{-dp[0] / nm, -dp[1] / nm, -dp[2] / nm, -dp[3] / nm, -dp[4]/nm + p/(nm*nm)}
			d := []float64{0, -t * (nm - n) / n, -p2 / n, t*c2/n + t*p2/(n*n), -t * c2 / n}
			return [][]float64{a, b, c, d}
		}))
}

// ThickLensMatrixU is ThickLensMatrix with measured inputs, in the same order.
func ThickLensMatrixU[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex Measured[T]) (MatrixResult[T], error) {
	x, s := splitMeasured(curvature1, curvature2, thickness, lensIndex, mediumIndex)
	return thickLensMatrixCore(x, s, nil, false)
}

// ThickLensMatrixPropagate is ThickLensMatrix with slices and a correlation matrix.
func ThickLensMatrixPropagate[T Float](values, stdDevs []T, corr [][]T) (MatrixResult[T], error) {
	return thickLensMatrixCore(values, stdDevs, corr, true)
}

func thickLensFocalCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specThickFocal, x, s, r, full,
		func() (T, error) { return ThickLensFocalLength(x[0], x[1], x[2], x[3], x[4]) },
		func(v []float64, f float64) []float64 {
			p, dp := thickPower(v)
			nm, q := v[4], p*p
			return []float64{-nm * dp[0] / q, -nm * dp[1] / q, -nm * dp[2] / q, -nm * dp[3] / q, f/nm - nm*dp[4]/q}
		})
}

// ThickLensFocalLengthU is ThickLensFocalLength with measured inputs, in the same order.
func ThickLensFocalLengthU[T Float](curvature1, curvature2, thickness, lensIndex, mediumIndex Measured[T]) (Result[T], error) {
	x, s := splitMeasured(curvature1, curvature2, thickness, lensIndex, mediumIndex)
	return thickLensFocalCore(x, s, nil, false)
}

// ThickLensFocalLengthPropagate is ThickLensFocalLength with slices and a correlation matrix.
func ThickLensFocalLengthPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return thickLensFocalCore(values, stdDevs, corr, true)
}

func thinLensImageCore[T Float](x, s []T, r [][]T, full bool) (ImageResult[T], error) {
	return imageOut(runMany(&specThinLensImage, x, s, r, full,
		func() ([]T, error) { return plainImage(ThinLensImage(x[0], x[1])) },
		func(v, _ []float64) [][]float64 {
			f, o := v[0], v[1]
			q := (o - f) * (o - f)
			return [][]float64{{o * o / q, -f * f / q}, {-o / q, f / q}}
		}))
}

// ThinLensImageU is ThinLensImage with measured inputs, in the same order.
func ThinLensImageU[T Float](focalLength, objectDistance Measured[T]) (ImageResult[T], error) {
	x, s := splitMeasured(focalLength, objectDistance)
	return thinLensImageCore(x, s, nil, false)
}

// ThinLensImagePropagate is ThinLensImage with slices and a correlation matrix.
func ThinLensImagePropagate[T Float](values, stdDevs []T, corr [][]T) (ImageResult[T], error) {
	return thinLensImageCore(values, stdDevs, corr, true)
}

func secondarySpectrumCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specSecondary, x, s, r, full,
		func() (T, error) { return SecondarySpectrum(x[0], x[1], x[2], x[3], x[4]) },
		func(v []float64, o float64) []float64 {
			q := v[2] - v[4]
			return []float64{(v[1] - v[3]) / q, v[0] / q, -o / q, -v[0] / q, o / q}
		})
}

// SecondarySpectrumU is SecondarySpectrum with measured inputs, in the same order.
func SecondarySpectrumU[T Float](focalLength, partial1, abbe1, partial2, abbe2 Measured[T]) (Result[T], error) {
	x, s := splitMeasured(focalLength, partial1, abbe1, partial2, abbe2)
	return secondarySpectrumCore(x, s, nil, false)
}

// SecondarySpectrumPropagate is SecondarySpectrum with slices and a correlation matrix.
func SecondarySpectrumPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return secondarySpectrumCore(values, stdDevs, corr, true)
}
