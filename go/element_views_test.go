package viewfactor

import (
	"math"
	"testing"
)

func TestElementToParallelRectangleReplay(t *testing.T) {
	replayElementToParallelRectangle[float64](t)
	replayElementToParallelRectangle[float32](t)
}

func replayElementToParallelRectangle[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_parallel_rectangle", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToParallelRectangle(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_parallel_rectangle%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 65 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestElementToPerpendicularRectangleReplay(t *testing.T) {
	replayElementToPerpendicularRectangle[float64](t)
	replayElementToPerpendicularRectangle[float32](t)
}

func replayElementToPerpendicularRectangle[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_perpendicular_rectangle", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToPerpendicularRectangle(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_perpendicular_rectangle%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 68 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestElementToCoaxialDiskReplay(t *testing.T) {
	replayElementToCoaxialDisk[float64](t)
	replayElementToCoaxialDisk[float32](t)
}

func replayElementToCoaxialDisk[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_coaxial_disk", []string{"a1", "a2"}, func(a []T) (T, error) { return ElementToCoaxialDisk(a[0], a[1]) }, false)
	t.Logf("element_to_coaxial_disk%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 21 && r.errorRows == 8 && r.xRows == wantX, r)
}

func TestElementToSphereReplay(t *testing.T) {
	replayElementToSphere[float64](t)
	replayElementToSphere[float32](t)
}

func replayElementToSphere[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "element_to_sphere", []string{"a1", "a2"}, func(a []T) (T, error) { return ElementToSphere(a[0], a[1]) }, false)
	t.Logf("element_to_sphere%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 19 && r.errorRows == 10 && r.xRows == wantX, r)
}

func TestElementToParallelRectangleOffsetReplay(t *testing.T) {
	replayElementToParallelRectangleOffset[float64](t)
	replayElementToParallelRectangleOffset[float32](t)
}

func replayElementToParallelRectangleOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_offset"+suffix[T]()+".tsv", "element_to_parallel_rectangle_offset", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return ElementToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("element_to_parallel_rectangle_offset%s: %+v", suffix[T](), r)
	wantErrors := 4
	wantX := 8
	if is32[T]() {
		wantX = 0
		wantErrors = 5
	}
	check(t, r.rows == 20 && r.errorRows == wantErrors && r.xRows == wantX, r)
}

func TestElementToPerpendicularRectangleOffsetReplay(t *testing.T) {
	replayElementToPerpendicularRectangleOffset[float64](t)
	replayElementToPerpendicularRectangleOffset[float32](t)
}

func replayElementToPerpendicularRectangleOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_offset"+suffix[T]()+".tsv", "element_to_perpendicular_rectangle_offset", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return ElementToPerpendicularRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("element_to_perpendicular_rectangle_offset%s: %+v", suffix[T](), r)
	wantErrors := 4
	wantX := 8
	if is32[T]() {
		wantX = 0
		wantErrors = 5
	}
	check(t, r.rows == 20 && r.errorRows == wantErrors && r.xRows == wantX, r)
}

func TestElementToParallelDiskOffsetReplay(t *testing.T) {
	replayElementToParallelDiskOffset[float64](t)
	replayElementToParallelDiskOffset[float32](t)
}

func replayElementToParallelDiskOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_disk_offset"+suffix[T]()+".tsv", "element_to_parallel_disk_offset", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return ElementToParallelDiskOffset(a[0], a[1], a[2]) }, false)
	t.Logf("element_to_parallel_disk_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 40 && r.errorRows == 15 && r.xRows == wantX, r)
}

func TestElementToParallelAnnulusOffsetReplay(t *testing.T) {
	replayElementToParallelAnnulusOffset[float64](t)
	replayElementToParallelAnnulusOffset[float32](t)
}

func replayElementToParallelAnnulusOffset[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/element_disk_offset"+suffix[T]()+".tsv", "element_to_parallel_annulus_offset", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return ElementToParallelAnnulusOffset(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("element_to_parallel_annulus_offset%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 46 && r.errorRows == 21 && r.xRows == wantX, r)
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
