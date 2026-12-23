package paraxial

import (
	"errors"
	"fmt"
	"math"
)

// Measured is one measured number: a value and its standard deviation.
// A StdDev of 0 is an exact input.
type Measured[T Float] struct {
	Value, StdDev T
}

// NewMeasured returns a Measured value. It returns a *BadStdDevError when
// stdDev is negative, infinite or NaN.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !isFinite(stdDev) || stdDev < 0 {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{Value: value, StdDev: stdDev}, nil
}

// Exact returns a Measured value with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// WarningKind is the kind of a Warning.
type WarningKind string

// NearLimit means the nominal value plus or minus 2 standard deviations
// leaves the range of an input, or a seam lies within 2 standard deviations.
const NearLimit WarningKind = "near_limit"

// Warning marks a complete result that needs care.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "kind: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Result is one output with its standard deviation and full gradient.
// When Err is not nil the output is unavailable and Value is NaN.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String formats the result as "v +/- s", with the warning when present.
func (r Result[T]) String() string {
	if r.Err != nil {
		return fmt.Sprintf("%v +/- %v (%v)", r.Value, r.StdDev, r.Err)
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// BadStdDevError reports a standard deviation that is negative, infinite or
// NaN. Input is empty when not known.
type BadStdDevError struct{ Input string }

// Error returns the display text.
func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports an invalid correlation matrix.
type BadCorrelationError struct{ Reason string }

// Error returns the display text.
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output with no correct standard deviation.
type UnavailableError struct{ Reason string }

// Error returns the display text.
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Input is one input of a propagation: its name, measured value and whether
// its range is the positive numbers (edge 0).
type Input[T Float] struct {
	Name     string
	Measured Measured[T]
	Positive bool
}

func checkInputs[T Float](in []Input[T]) error {
	for _, x := range in {
		s := x.Measured.StdDev
		if !isFinite(s) || s < 0 {
			return &BadStdDevError{Input: x.Name}
		}
	}
	for _, x := range in {
		v := x.Measured.Value
		if x.Positive {
			if err := checkPositive(x.Name, v); err != nil {
				return err
			}
		} else if err := checkFinite(x.Name, v); err != nil {
			return err
		}
	}
	return nil
}

func checkCorrelation[T Float](r [][]T, n int) ([][]float64, error) {
	if r == nil {
		return nil, nil
	}
	bad := func(reason string) error { return &BadCorrelationError{Reason: reason} }
	if len(r) != n {
		return nil, bad("has the wrong size")
	}
	a := make([][]float64, n)
	for i, row := range r {
		if len(row) != n {
			return nil, bad("has the wrong size")
		}
		a[i] = make([]float64, n)
		for j, v := range row {
			x := toF64(v)
			if math.IsNaN(x) || math.IsInf(x, 0) {
				return nil, bad("has an element that is not finite")
			}
			a[i][j] = x
		}
	}
	for i := range a {
		if a[i][i] != 1 {
			return nil, bad("has a diagonal element other than 1")
		}
		for j := 0; j < i; j++ {
			if a[i][j] != a[j][i] {
				return nil, bad("is not symmetric")
			}
		}
	}
	if !positiveSemidefinite(a) {
		return nil, bad("is not positive semidefinite")
	}
	return a, nil
}

// positiveSemidefinite runs a Cholesky factorisation with a tolerance.
func positiveSemidefinite(a [][]float64) bool {
	n := len(a)
	const tol = 1e-12
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		d := a[j][j]
		for k := 0; k < j; k++ {
			d -= l[j][k] * l[j][k]
		}
		if d < -tol {
			return false
		}
		for i := j + 1; i < n; i++ {
			s := a[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			if d <= tol {
				if math.Abs(s) > 1e-6 {
					return false
				}
			} else {
				l[i][j] = s / math.Sqrt(d)
			}
		}
		if d > tol {
			l[j][j] = math.Sqrt(d)
		}
	}
	return true
}

// propagateStd returns sqrt(sum_ij g_i g_j u_i u_j r_ij); exact inputs add
// nothing and a nil r is the identity.
func propagateStd[T Float](g []T, in []Input[T], r [][]float64) float64 {
	v := 0.0
	for i := range g {
		ui := toF64(in[i].Measured.StdDev)
		if ui == 0 {
			continue
		}
		for j := range g {
			uj := toF64(in[j].Measured.StdDev)
			if uj == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			v += toF64(g[i]) * toF64(g[j]) * ui * uj * rij
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func rangeWarning[T Float](in []Input[T]) *Warning {
	for _, x := range in {
		m := x.Measured
		if x.Positive && m.StdDev > 0 && toF64(m.Value)-2*toF64(m.StdDev) <= 0 {
			return &Warning{Kind: NearLimit, Input: x.Name}
		}
	}
	return nil
}

func checkGradient[T Float](g []T, in []Input[T], full bool) error {
	if len(g) != len(in) {
		return &InvalidInputError{Name: "gradient", Reason: "must have one element for each input"}
	}
	for i, x := range g {
		if !isFinite(x) && (full || in[i].Measured.StdDev > 0) {
			return &UnavailableError{Reason: "the derivative is not finite"}
		}
	}
	return nil
}

func cleanGradient[T Float](g []T) []T {
	out := make([]T, len(g))
	for i, x := range g {
		if isFinite(x) {
			out[i] = x
		}
	}
	return out
}

// Propagate gives the output value with its standard deviation from the
// exact gradient and the inputs. corr is the correlation matrix, or nil for
// the identity. The gradient has one element for each input, in order.
// An invalid input gives a plain-call error; a nominal value whose
// two-standard-deviation interval leaves its range gives a near_limit Warning.
func Propagate[T Float](value T, gradient []T, inputs []Input[T], corr [][]T) (Result[T], error) {
	if err := checkInputs(inputs); err != nil {
		return Result[T]{}, err
	}
	r, err := checkCorrelation(corr, len(inputs))
	if err != nil {
		return Result[T]{}, err
	}
	if err := checkGradient(gradient, inputs, true); err != nil {
		return Result[T]{}, err
	}
	s := propagateStd(gradient, inputs, r)
	if math.IsInf(s, 0) || math.IsNaN(s) {
		return Result[T]{}, &UnavailableError{Reason: "the derivative is not finite"}
	}
	return Result[T]{
		Value: value, StdDev: fromF64[T](s), Gradient: cleanGradient(gradient),
		Warning: rangeWarning(inputs),
	}, nil
}

// Seam is a branch-deciding quantity of a piecewise function. The branch
// changes where Decider crosses 0; StdDev is its standard deviation and Step
// is the runtime step used to cross the seam.
type Seam[T Float] struct {
	Name                  string
	Decider, StdDev, Step T
}

func (s Seam[T]) near() bool { return abs(s.Decider) <= 2*s.StdDev }

// Branch is one output value and gradient on one combination of seam sides.
type Branch[T Float] struct {
	Value    T
	Gradient []T
}

// SeamOutput is one output that depends on the seams listed in Seams
// (indices into the seam list). Branches has 1<<len(Seams) entries; bit k of
// the index is 1 when Seams[k] is on its positive side (Decider > 0).
type SeamOutput[T Float] struct {
	Seams    []int
	Branches []Branch[T]
}

// seamRatio is the largest runtime step as a fraction of the standard deviation.
const seamRatio = 0.01

func seamOutput[T Float](inputs []Input[T], r [][]float64, seams []Seam[T], o SeamOutput[T]) (Result[T], error) {
	if len(o.Branches) != 1<<len(o.Seams) {
		return Result[T]{}, &InvalidInputError{Name: "branches", Reason: "must have 2^n entries for n seams"}
	}
	nominal := 0
	var near []int
	for bit, si := range o.Seams {
		if si < 0 || si >= len(seams) {
			return Result[T]{}, &InvalidInputError{Name: "seams", Reason: "index out of range"}
		}
		if seams[si].Decider > 0 {
			nominal |= 1 << bit
		}
		if seams[si].near() {
			near = append(near, si)
		}
	}
	for _, b := range o.Branches {
		if err := checkGradient(b.Gradient, inputs, false); err != nil {
			return Result[T]{}, err
		}
	}
	nb := o.Branches[nominal]
	w := rangeWarning(inputs)
	if len(near) == 0 {
		return Result[T]{
			Value: nb.Value, StdDev: fromF64[T](propagateStd(nb.Gradient, inputs, r)),
			Gradient: cleanGradient(nb.Gradient), Warning: w,
		}, nil
	}
	var u, s float64
	best := nominal
	for idx, b := range o.Branches {
		if sd := propagateStd(b.Gradient, inputs, r); sd > u {
			u, best = sd, idx
		}
	}
	for _, si := range near {
		s = math.Max(s, toF64(seams[si].Step))
	}
	if math.IsNaN(s) || s > seamRatio*u {
		return Result[T]{}, &UnavailableError{Reason: "the runtime step at the seam is too large"}
	}
	scale := 1.0
	if u > 0 {
		scale = (u + s) / u
	}
	g := cleanGradient(o.Branches[best].Gradient)
	for i := range g {
		g[i] = fromF64[T](toF64(g[i]) * scale)
	}
	if w == nil {
		w = &Warning{Kind: NearLimit, Input: seams[near[0]].Name}
	}
	return Result[T]{Value: nb.Value, StdDev: fromF64[T](u + s), Gradient: g, Warning: w}, nil
}

// PropagateSeams propagates several outputs that can have seams. An output
// whose seams are all farther than 2 standard deviations uses the branch of
// the deciders. Otherwise all side combinations are considered: the output
// warns near_limit, its standard deviation is u + s (u the largest
// complete-side standard deviation, s the largest step of the near seams) and
// the whole gradient of the largest side is scaled by (u+s)/u (not scaled when
// u is 0). When s is greater than 0.01 u the output has a NaN value and an Err.
// The call gives an error when no output is available.
func PropagateSeams[T Float](inputs []Input[T], corr [][]T, seams []Seam[T], outputs []SeamOutput[T]) ([]Result[T], error) {
	if err := checkInputs(inputs); err != nil {
		return nil, err
	}
	r, err := checkCorrelation(corr, len(inputs))
	if err != nil {
		return nil, err
	}
	nan := fromF64[T](math.NaN())
	res := make([]Result[T], len(outputs))
	available := 0
	var lastErr error
	for k, o := range outputs {
		out, err := seamOutput(inputs, r, seams, o)
		var ue *UnavailableError
		switch {
		case err == nil:
			available++
		case errors.As(err, &ue):
			lastErr = ue
			out = Result[T]{Value: nan, StdDev: nan, Err: ue}
		default:
			return nil, err
		}
		res[k] = out
	}
	if available == 0 && len(outputs) > 0 {
		return res, lastErr
	}
	return res, nil
}
