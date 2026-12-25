package paraxial

import "math"

// spec describes the inputs of one function for the uncertainty engine: the
// names, whether the range is positive, and the edge of that range.
type spec struct {
	names    []string
	positive []bool
	edge     []float64
	// pole is a quantity whose zero is a pole of the outputs: its value and gradient (nil for none).
	pole func(v []float64) (float64, []float64)
}

func (s *spec) inputs(x, sd []float64) []Input[float64] {
	in := make([]Input[float64], len(s.names))
	for i := range in {
		in[i] = Input[float64]{Name: s.names[i], Positive: s.positive[i]}
		in[i].Measured = Measured[float64]{Value: x[i], StdDev: sd[i]}
	}
	return in
}

// splitMeasured returns the values and standard deviations of the measured inputs.
func splitMeasured[T Float](m ...Measured[T]) (x, s []T) {
	x, s = make([]T, len(m)), make([]T, len(m))
	for i, v := range m {
		x[i], s[i] = v.Value, v.StdDev
	}
	return x, s
}

// runMany runs the Rust order: std_dev check, correlation check, plain error,
// gradient, then the finish of every output. plain returns the output values
// (nil with an error when the plain call fails). grad returns one gradient
// row per output from the widened inputs and outputs. Outputs without a
// correct standard deviation have NaN and Err; the call fails when none is
// available.
func runMany[T Float](sp *spec, x, sd []T, corr [][]T, full bool, plain func() ([]T, error), grad func(v, o []float64) [][]float64) ([]Result[T], error) {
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
	v, u, o := make([]float64, n), make([]float64, n), make([]float64, len(vals))
	for i := range v {
		v[i], u[i] = toF64(x[i]), toF64(sd[i])
	}
	for i := range o {
		o[i] = toF64(vals[i])
	}
	grads := grad(v, o)
	shifted := make([]float64, n)
	for i := range v {
		shifted[i] = v[i] - sp.edge[i]
	}
	in := sp.inputs(shifted, u)
	nan := fromF64[T](math.NaN())
	out := make([]Result[T], len(vals))
	found := false
	if sp.pole != nil {
		q, pg := sp.pole(v)
		if ps := propagateStd(pg, in, r); ps > 0 && math.Abs(q) <= 2*ps {
			return nil, &UnavailableError{Reason: "a denominator is within 2 standard deviations of 0 (a pole)"}
		}
	}
	for k, g := range grads {
		out[k] = finishOutput(vals[k], g, in, u, r, full, nan)
		if out[k].Err == nil {
			found = true
		}
	}
	if !found {
		return nil, &UnavailableError{Reason: "the derivative is not finite"}
	}
	return out, nil
}

// runOne is runMany for one output; an unavailable output is an error.
func runOne[T Float](sp *spec, x, sd []T, corr [][]T, full bool, plain func() (T, error), grad func(v []float64, o float64) []float64) (Result[T], error) {
	res, err := runMany(sp, x, sd, corr, full,
		func() ([]T, error) {
			p, e := plain()
			return []T{p}, e
		},
		func(v, o []float64) [][]float64 { return [][]float64{grad(v, o[0])} })
	if err != nil {
		return Result[T]{}, err
	}
	return res[0], nil
}

// finishOutput builds one output from its value and gradient row.
func finishOutput[T Float](value T, g []float64, in []Input[float64], u []float64, r [][]float64, full bool, nan T) Result[T] {
	unavailable := Result[T]{Value: nan, StdDev: nan, Err: &UnavailableError{Reason: "the derivative is not finite"}}
	for i, gi := range g {
		if (math.IsNaN(gi) || math.IsInf(gi, 0)) && (full || u[i] > 0) {
			return unavailable
		}
	}
	s := propagateStd(g, in, r)
	if math.IsNaN(s) || math.IsInf(s, 0) {
		return unavailable
	}
	gr := make([]T, len(g))
	for i, gi := range g {
		if !math.IsNaN(gi) && !math.IsInf(gi, 0) {
			gr[i] = fromF64[T](gi)
		}
	}
	return Result[T]{Value: value, StdDev: fromF64[T](s), Gradient: gr, Warning: rangeWarning(in)}
}
