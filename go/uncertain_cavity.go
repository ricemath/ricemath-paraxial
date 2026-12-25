package paraxial

import "math"

// dual is a forward-mode number: a value and its gradient over the inputs.
type dual struct {
	v float64
	g []float64
}

func dualConst(v float64, n int) dual { return dual{v, make([]float64, n)} }

func dualInputs(x []float64) []dual {
	out := make([]dual, len(x))
	for i, v := range x {
		out[i] = dualConst(v, len(x))
		out[i].g[i] = 1
	}
	return out
}

func (a dual) lin(b dual, ca, cb, v float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = ca*a.g[i] + cb*b.g[i]
	}
	return dual{v, g}
}

func (a dual) add(b dual) dual { return a.lin(b, 1, 1, a.v+b.v) }
func (a dual) sub(b dual) dual { return a.lin(b, 1, -1, a.v-b.v) }
func (a dual) mul(b dual) dual { return a.lin(b, b.v, a.v, a.v*b.v) }
func (a dual) div(b dual) dual {
	q := a.v / b.v
	return a.lin(b, 1/b.v, -q/b.v, q)
}

func (a dual) sqrt() dual {
	r := math.Sqrt(a.v)
	return a.lin(a, 0.5/r, 0, r)
}

func (a dual) abs() dual {
	if a.v < 0 {
		return a.lin(a, -1, 0, -a.v)
	}
	return a
}
func (a dual) neg() dual            { return a.lin(a, -1, 0, -a.v) }
func (a dual) scale(k float64) dual { return a.lin(a, k, 0, k*a.v) }

// atan2 returns atan2(a, b).
func (a dual) atan2(b dual) dual {
	h := a.v*a.v + b.v*b.v
	return a.lin(b, b.v/h, -a.v/h, math.Atan2(a.v, b.v))
}

func (a dual) sigma(u []float64) float64 {
	s := 0.0
	for i, g := range a.g {
		s += (g * u[i]) * (g * u[i])
	}
	return math.Sqrt(s)
}

type cavityGeo struct {
	l, g1, g2, p, q, den, u1 dual
	confocal, trap           bool
}

func newCavityGeo(i []dual, u []float64, full bool) cavityGeo {
	n := len(u)
	one := dualConst(1, n)
	l, c1, c2 := i[0], i[1], i[2]
	u1, u2 := l.mul(c1), l.mul(c2)
	g1, g2 := one.sub(u1), one.sub(u2)
	s, m := u1.add(u2), u1.mul(u2)
	q, den := s.sub(m), s.sub(m.add(m))
	confocal := g1.v == 0 && g2.v == 0
	s1, s2 := g1.sigma(u), g2.sigma(u)
	var trap bool
	if confocal {
		trap = full || s1 > 0 || s2 > 0
	} else {
		trap = s1 > 0 && s2 > 0 && math.Abs(g1.v) <= 2*s1 && math.Abs(g2.v) <= 2*s2
	}
	return cavityGeo{l, g1, g2, g1.mul(g2), q, den, u1, confocal, trap}
}

var (
	specCav3 = spec{names: []string{"length", "curvature_1", "curvature_2"}, positive: []bool{true, false, false}, edge: []float64{0, 0, 0}}
	specCav4 = spec{names: []string{"length", "curvature_1", "curvature_2", "wavelength"}, positive: []bool{true, false, false, true}, edge: []float64{0, 0, 0, 0}}
	specGPar = spec{names: []string{"length", "curvature"}, positive: []bool{true, false}, edge: []float64{0, 0}}
)

// cavityRun runs the Rust order for the cavity functions: checks, plain
// call, then one finished output per dual; a trapped point makes every output unavailable.
func cavityRun[T Float](sp *spec, x, sd []T, corr [][]T, full bool, plain func() ([]T, error), outs func(i []dual, g cavityGeo) []dual) ([]Result[T], error) {
	n := len(sp.names)
	if len(x) != n || len(sd) != n {
		return nil, &InvalidInputError{Name: "inputs", Reason: "wrong number of inputs"}
	}
	for i := range sd {
		if !isFinite(sd[i]) || sd[i] < 0 {
			return nil, &BadStdDevError{Input: sp.names[i]}
		}
	}
	r, err := checkCorrelation(corr, n)
	if err != nil {
		return nil, err
	}
	vals, err := plain()
	if err != nil {
		return nil, err
	}
	v, u := make([]float64, n), make([]float64, n)
	for i := range v {
		v[i], u[i] = toF64(x[i]), toF64(sd[i])
	}
	in := sp.inputs(v, u)
	g := newCavityGeo(dualInputs(v), u, full)
	ds := outs(dualInputs(v), g)
	nan := fromF64[T](math.NaN())
	res := make([]Result[T], len(vals))
	for k, d := range ds {
		if g.trap {
			res[k] = Result[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: "the slope depends on the direction at the confocal point"}}
			continue
		}
		res[k] = finishOutput(vals[k], d.g, in, u, r, full, nan)
		if res[k].Err == nil && res[k].Warning == nil && !g.confocal &&
			(g.p.v-2*g.p.sigma(u) <= 0 || g.q.v-2*g.q.sigma(u) <= 0) {
			res[k].Warning = &Warning{Kind: NearLimit, Input: "length"}
		}
	}
	return res, nil
}

func cavitySingle[T Float](res []Result[T], err error) (Result[T], error) {
	if err != nil {
		return Result[T]{}, err
	}
	if res[0].Err != nil {
		return Result[T]{}, res[0].Err
	}
	return res[0], nil
}

func gouyOnePassCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return cavitySingle(cavityRun(&specCav3, x, s, r, full,
		func() ([]T, error) { v, e := GouyPhaseOnePass(x[0], x[1], x[2]); return []T{v}, e },
		func(_ []dual, g cavityGeo) []dual {
			if g.confocal {
				return []dual{dualConst(math.Pi/2, 3)}
			}
			root := g.p.sqrt()
			if g.g1.v < 0 {
				root = root.neg()
			}
			return []dual{g.q.sqrt().atan2(root)}
		}))
}

// GouyPhaseOnePassU is GouyPhaseOnePass with measured inputs.
func GouyPhaseOnePassU[T Float](length, curvature1, curvature2 Measured[T]) (Result[T], error) {
	x, s := splitMeasured(length, curvature1, curvature2)
	return gouyOnePassCore(x, s, nil, false)
}

// GouyPhaseOnePassPropagate is GouyPhaseOnePass with slices and a correlation matrix.
func GouyPhaseOnePassPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return gouyOnePassCore(values, stdDevs, corr, true)
}

func gParameterCore[T Float](x, s []T, r [][]T, full bool) (Result[T], error) {
	return runOne(&specGPar, x, s, r, full, func() (T, error) { return GParameter(x[0], x[1]) },
		func(v []float64, _ float64) []float64 { return []float64{-v[1], -v[0]} })
}

// GParameterU is GParameter with measured inputs.
func GParameterU[T Float](length, curvature Measured[T]) (Result[T], error) {
	x, s := splitMeasured(length, curvature)
	return gParameterCore(x, s, nil, false)
}

// GParameterPropagate is GParameter with slices and a correlation matrix.
func GParameterPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return gParameterCore(values, stdDevs, corr, true)
}

// CavityWaistResult holds the two outputs of CavityWaist with their uncertainty.
type CavityWaistResult[T Float] struct {
	Radius, Position Result[T]
}

func cavityWaistCore[T Float](x, s []T, r [][]T, full bool) (CavityWaistResult[T], error) {
	res, err := cavityRun(&specCav4, x, s, r, full,
		func() ([]T, error) {
			w, e := CavityWaist(x[0], x[1], x[2], x[3])
			return []T{w.Radius, w.Position}, e
		},
		func(i []dual, g cavityGeo) []dual {
			k := i[3].mul(g.l).scale(1 / math.Pi)
			if g.confocal {
				return []dual{k.scale(0.5).sqrt(), g.l.scale(0.5)}
			}
			return []dual{k.mul(g.p.sqrt().mul(g.q.sqrt()).div(g.den.abs())).sqrt(), g.l.mul(g.g2.mul(g.u1)).div(g.den)}
		})
	if err != nil {
		return CavityWaistResult[T]{}, err
	}
	return CavityWaistResult[T]{Radius: res[0], Position: res[1]}, nil
}

// CavityWaistU is CavityWaist with measured inputs.
func CavityWaistU[T Float](length, curvature1, curvature2, wavelength Measured[T]) (CavityWaistResult[T], error) {
	x, s := splitMeasured(length, curvature1, curvature2, wavelength)
	return cavityWaistCore(x, s, nil, false)
}

// CavityWaistPropagate is CavityWaist with slices and a correlation matrix.
func CavityWaistPropagate[T Float](values, stdDevs []T, corr [][]T) (CavityWaistResult[T], error) {
	return cavityWaistCore(values, stdDevs, corr, true)
}

// SpotRadiiResult holds the two spot radii of MirrorSpotRadii with their uncertainty.
type SpotRadiiResult[T Float] struct {
	Spot1, Spot2 Result[T]
}

func mirrorSpotCore[T Float](x, s []T, r [][]T, full bool) (SpotRadiiResult[T], error) {
	res, err := cavityRun(&specCav4, x, s, r, full,
		func() ([]T, error) {
			a, b, e := MirrorSpotRadii(x[0], x[1], x[2], x[3])
			return []T{a, b}, e
		},
		func(i []dual, g cavityGeo) []dual {
			k := i[3].mul(g.l).scale(1 / math.Pi)
			if g.confocal {
				return []dual{k.sqrt(), k.sqrt()}
			}
			return []dual{k.mul(g.g2.div(g.g1.mul(g.q)).sqrt()).sqrt(), k.mul(g.g1.div(g.g2.mul(g.q)).sqrt()).sqrt()}
		})
	if err != nil {
		return SpotRadiiResult[T]{}, err
	}
	return SpotRadiiResult[T]{Spot1: res[0], Spot2: res[1]}, nil
}

// MirrorSpotRadiiU is MirrorSpotRadii with measured inputs.
func MirrorSpotRadiiU[T Float](length, curvature1, curvature2, wavelength Measured[T]) (SpotRadiiResult[T], error) {
	x, s := splitMeasured(length, curvature1, curvature2, wavelength)
	return mirrorSpotCore(x, s, nil, false)
}

// MirrorSpotRadiiPropagate is MirrorSpotRadii with slices and a correlation matrix.
func MirrorSpotRadiiPropagate[T Float](values, stdDevs []T, corr [][]T) (SpotRadiiResult[T], error) {
	return mirrorSpotCore(values, stdDevs, corr, true)
}
