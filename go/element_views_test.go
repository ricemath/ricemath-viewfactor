package viewfactor

import (
	"math"
	"testing"
)

// Given valid geometries, when surfaces split or exchange roles, then their factors agree.
func TestCoaxialDisksAndElementToParallelRectangleProperties(t *testing.T) {
	v := func(y float64, e error) float64 { check(t, e == nil, e); return y }
	near := func(a, b float64) { check(t, math.Abs(a-b) < 1e-13, []float64{a, b}) }
	for _, h := range []float64{.01, .5, 2, 100} {
		near(v(CoaxialDisks(1., 2, h)), 4*v(CoaxialDisks(2., 1, h)))
		near(v(DiskToCoaxialAnnulus(1., 0, 2, h)), v(CoaxialDisks(1., 2, h)))
		near(v(DiskToCoaxialAnnulus(1., .5, 1, h))+v(DiskToCoaxialAnnulus(1., 1, 2, h)), v(DiskToCoaxialAnnulus(1., .5, 2, h)))
		near(v(AnnulusToCoaxialAnnulus(.5, 1., 0, 2, h)), v(AnnulusToCoaxialDisk(.5, 1., 2, h)))
		for _, e := range []float64{0, .5, 1, 2, 10} {
			near(v(ElementToParallelDiskOffset(1., h, e)), v(ElementToParallelAnnulusOffset(.5, 1., h, e))+v(ElementToParallelDiskOffset(.5, h, e)))
		}
	}
	near(4*v(ElementToParallelRectangle(1e8, 1e8, 1.)), 1)
	near(v(ElementToCoaxialDisk(1e8, 1.)), 1)
	par, perp := ElementToParallelRectangleOffset[float64], ElementToPerpendicularRectangleOffset[float64]
	for _, p := range [][3]float64{{1, 1, 1}, {.1, 2, 3}, {4, .2, 1.5}} {
		a, b, c := p[0], p[1], p[2]
		near(v(par(0, a, 0, b, c)), v(ElementToParallelRectangle(a, b, c)))
		near(v(perp(c, 0, a, 0, b)), v(ElementToPerpendicularRectangle(a, b, c)))
		near(v(par(-a, a, -b, b, c)), 4*v(par(0, a, 0, b, c)))
	}
}

// Given multiple invalid arguments, when checked, then errors.As identifies the first Rust input name.
func TestCoaxialDisksAndElementToParallelDiskOffsetArgumentOrder(t *testing.T) {
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, tc := range []struct {
			name string
			f    func() (float64, error)
		}{
			{"r1", func() (float64, error) { return CoaxialDisks(bad, 0, 0) }},
			{"r2", func() (float64, error) { return CoaxialDisks(1., bad, 0) }},
			{"h", func() (float64, error) { return CoaxialDisks(1., 1, bad) }},
			{"r_inner", func() (float64, error) { return AnnulusToCoaxialDisk(bad, 0, 0, 0) }},
			{"r1_inner", func() (float64, error) { return AnnulusToCoaxialAnnulus(bad, 0, 0, 0, 0) }},
			{"r", func() (float64, error) { return ElementToParallelDiskOffset(bad, 0, -1) }},
			{"e", func() (float64, error) { return ElementToParallelDiskOffset(1., 1, bad) }},
			{"r_outer", func() (float64, error) { return AnnulusToCoaxialDisk(1., bad, 0, 0) }},
			{"r2", func() (float64, error) { return AnnulusToCoaxialDisk(0., 1, bad, 0) }},
			{"h", func() (float64, error) { return AnnulusToCoaxialDisk(0., 1, 1, bad) }},
			{"r1_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., bad, 0, 0, 0) }},
			{"r2_inner", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., 1, bad, 0, 0) }},
			{"r2_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., 1, 0, bad, 0) }},
			{"h", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., 1, 0, 1, bad) }},
			{"r_inner", func() (float64, error) { return DiskToCoaxialAnnulus(1., bad, 0, 0) }},
			{"r_outer", func() (float64, error) { return DiskToCoaxialAnnulus(1., 2, 1, bad) }},
			{"r1_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(1., 1, bad, 0, 0) }},
			{"r2_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., 1, 1, 1, bad) }},
			{"h", func() (float64, error) { return ElementToParallelDiskOffset(1., bad, -1) }},
			{"r_inner", func() (float64, error) { return ElementToParallelAnnulusOffset(bad, 0, 0, -1) }},
			{"r_outer", func() (float64, error) { return ElementToParallelAnnulusOffset(1., bad, 0, -1) }},
			{"h", func() (float64, error) { return ElementToParallelAnnulusOffset(1., 2, bad, -1) }},
			{"e", func() (float64, error) { return ElementToParallelAnnulusOffset(1., 2, 1, bad) }},
		} {
			_, err := tc.f()
			check(t, errorMatches(err, "InvalidInput:"+tc.name), err)
		}
	}
}
