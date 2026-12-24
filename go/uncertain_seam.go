package viewfactor

import "math"

// Seam rules. A seam is a place where the formula of a function changes. It is near when the
// nominal point is within 2 standard deviations of the branch point, with the standard
// deviation of the quantity that decides the branch.
//
// For a near seam the code calculates, at run time, the step s of the output value across the
// seam and the standard deviation that the full gradient of each side gives. u is the largest
// of these.
//
//	corner: s is at most 0.01 u. The result has the near_limit warning and the full gradient of
//	        the side that gives u, std_dev = u + s, and the gradient is multiplied by
//	        (u + s)/u, so the variance formula with the reported gradient gives the same
//	        std_dev. Slopes of different sides are never mixed.
//	jump:   s is larger. The output has NaN and an Err with the reason.
//
// With more than one near seam, all combinations of sides are compared.

// seamCornerRatio is the largest s/u of a corner.
const seamCornerRatio = 0.01

// seamSpec describes one seam of a formula.
type seamSpec struct {
	name string
	// decide gives the signed distance of the decider from the branch point (positive on side 1)
	// and the gradient of the decider with respect to the inputs.
	decide func(x []float64) (float64, []float64)
	// step gives the absolute step of the output value across the seam, calculated at the
	// point of the seam.
	step func(x []float64) float64
}

// seamSet holds the seams of one output and the gradient of each combination of sides.
type seamSet struct {
	seams []seamSpec
	// side gives the full gradient of the formula when seam i uses side choice[i] (0 or 1).
	side func(x []float64, choice []int) []float64
}

// apply returns the gradient, the standard deviation and the warning after the seam rules. g
// and std are those of the nominal side.
func (ss *seamSet) apply(x, u []float64, r [][]float64, g []float64, std float64) (outG []float64, outStd float64, outWarn string, outErr error) {
	choice := make([]int, len(ss.seams))
	var near []int
	for i, sp := range ss.seams {
		dist, gd := sp.decide(x)
		if dist >= 0 {
			choice[i] = 1
		}
		sd := math.Sqrt(math.Max(quadForm(gd, u, r), 0))
		if math.Abs(dist) <= 2*sd {
			near = append(near, i)
		}
	}
	if len(near) == 0 {
		return g, std, "", nil
	}
	bestStd, step := -1.0, 0.0
	var bestG []float64
	for mask := range 1 << len(near) {
		c := append([]int(nil), choice...)
		for b, i := range near {
			c[i] = (mask >> b) & 1
		}
		gc := ss.side(x, c)
		sc := math.Sqrt(math.Max(quadForm(gc, u, r), 0))
		if sc > bestStd {
			bestStd, bestG = sc, gc
		}
	}
	for _, i := range near {
		step = math.Max(step, math.Abs(ss.seams[i].step(x)))
	}
	name := ss.seams[near[0]].name
	if math.IsNaN(bestStd) || math.IsNaN(step) || math.IsInf(step, 0) {
		return nil, 0, "", &UnavailableError{"the standard deviation at the seam `" + name + "` is not finite"}
	}
	if step > seamCornerRatio*bestStd {
		return nil, 0, "", &UnavailableError{"the formula changes at the seam `" + name + "` and the value steps across it"}
	}
	out := make([]float64, len(bestG))
	scale := 1.0
	if bestStd > 0 {
		scale = (bestStd + step) / bestStd
	}
	for i := range bestG {
		out[i] = bestG[i] * scale
	}
	return out, bestStd + step, "near_limit: " + name, nil
}

// finish applies the seam rules and keeps the input warning when no seam is near.
func (ss *seamSet) finish(x, u []float64, r [][]float64, g []float64, std float64, warning string) (outG []float64, outStd float64, outWarn string, outErr error) {
	sg, sstd, sw, err := ss.apply(x, u, r, g, std)
	if err != nil {
		return nil, 0, "", err
	}
	if sw == "" {
		sw = warning
	}
	return sg, sstd, sw, nil
}

// propagateOutputs runs a function with more than one output. An output with a jump has NaN
// in Value and StdDev and its Err; the other outputs are normal. The call returns an error
// when there is one output only, or when no output is left.
func propagateOutputs[T Float](ks []kernel, sets []*seamSet, plains []func() (T, error), x, u []T, corr [][]T) ([]Result[T], error) {
	out := make([]Result[T], len(ks))
	left := 0
	var last error
	for i := range ks {
		res, err := propagateSeams(ks[i], sets[i], plains[i], x, u, corr)
		out[i] = res
		if err == nil {
			left++
		} else {
			last = err
		}
	}
	if len(ks) == 1 || left == 0 {
		return out, last
	}
	return out, nil
}
