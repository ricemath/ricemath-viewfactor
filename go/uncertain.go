package viewfactor

import (
	"fmt"
	"math"
)

// Measured is a nominal value with its standard deviation, in one unit.
// StdDev 0 is an exact input. A negative, infinite or NaN StdDev is an error
// when a U or Propagate form receives it.
type Measured[T Float] struct {
	Value, StdDev T
}

// Result is the output of a U or Propagate form. Value has the bits of the plain
// result. Gradient holds the partial derivatives of the output with respect to each
// input, in the order of the plain function (nil when every input is exact in a U
// form). Warning is empty or names the first input that is near a limit. Err repeats
// the error that the form returns.
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       string
	Err           error
}

// String shows the value, the standard deviation and the warning, if any.
func (r Result[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != "" {
		s += " (warning: " + r.Warning + ")"
	}
	return s
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
// Input names the input; it is empty when the input is not known.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not usable.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports that the result has no usable standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// NewMeasured checks the standard deviation and returns the measured number.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if !validStdDev(stdDev) {
		return Measured[T]{}, &BadStdDevError{}
	}
	return Measured[T]{value, stdDev}, nil
}

func validStdDev[T Float](u T) bool {
	f := float64(u)
	return !math.IsNaN(f) && !math.IsInf(f, 0) && f >= 0
}

// kernel holds the derivative code of one function: the input names, the gradient
// at a point and the range (lo, hi) of each input (open ends).
type kernel struct {
	names  []string
	grad   func(x []float64) []float64
	limits func(x []float64) [][2]float64
}

func checkCorr(r [][]float64, n int) error {
	if len(r) != n {
		return &BadCorrelationError{"has the wrong size"}
	}
	for i := range n {
		if len(r[i]) != n {
			return &BadCorrelationError{"has the wrong size"}
		}
		for j := range n {
			if math.IsNaN(r[i][j]) || math.IsInf(r[i][j], 0) {
				return &BadCorrelationError{"has an entry that is not finite"}
			}
		}
	}
	for i := range n {
		if r[i][i] != 1 {
			return &BadCorrelationError{"has a diagonal other than 1"}
		}
		for j := range i {
			if r[i][j] != r[j][i] {
				return &BadCorrelationError{"is not symmetric"}
			}
		}
	}
	bad := &BadCorrelationError{"is not positive semidefinite"}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := range n {
		d := r[j][j]
		for k := range j {
			d -= l[j][k] * l[j][k]
		}
		if d < -1e-9 {
			return bad
		}
		pivot := 0.0
		if d > 1e-12 {
			pivot = math.Sqrt(d)
		}
		for i := j + 1; i < n; i++ {
			s := r[i][j]
			for k := range j {
				s -= l[i][k] * l[j][k]
			}
			if pivot == 0 {
				if math.Abs(s) > 1e-9 {
					return bad
				}
			} else {
				l[i][j] = s / pivot
			}
		}
		l[j][j] = pivot
	}
	return nil
}

func toF64[T Float](v []T) []float64 {
	o := make([]float64, len(v))
	for i, e := range v {
		o[i] = float64(e)
	}
	return o
}

// propagate is the core: value from the plain call, gradient from the kernel,
// variance sum g[i] g[j] u[i] u[j] r[i][j] (r is the identity when corr is nil).
func propagate[T Float](k kernel, plain func() (T, error), x, u []T, corr [][]T) (Result[T], error) {
	return propagateSeams(k, nil, plain, x, u, corr)
}

// propagateSeams is propagate with the seam rules of ss (nil: no seam). No function of the
// library has a seam that is a corner or a jump: the docs/uncertainty-scope.md table lists
// only seams with a step of 0 and equal slopes.
func propagateSeams[T Float](k kernel, ss *seamSet, plain func() (T, error), x, u []T, corr [][]T) (Result[T], error) {
	fail := func(err error) (Result[T], error) { return Result[T]{Err: err}, err }
	n := len(k.names)
	if len(x) != n || len(u) != n {
		return fail(&InvalidInputError{Name: "x", Reason: fmt.Sprintf("needs %d values and %d standard deviations", n, n)})
	}
	v, err := plain()
	if err != nil {
		return fail(err)
	}
	uf := toF64(u)
	for i := range n {
		if !validStdDev(u[i]) {
			return fail(&BadStdDevError{k.names[i]})
		}
	}
	var r [][]float64
	if corr != nil {
		r = make([][]float64, len(corr))
		for i := range corr {
			r[i] = toF64(corr[i])
		}
		if err := checkCorr(r, n); err != nil {
			return fail(err)
		}
	}
	xf := toF64(x)
	g := k.grad(xf)
	for _, d := range g {
		if math.IsNaN(d) || math.IsInf(d, 0) {
			return fail(&UnavailableError{"the slope of the output is not finite at this point"})
		}
	}
	variance := quadForm(g, uf, r)
	std := math.Sqrt(math.Max(variance, 0))
	if math.IsNaN(std) || math.IsInf(std, 0) {
		return fail(&UnavailableError{"the standard deviation is not finite"})
	}
	warning := nearLimit(k, xf, uf)
	if ss != nil {
		sg, sstd, sw, err := ss.apply(xf, uf, r, g, std)
		if err != nil {
			nan := T(math.NaN())
			return Result[T]{Value: nan, StdDev: nan, Err: err}, err
		}
		g, std = sg, sstd
		if sw != "" {
			warning = sw
		}
	}
	res := Result[T]{Value: v, StdDev: T(std), Gradient: make([]T, n)}
	for i := range n {
		res.Gradient[i] = T(g[i])
	}
	res.Warning = warning
	return res, nil
}

// uncertainU runs a U form: all inputs exact give the plain value with StdDev 0.
func uncertainU[T Float](k kernel, plain func(x []T) (T, error), in ...Measured[T]) (Result[T], error) {
	x := make([]T, len(in))
	u := make([]T, len(in))
	exact := true
	for i, m := range in {
		x[i], u[i] = m.Value, m.StdDev
		if !validStdDev(m.StdDev) {
			err := &BadStdDevError{k.names[i]}
			return Result[T]{Err: err}, err
		}
		exact = exact && m.StdDev == 0
	}
	if exact {
		v, err := plain(x)
		if err != nil {
			return Result[T]{Err: err}, err
		}
		return Result[T]{Value: v}, nil
	}
	return propagate(k, func() (T, error) { return plain(x) }, x, u, nil)
}

// uncertainP runs a Propagate form.
func uncertainP[T Float](k kernel, plain func(x []T) (T, error), x, u []T, corr [][]T) (Result[T], error) {
	return propagate(k, func() (T, error) { return plain(x) }, x, u, corr)
}

// dual is a value with its derivatives (forward mode, private to the package).
type dual struct {
	v float64
	g []float64
}

type dualSpace int

func (n dualSpace) c(v float64) dual { return dual{v, make([]float64, n)} }
func (n dualSpace) x(v float64, i int) dual {
	d := n.c(v)
	d.g[i] = 1
	return d
}

func (a dual) chain(v, dv float64) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k] * dv
	}
	return dual{v, g}
}

func (a dual) add(b dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k] + b.g[k]
	}
	return dual{a.v + b.v, g}
}

func (a dual) sub(b dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k] - b.g[k]
	}
	return dual{a.v - b.v, g}
}

func (a dual) mul(b dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = a.g[k]*b.v + a.v*b.g[k]
	}
	return dual{a.v * b.v, g}
}

func (a dual) quo(b dual) dual {
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = (a.g[k]*b.v - a.v*b.g[k]) / (b.v * b.v)
	}
	return dual{a.v / b.v, g}
}

func (a dual) sqrt() dual {
	s := math.Sqrt(a.v)
	return a.chain(s, 0.5/s)
}
func (a dual) atan() dual { return a.chain(math.Atan(a.v), 1/(1+a.v*a.v)) }
func (a dual) asin() dual { return a.chain(math.Asin(a.v), 1/math.Sqrt(1-a.v*a.v)) }
func (a dual) ln() dual   { return a.chain(math.Log(a.v), 1/a.v) }
func (a dual) sin() dual  { return a.chain(math.Sin(a.v), math.Cos(a.v)) }
func (a dual) cos() dual  { return a.chain(math.Cos(a.v), -math.Sin(a.v)) }
func (a dual) hypot(o dual) dual {
	return a.mul(a).add(o.mul(o)).sqrt()
}

// atan2 is atan2(a, x) with a as the first argument.
func (a dual) atan2(x dual) dual {
	den := a.v*a.v + x.v*x.v
	g := make([]float64, len(a.g))
	for k := range g {
		g[k] = (x.v*a.g[k] - a.v*x.g[k]) / den
	}
	return dual{math.Atan2(a.v, x.v), g}
}

func positiveLimits(n int) func([]float64) [][2]float64 {
	return func([]float64) [][2]float64 {
		l := make([][2]float64, n)
		for i := range l {
			l[i] = [2]float64{0, math.Inf(1)}
		}
		return l
	}
}

// quadForm is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]; r nil is the identity.
func quadForm(g, u []float64, r [][]float64) float64 {
	variance := 0.0
	for i := range g {
		for j := range g {
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			variance += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	return variance
}

// nearLimit names the first input whose nominal +/- 2 standard deviations leaves its range.
func nearLimit(k kernel, x, u []float64) string {
	lim := k.limits(x)
	for i := range x {
		if u[i] > 0 && (x[i]-2*u[i] <= lim[i][0] || x[i]+2*u[i] >= lim[i][1]) {
			return "near_limit: " + k.names[i]
		}
	}
	return ""
}
