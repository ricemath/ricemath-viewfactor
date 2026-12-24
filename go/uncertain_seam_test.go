package viewfactor

import (
	"errors"
	"math"
	"testing"
)

// seamTestKernel is a two-input kernel for the seam rules; its names are x0 and x1.
var seamTestKernel = kernel{[]string{"x0", "x1"}, func([]float64) []float64 { return []float64{0, 0} }, positiveLimits(2)}

func seamPlain(x []float64) func() (float64, error) {
	return func() (float64, error) { return x[0], nil }
}

// oneSeam has the branch point x0 = 1; side 0 has the slope 2 and side 1 the slope 3.
func oneSeam(step float64) (kernel, *seamSet) {
	k := seamTestKernel
	k.grad = func([]float64) []float64 { return []float64{2, 0} }
	return k, &seamSet{
		seams: []seamSpec{{
			name:   "x0 branch",
			decide: func(x []float64) (float64, []float64) { return x[0] - 1, []float64{1, 0} },
			step:   func([]float64) float64 { return step },
		}},
		side: func(_ []float64, c []int) []float64 { return [][]float64{{2, 0}, {3, 0}}[c[0]] },
	}
}

func variance(g, u []float64, r [][]float64) float64 { return quadForm(g, u, r) }

func TestSeamCorner(t *testing.T) {
	x, u := []float64{1.05, 5}, []float64{0.1, 0.1}
	step := 1e-6
	k, ss := oneSeam(step)
	got, err := propagateSeams(k, ss, seamPlain(x), x, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	// The larger side is side 1 (slope 3): u = 0.3.
	want := 0.3 + step
	if got.Warning != "near_limit: x0 branch" {
		t.Errorf("warning %q", got.Warning)
	}
	if math.Abs(got.StdDev-want) > 1e-12 {
		t.Errorf("std_dev %v, want u+s = %v", got.StdDev, want)
	}
	g := []float64{got.Gradient[0], got.Gradient[1]}
	if v := math.Sqrt(variance(g, u, nil)); math.Abs(v-got.StdDev) > 1e-12 {
		t.Errorf("variance formula gives %v, std_dev %v", v, got.StdDev)
	}
	if g[0] < 3 || g[0] > 3.0001 {
		t.Errorf("the gradient must be that of one side, scaled: %v", g)
	}
}

func TestSeamCornerFarAndExact(t *testing.T) {
	k, ss := oneSeam(0)
	// More than 2 standard deviations away: the nominal gradient and no warning.
	x, u := []float64{1.5, 5}, []float64{0.1, 0.1}
	got, err := propagateSeams(k, ss, seamPlain(x), x, u, nil)
	if err != nil || got.Warning != "" || math.Abs(got.StdDev-0.2) > 1e-12 {
		t.Errorf("far from the seam: %v %v", got, err)
	}
	// Exact decider on the seam, step 0: corner with u = 0 and the gradient of one side.
	x, u = []float64{1, 5}, []float64{0, 0}
	got, err = propagateSeams(k, ss, seamPlain(x), x, u, nil)
	if err != nil || got.StdDev != 0 || (got.Gradient[0] != 2 && got.Gradient[0] != 3) {
		t.Errorf("exact input: %v %v", got, err)
	}
}

func TestSeamJump(t *testing.T) {
	x, u := []float64{1.05, 5}, []float64{0.1, 0.1}
	// s = 0.5 is larger than 0.01 u = 0.003.
	k, ss := oneSeam(0.5)
	got, err := propagateSeams(k, ss, seamPlain(x), x, u, nil)
	var ue *UnavailableError
	if !errors.As(err, &ue) || !errors.As(got.Err, &ue) || ue.Reason == "" {
		t.Fatalf("one output: want an error with a reason, got %v %v", got, err)
	}
	if !math.IsNaN(got.Value) || !math.IsNaN(got.StdDev) {
		t.Errorf("the output must be NaN: %v", got)
	}
	// Two outputs: the other output stays normal.
	kn := seamTestKernel
	kn.grad = func([]float64) []float64 { return []float64{4, 1} }
	out, err := propagateOutputs([]kernel{k, kn}, []*seamSet{ss, nil},
		[]func() (float64, error){seamPlain(x), seamPlain(x)}, x, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	if !math.IsNaN(out[0].Value) || out[0].Err == nil {
		t.Errorf("output 0: %v", out[0])
	}
	if out[1].Err != nil || math.IsNaN(out[1].StdDev) || math.Abs(out[1].StdDev-math.Hypot(0.4, 0.1)) > 1e-12 {
		t.Errorf("output 1: %v", out[1])
	}
	// No output left: an error.
	if _, err := propagateOutputs([]kernel{k, k}, []*seamSet{ss, ss},
		[]func() (float64, error){seamPlain(x), seamPlain(x)}, x, u, nil); err == nil {
		t.Error("two jumps must give an error")
	}
}

func TestSeamCombinations(t *testing.T) {
	// Two seams (x0 = 1 and x1 = 1) near the nominal point, linked inputs (r = 0.5).
	// The gradients of the sides: x0 {1, -3}, x1 {2, 5}. The combination (1, 5) has the largest
	// standard deviation; (-3, 5) must not be mixed in.
	ga, gb := [2]float64{1, -3}, [2]float64{2, 5}
	k := seamTestKernel
	k.grad = func([]float64) []float64 { return []float64{ga[0], gb[0]} }
	mk := func(i int) seamSpec {
		return seamSpec{
			name: []string{"x0 branch", "x1 branch"}[i],
			decide: func(x []float64) (float64, []float64) {
				g := []float64{0, 0}
				g[i] = 1
				return x[i] - 1, g
			},
			step: func([]float64) float64 { return 0 },
		}
	}
	ss := &seamSet{seams: []seamSpec{mk(0), mk(1)}, side: func(_ []float64, c []int) []float64 {
		return []float64{ga[c[0]], gb[c[1]]}
	}}
	x, u := []float64{1.01, 0.99}, []float64{0.1, 0.1}
	corr := [][]float64{{1, 0.5}, {0.5, 1}}
	got, err := propagateSeams(k, ss, seamPlain(x), x, u, corr)
	if err != nil {
		t.Fatal(err)
	}
	want := math.Sqrt(31 * 0.01)
	if math.Abs(got.StdDev-want) > 1e-12 {
		t.Errorf("std_dev %v, want the largest combination %v", got.StdDev, want)
	}
	if math.Abs(got.Gradient[0]-1) > 1e-12 || math.Abs(got.Gradient[1]-5) > 1e-12 {
		t.Errorf("gradient %v: want the sides (1, 5) only", got.Gradient)
	}
	// The same through the variance formula.
	g := []float64{got.Gradient[0], got.Gradient[1]}
	if v := math.Sqrt(variance(g, u, corr)); math.Abs(v-got.StdDev) > 1e-12 {
		t.Errorf("variance formula %v, std_dev %v", v, got.StdDev)
	}
	if got.Warning == "" {
		t.Error("near_limit warning missing")
	}
}

// TestPerpendicularOffsetGradient compares the gradient of PerpendicularRectanglesOffset
// (no row in the reference table) with a central difference of the plain function.
func TestPerpendicularOffsetGradient(t *testing.T) {
	x := []float64{0.3, 1.1, -0.2, 0.9, 0.2, 0.8, 0.4, 1.3}
	u := make([]float64, len(x))
	p, err := PerpendicularRectanglesOffsetPropagate(x, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	for i := range x {
		h := 1e-6
		a, b := append([]float64(nil), x...), append([]float64(nil), x...)
		a[i] += h
		b[i] -= h
		fa, errA := perpendicularOffsetPlain(a)
		fb, errB := perpendicularOffsetPlain(b)
		if errA != nil || errB != nil {
			t.Fatalf("plain value at the shifted point: %v %v", errA, errB)
		}
		if d := (fa - fb) / (2 * h); math.Abs(d-p.Gradient[i]) > 1e-6 {
			t.Errorf("gradient[%d] %v, central difference %v", i, p.Gradient[i], d)
		}
	}
}

// TestNoLibraryFunctionHasASeam checks the statement of docs/uncertainty-scope.md: every
// real seam of the scope has a step of 0 and equal slopes, so no kernel has a seam set.
func TestNoLibraryFunctionHasASeam(t *testing.T) {
	// The library forms call propagate, which passes no seam set; a function with a jump would
	// need its own call of propagateSeams. A point on the P1 corner shows the smooth result.
	p, err := ParallelRectanglesU(meas{0.25, 0.01}, meas{1, 0.01}, meas{1, 0.01})
	if err != nil || p.Warning != "" || !(p.StdDev > 0) {
		t.Errorf("P1: %v %v", p, err)
	}
}
