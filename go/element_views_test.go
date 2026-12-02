package viewfactor

import (
	"math"
	"strings"
	"testing"
)

func TestElementToParallelRectangleReplays(t *testing.T) {
	elementViewReplays[float64](t)
	elementViewReplays[float32](t)
}

// Given generated reference tables, when each function is replayed in both types,
// then every oracle, quadrature, and error row passes with exact coverage counts.
func elementViewReplays[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, path, columns       string
		rows, errors, errors32, x int
		f                         func([]T) (T, error)
	}{
		{"element_to_parallel_rectangle", "../tests/fixtures/values", "a1 a2 a3", 65, 12, 12, 0, func(a []T) (T, error) { return ElementToParallelRectangle(a[0], a[1], a[2]) }},
		{"element_to_perpendicular_rectangle", "../tests/fixtures/values", "a1 a2 a3", 68, 12, 12, 8, func(a []T) (T, error) { return ElementToPerpendicularRectangle(a[0], a[1], a[2]) }},
		{"element_to_coaxial_disk", "../tests/fixtures/values", "a1 a2", 21, 8, 8, 8, func(a []T) (T, error) { return ElementToCoaxialDisk(a[0], a[1]) }},
		{"element_to_sphere", "../tests/fixtures/values", "a1 a2", 19, 10, 10, 0, func(a []T) (T, error) { return ElementToSphere(a[0], a[1]) }},
		{"element_to_parallel_rectangle_offset", "../tests/data/element_offset", "a1 a2 a3 a4 a5", 20, 4, 5, 8, func(a []T) (T, error) { return ElementToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }},
		{"element_to_perpendicular_rectangle_offset", "../tests/data/element_offset", "a1 a2 a3 a4 a5", 20, 4, 5, 8, func(a []T) (T, error) { return ElementToPerpendicularRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }},
		{"element_to_parallel_disk_offset", "../tests/data/element_disk_offset", "a1 a2 a3", 40, 15, 15, 8, func(a []T) (T, error) { return ElementToParallelDiskOffset(a[0], a[1], a[2]) }},
		{"element_to_parallel_annulus_offset", "../tests/data/element_disk_offset", "a1 a2 a3 a4", 46, 21, 21, 8, func(a []T) (T, error) { return ElementToParallelAnnulusOffset(a[0], a[1], a[2], a[3]) }},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replayTable(t, tc.path+suffix[T]()+".tsv", tc.name, strings.Fields(tc.columns), tc.f, false)
			wantErrors, wantX := tc.errors, tc.x
			if is32[T]() {
				wantErrors, wantX = tc.errors32, 0
			}
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			check(t, r.rows == tc.rows && r.errorRows == wantErrors && r.xRows == wantX, r)
		})
	}
}

// Given large or low targets, when evaluated, then the geometric limits hold.
func TestElementToCoaxialDiskAndRectangleLimits(t *testing.T) {
	v := func(y float64, e error) float64 { check(t, e == nil, e); return y }
	check(t, math.Abs(4*v(ElementToParallelRectangle(1e8, 1e8, 1.))-1) <= 1e-7, "parallel plane")
	check(t, math.Abs(v(ElementToCoaxialDisk(1e8, 1.))-1) <= 1e-15, "disk half-space")
	check(t, math.Abs(2*v(ElementToPerpendicularRectangle(1e8, 1e8, 1e-8))-.5) <= 1e-7, "perpendicular limit")
	b := 1e-8
	for _, x := range []float64{.5, 1, 4} {
		lead := (b * b / 2) * (math.Atan(x) + x/(1+x*x)) / (2 * math.Pi)
		check(t, math.Abs(v(ElementToPerpendicularRectangle(x, b, 1))-lead) <= 1e-7*math.Abs(lead), "leading term")
	}
	for i, hi := range []func(float64, float64, float64) (float64, error){ElementToParallelRectangle[float64], ElementToPerpendicularRectangle[float64]} {
		lo := []func(float32, float32, float32) (float32, error){ElementToParallelRectangle[float32], ElementToPerpendicularRectangle[float32]}[i]
		for _, p := range [][3]float32{{1, 2, 3}, {.5, 4, 1}} {
			y, e := lo(p[0], p[1], p[2])
			check(t, e == nil, e)
			z := v(hi(float64(p[0]), float64(p[1]), float64(p[2])))
			check(t, math.Abs(float64(y)-z) <= 32*epsilon[float32]()*math.Abs(z), "rectangle precision")
		}
	}
	for i, hi := range []func(float64, float64) (float64, error){ElementToCoaxialDisk[float64], ElementToSphere[float64]} {
		points := [][][2]float32{{{1, 2}, {3, 1}}, {{1, 2}, {.5, 4}}}[i]
		lo := []func(float32, float32) (float32, error){ElementToCoaxialDisk[float32], ElementToSphere[float32]}[i]
		for _, p := range points {
			y, e := lo(p[0], p[1])
			check(t, e == nil, e)
			z := v(hi(float64(p[0]), float64(p[1])))
			check(t, math.Abs(float64(y)-z) <= 32*epsilon[float32]()*math.Abs(z), "disk/sphere precision")
		}
	}
	_, e := ElementToSphere(2., 1.)
	check(t, errorMatches(e, "InvalidInput:d"), e)
}

func TestElementToParallelDiskOffsetAdditivityDecayAndPrecision(t *testing.T) {
	v := func(y float64, e error) float64 { check(t, e == nil, e); return y }
	for _, h := range []float64{1e-6, .2, 1, 1e6} {
		check(t, math.Abs(v(ElementToParallelDiskOffset(1, h, 0))-v(ElementToCoaxialDisk(1, h))) < 1e-15, "coaxial limit")
		for _, e := range []float64{0, .5, 1, 2, 10} {
			outer := v(ElementToParallelDiskOffset(1, h, e))
			ring := v(ElementToParallelAnnulusOffset(.5, 1, h, e))
			check(t, math.Abs(ring+v(ElementToParallelDiskOffset(.5, h, e))-outer) < 1e-14, "additivity")
			if e >= 1 {
				check(t, v(ElementToParallelDiskOffset(1, h, e+1)) < outer, "offset decay")
			}
			lo, err := ElementToParallelDiskOffset(float32(1), float32(h), float32(e))
			check(t, err == nil, err)
			check(t, math.Abs(float64(lo)-outer) < 2e-6, "disk precision")
			low, err := ElementToParallelAnnulusOffset(float32(.5), 1, float32(h), float32(e))
			check(t, err == nil, err)
			check(t, math.Abs(float64(low)-ring) < 2e-6, "annulus precision")
		}
	}
	for _, e := range []float64{0, .5, 1, 2} {
		ro := 1. + 1e-12
		thin := v(ElementToParallelAnnulusOffset(1, ro, 1, e))
		check(t, thin > 0, "thin positive")
		if e == 0 {
			exact := (ro - 1) * (ro + 1) / (2 * (1 + ro*ro))
			check(t, math.Abs(thin/exact-1) < 1e-14, "thin accuracy")
		}
		scaled := v(ElementToParallelAnnulusOffset(1e30, ro*1e30, 1e30, e*1e30))
		check(t, math.Abs(scaled/thin-1) < 3e-4, "thin scale")
	}
}

func TestElementToParallelRectangleOffsetTilesSymmetryAndPrecision(t *testing.T) {
	v := func(y float64, e error) float64 { check(t, e == nil, e); return y }
	par, perp := ElementToParallelRectangleOffset[float64], ElementToPerpendicularRectangleOffset[float64]
	near := func(a, b float64) { check(t, math.Abs(a-b) < 1e-14, []float64{a, b}) }
	for _, p := range [][3]float64{{1, 1, 1}, {.1, 2, 3}, {4, .2, 1.5}} {
		a, b, c := p[0], p[1], p[2]
		near(v(par(0, a, 0, b, c)), v(ElementToParallelRectangle(a, b, c)))
		near(v(perp(c, 0, a, 0, b)), v(ElementToPerpendicularRectangle(a, b, c)))
		tiled := 0.
		for _, x := range [][2]float64{{-a, 0}, {0, a}} {
			for _, y := range [][2]float64{{-b, 0}, {0, b}} {
				tiled += v(par(x[0], x[1], y[0], y[1], c))
			}
		}
		near(tiled, v(par(-a, a, -b, b, c)))
	}
	p, q := v(par(-.5, 2, .2, 3, 1)), v(perp(1, -.5, 2, .2, 3))
	near(p, v(par(-2, .5, .2, 3, 1)))
	near(p, v(par(-.5, 2, -3, -.2, 1)))
	near(q, v(perp(1, -2, .5, .2, 3)))
	near(q, v(perp(1, -.5, 2, .2, 1))+v(perp(1, -.5, 2, 1, 3)))
	lo, e := ElementToParallelRectangleOffset(float32(-.5), 2, .2, 3, 1)
	check(t, e == nil, e)
	check(t, math.Abs(p-float64(lo)) < 1e-6, "parallel precision")
	low, e := ElementToPerpendicularRectangleOffset(float32(1), -.5, 2, .2, 3)
	check(t, e == nil, e)
	check(t, math.Abs(q-float64(low)) < 1e-6, "perpendicular precision")
}

func TestElementToParallelDiskOffsetAndRectangleArgumentOrder(t *testing.T) {
	for _, tc := range []struct {
		names []string
		base  []float64
		f     func([]float64) (float64, error)
	}{
		{[]string{"r", "h", "e"}, []float64{1, 1, 0}, func(a []float64) (float64, error) { return ElementToParallelDiskOffset(a[0], a[1], a[2]) }},
		{[]string{"r_inner", "r_outer", "h", "e"}, []float64{1, 2, 1, 0}, func(a []float64) (float64, error) { return ElementToParallelAnnulusOffset(a[0], a[1], a[2], a[3]) }},
		{[]string{"x0", "x1", "y0", "y1", "c"}, []float64{0, 1, 0, 1, 1}, func(a []float64) (float64, error) {
			return ElementToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4])
		}},
		{[]string{"d", "y0", "y1", "z0", "z1"}, []float64{1, 0, 1, 0, 1}, func(a []float64) (float64, error) {
			return ElementToPerpendicularRectangleOffset(a[0], a[1], a[2], a[3], a[4])
		}},
	} {
		for i, name := range tc.names {
			for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
				a := append([]float64(nil), tc.base...)
				a[i] = bad
				_, e := tc.f(a)
				check(t, errorMatches(e, "InvalidInput:"+name), e)
			}
		}
	}
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, tc := range []struct {
			name string
			f    func() (float64, error)
		}{
			{"r", func() (float64, error) { return ElementToParallelDiskOffset(bad, 1, 0) }},
			{"h", func() (float64, error) { return ElementToParallelDiskOffset(1, bad, 0) }},
			{"e", func() (float64, error) { return ElementToParallelDiskOffset(1, 1, bad) }},
			{"r_inner", func() (float64, error) { return ElementToParallelAnnulusOffset(bad, 2, 1, 0) }},
			{"r_outer", func() (float64, error) { return ElementToParallelAnnulusOffset(1, bad, 1, 0) }},
			{"h", func() (float64, error) { return ElementToParallelAnnulusOffset(1, 2, bad, 0) }},
			{"e", func() (float64, error) { return ElementToParallelAnnulusOffset(1, 2, 1, bad) }},
		} {
			_, e := tc.f()
			check(t, errorMatches(e, "InvalidInput:"+tc.name), e)
		}
	}
	_, e := ElementToParallelDiskOffset(0., 0, -1)
	check(t, errorMatches(e, "InvalidInput:r"), e)
	_, e = ElementToParallelAnnulusOffset(2., 1, 0, -1)
	check(t, errorMatches(e, "InvalidInput:r_outer"), e)
}
