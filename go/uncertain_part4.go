package paraxial

import "math"

// MeasuredComplex is a complex beam parameter with a measured real and imaginary part.
type MeasuredComplex[T Float] struct {
	Re, Im Measured[T]
}

// QResult holds a complex beam parameter with the uncertainty of each part.
type QResult[T Float] struct {
	Re, Im Result[T]
}

var (
	specTransformQ = spec{
		names:    []string{"m.a", "m.b", "m.c", "m.d", "q.re", "q.im"},
		positive: []bool{false, false, false, false, false, true}, edge: make([]float64, 6),
		pole: func(v []float64) (float64, []float64) {
			dr, di := v[2]*v[4]+v[3], v[2]*v[5]
			h := math.Hypot(dr, di)
			gr, gi := 0.0, 0.0
			if h > 0 {
				gr, gi = dr/h, di/h
			}
			return h, []float64{0, 0, gr*v[4] + gi*v[5], gr, gr * v[2], gi * v[2]}
		},
	}
	specModeOverlap = spec{
		names:    []string{"q1.re", "q1.im", "q2.re", "q2.im"},
		positive: []bool{false, true, false, true}, edge: make([]float64, 4),
	}
	specRoundTrip = spec{
		names:    []string{"m.a", "m.b", "m.c", "m.d"},
		positive: make([]bool, 4), edge: make([]float64, 4),
		pole: func(v []float64) (float64, []float64) { return v[1], []float64{0, 1, 0, 0} },
	}
)

func qOut[T Float](res []Result[T], err error) (QResult[T], error) {
	if err != nil {
		return QResult[T]{}, err
	}
	return QResult[T]{Re: res[0], Im: res[1]}, nil
}

func transformQCore[T Float](x, s []T, r [][]T, full bool) (QResult[T], error) {
	return qOut(runMany(specTransformQ, x, s, r, full,
		func() ([]T, error) {
			q, e := TransformQ(matrixOf(x, 0), NewComplex(x[4], x[5]))
			return []T{q.Re, q.Im}, e
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			a, b, c, d, qr, qi := i[0], i[1], i[2], i[3], i[4], i[5]
			nr, ni := a.mul(qr).add(b), a.mul(qi)
			dr, di := c.mul(qr).add(d), c.mul(qi)
			den := dr.mul(dr).add(di.mul(di))
			return [][]float64{
				nr.mul(dr).add(ni.mul(di)).div(den).g,
				ni.mul(dr).sub(nr.mul(di)).div(den).g,
			}
		}))
}

// TransformQU is TransformQ with a measured matrix and a measured q.
func TransformQU[T Float](m MeasuredMatrix[T], q MeasuredComplex[T]) (QResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D, q.Re, q.Im)
	return transformQCore(x, s, nil, false)
}

// TransformQPropagate is TransformQ with slices (a, b, c, d, q.re, q.im) and a correlation matrix.
func TransformQPropagate[T Float](values, stdDevs []T, corr [][]T) (QResult[T], error) {
	return transformQCore(values, stdDevs, corr, true)
}

func modeOverlapCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(specModeOverlap, x, s, r, full,
		func() (T, error) { return ModeOverlap(NewComplex(x[0], x[1]), NewComplex(x[2], x[3])) },
		func(v []float64, _ float64) []float64 {
			i := dualInputs(v)
			dx, sum := i[0].sub(i[2]), i[1].add(i[3])
			four := dualConst(4, 4)
			return four.mul(i[1]).mul(i[3]).div(dx.mul(dx).add(sum.mul(sum))).g
		})
}

// ModeOverlapU is ModeOverlap with two measured beam parameters.
func ModeOverlapU[T Float](q1, q2 MeasuredComplex[T]) (Result[T], error) {
	x, s := splitMeasured(q1.Re, q1.Im, q2.Re, q2.Im)
	return modeOverlapCore(x, s, nil, false)
}

// ModeOverlapPropagate is ModeOverlap with slices (q1.re, q1.im, q2.re, q2.im) and a correlation matrix.
func ModeOverlapPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return modeOverlapCore(values, stdDevs, corr, true)
}

// warnStabilityEdge adds near_limit on "a" when |t|+2*sigma(t) >= 1 for t=(a+d)/2.
func warnStabilityEdge[T Float](res []Result[T], x, s []T, corr [][]T) {
	r, err := checkCorrelation(corr, 4)
	if err != nil {
		return
	}
	u := make([]float64, 4)
	v := make([]float64, 4)
	for i := range u {
		u[i], v[i] = toF64(s[i]), toF64(x[i])
	}
	sig := propagateStd([]float64{0.5, 0, 0, 0.5}, specRoundTrip.inputs(v, u), r)
	t := (v[0] + v[3]) / 2
	if sig > 0 && math.Abs(t)+2*sig >= 1 {
		for k := range res {
			if res[k].Warning == nil {
				res[k].Warning = &Warning{Kind: NearLimit, Input: "m.a"}
			}
		}
	}
}

func roundTripQCore[T Float](x, s []T, r [][]T, full bool) (QResult[T], error) {
	res, err := runMany(specRoundTrip, x, s, r, full,
		func() ([]T, error) {
			q, e := RoundTripQ(matrixOf(x, 0))
			return []T{q.Re, q.Im}, e
		},
		func(v, _ []float64) [][]float64 {
			i := dualInputs(v)
			a, b, d := i[0], i[1], i[3]
			half, one := dualConst(0.5, 4), dualConst(1, 4)
			t := a.add(d).mul(half)
			sq := one.sub(t.mul(t))
			h := d.sub(a).mul(half)
			den := h.mul(h).add(sq)
			sign := 1.0
			if v[1] < 0 {
				sign = -1
			}
			return [][]float64{
				b.mul(h).div(den).g,
				b.mul(dualConst(sign, 4)).mul(sq.sqrt()).div(den).g,
			}
		})
	if err == nil {
		warnStabilityEdge(res, x, s, r)
	}
	return qOut(res, err)
}

// RoundTripQU is RoundTripQ with a measured matrix.
func RoundTripQU[T Float](m MeasuredMatrix[T]) (QResult[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D)
	return roundTripQCore(x, s, nil, false)
}

// RoundTripQPropagate is RoundTripQ with slices (a, b, c, d) and a correlation matrix.
func RoundTripQPropagate[T Float](values, stdDevs []T, corr [][]T) (QResult[T], error) {
	return roundTripQCore(values, stdDevs, corr, true)
}

func roundTripScalar[T Float](x, s []T, r [][]T, full bool, plain func(RayMatrix[T]) (T, error), grad func(v []float64) []float64) (Result[T], error) {
	res, err := runMany(specRoundTrip, x, s, r, full,
		func() ([]T, error) {
			p, e := plain(matrixOf(x, 0))
			return []T{p}, e
		},
		func(v, _ []float64) [][]float64 { return [][]float64{grad(v)} })
	if err != nil {
		return Result[T]{}, err
	}
	warnStabilityEdge(res, x, s, r)
	return res[0], nil
}

func roundTripGouyCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return roundTripScalar(x, s, r, full, RoundTripGouy[T], func(v []float64) []float64 {
		t := (v[0] + v[3]) / 2
		sq := math.Sqrt((1 - t) * (1 + t))
		k := 0.5 / sq
		if v[1] > 0 {
			k = -k
		}
		return []float64{k, 0, 0, k}
	})
}

// RoundTripGouyU is RoundTripGouy with a measured matrix.
func RoundTripGouyU[T Float](m MeasuredMatrix[T]) (Result[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D)
	return roundTripGouyCore(x, s, nil, false)
}

// RoundTripGouyPropagate is RoundTripGouy with slices (a, b, c, d) and a correlation matrix.
func RoundTripGouyPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return roundTripGouyCore(values, stdDevs, corr, true)
}

func roundTripStabilityCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return roundTripScalar(x, s, r, full, RoundTripStability[T], func([]float64) []float64 { return []float64{0.5, 0, 0, 0.5} })
}

// RoundTripStabilityU is RoundTripStability with a measured matrix.
func RoundTripStabilityU[T Float](m MeasuredMatrix[T]) (Result[T], error) {
	x, s := splitMeasured(m.A, m.B, m.C, m.D)
	return roundTripStabilityCore(x, s, nil, false)
}

// RoundTripStabilityPropagate is RoundTripStability with slices (a, b, c, d) and a correlation matrix.
func RoundTripStabilityPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return roundTripStabilityCore(values, stdDevs, corr, true)
}
