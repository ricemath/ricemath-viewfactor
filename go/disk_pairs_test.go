package viewfactor

import (
	"math"
	"testing"
)

func TestCoaxialDisksReplay(t *testing.T) {
	replayCoaxialDisks[float64](t)
	replayCoaxialDisks[float32](t)
}

func replayCoaxialDisks[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "coaxial_disks", []string{"a1", "a2", "a3"}, func(a []T) (T, error) { return CoaxialDisks(a[0], a[1], a[2]) }, false)
	t.Logf("coaxial_disks%s: %+v", suffix[T](), r)
	wantX := 8
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 44 && r.errorRows == 12 && r.xRows == wantX, r)
}

func TestDiskToCoaxialAnnulusReplay(t *testing.T) {
	replayDiskToCoaxialAnnulus[float64](t)
	replayDiskToCoaxialAnnulus[float32](t)
}

func replayDiskToCoaxialAnnulus[T Float](t *testing.T) {
	r := replayTable(t, "../tests/fixtures/values"+suffix[T]()+".tsv", "disk_to_coaxial_annulus", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return DiskToCoaxialAnnulus(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("disk_to_coaxial_annulus%s: %+v", suffix[T](), r)
	wantX := 0
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 39 && r.errorRows == 17 && r.xRows == wantX, r)
}

func TestAnnulusToCoaxialDiskReplay(t *testing.T) {
	replayAnnulusToCoaxialDisk[float64](t)
	replayAnnulusToCoaxialDisk[float32](t)
}

func replayAnnulusToCoaxialDisk[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/annulus_pairs"+suffix[T]()+".tsv", "annulus_to_coaxial_disk", []string{"a1", "a2", "a3", "a4"}, func(a []T) (T, error) { return AnnulusToCoaxialDisk(a[0], a[1], a[2], a[3]) }, false)
	t.Logf("annulus_to_coaxial_disk%s: %+v", suffix[T](), r)
	wantX := 4
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 12 && r.errorRows == 4 && r.xRows == wantX, r)
}

func TestAnnulusToCoaxialAnnulusReplay(t *testing.T) {
	replayAnnulusToCoaxialAnnulus[float64](t)
	replayAnnulusToCoaxialAnnulus[float32](t)
}

func replayAnnulusToCoaxialAnnulus[T Float](t *testing.T) {
	r := replayTable(t, "../tests/data/annulus_pairs"+suffix[T]()+".tsv", "annulus_to_coaxial_annulus", []string{"a1", "a2", "a3", "a4", "a5"}, func(a []T) (T, error) { return AnnulusToCoaxialAnnulus(a[0], a[1], a[2], a[3], a[4]) }, false)
	t.Logf("annulus_to_coaxial_annulus%s: %+v", suffix[T](), r)
	wantX := 4
	if is32[T]() {
		wantX = 0
	}
	check(t, r.rows == 12 && r.errorRows == 4 && r.xRows == wantX, r)
}

// Given valid geometries, when disks and annuli are evaluated, then reciprocity,
// splitting, disk limits, monotonicity, and both precisions agree with Rust properties.
func TestCoaxialDisksAndAnnulusToCoaxialAnnulusProperties(t *testing.T) {
	v := func(y float64, e error) float64 { check(t, e == nil, e); return y }
	near := func(a, b, tol float64) { check(t, math.Abs(a-b) <= tol, []float64{a, b, tol}) }
	for _, p := range [][3]float64{{1, 2, 1}, {1, 1e-6, 1}, {5, .5, 20}} {
		a, b, h := p[0], p[1], p[2]
		right := b * b * v(CoaxialDisks(b, a, h))
		near(a*a*v(CoaxialDisks(a, b, h)), right, 1e-13*math.Abs(right))
	}
	for _, p := range [][3]float64{{1, 1.5, 2}, {3, .5, 1}, {.2, 4, .7}} {
		for _, inner := range []float64{0, math.Copysign(0, -1)} {
			check(t, math.Float64bits(v(DiskToCoaxialAnnulus(p[0], inner, p[1], p[2]))) == math.Float64bits(v(CoaxialDisks(p[0], p[1], p[2]))), "zero inner radius")
		}
	}
	for _, p := range [][2]float64{{1, 1}, {100, .1}, {1e-8, 1e-8}} {
		near(v(DiskToCoaxialAnnulus(p[0], .5, 1, p[1]))+v(DiskToCoaxialAnnulus(p[0], 1, 2, p[1])), v(DiskToCoaxialAnnulus(p[0], .5, 2, p[1])), 1e-13)
	}
	previous := 0.
	for _, r := range []float64{.1, 1, 10, 1e4} {
		f := v(CoaxialDisks(1, r, 1))
		check(t, f > previous && f < 1, "target radius monotonicity")
		previous = f
	}
	for _, h := range []float64{.01, .5, 2, 100} {
		for _, p := range [][4]float64{{0, 1, 0, 2}, {.2, 1, .4, 1.5}} {
			a, b, c, d := p[0], p[1], p[2], p[3]
			area1, area2 := (b-a)*(b+a), (d-c)*(d+c)
			f := v(AnnulusToCoaxialAnnulus(a, b, c, d, h))
			check(t, f >= 0 && f <= 1, "range")
			near(area1*f, area2*v(AnnulusToCoaxialAnnulus(c, d, a, b, h)), 1e-13)
			m := (c + d) / 2
			near(f, v(AnnulusToCoaxialAnnulus(a, b, c, m, h))+v(AnnulusToCoaxialAnnulus(a, b, m, d, h)), 1e-13)
			m = (a + b) / 2
			near(area1*f, (m-a)*(m+a)*v(AnnulusToCoaxialAnnulus(a, m, c, d, h))+(b-m)*(b+m)*v(AnnulusToCoaxialAnnulus(m, b, c, d, h)), 1e-13)
		}
		near(v(AnnulusToCoaxialDisk(0, 1, 2, h)), v(CoaxialDisks(1, 2, h)), 1e-15)
		near(v(AnnulusToCoaxialAnnulus(0, 1, .5, 2, h)), v(DiskToCoaxialAnnulus(1, .5, 2, h)), 1e-15)
		near(v(AnnulusToCoaxialAnnulus(.5, 1, 0, 2, h)), v(AnnulusToCoaxialDisk(.5, 1, 2, h)), 1e-15)
	}
	for _, p := range [][3]float32{{.5, 1.5, 1}, {2, .25, 3}} {
		lo, e := CoaxialDisks(p[0], p[1], p[2])
		check(t, e == nil, e)
		hi := v(CoaxialDisks(float64(p[0]), float64(p[1]), float64(p[2])))
		near(float64(lo), hi, 32*epsilon[float32]()*math.Abs(hi))
	}
	for _, p := range [][4]float32{{1, .5, 2, 1}, {.4, 0, 1.2, .8}} {
		lo, e := DiskToCoaxialAnnulus(p[0], p[1], p[2], p[3])
		check(t, e == nil, e)
		hi := v(DiskToCoaxialAnnulus(float64(p[0]), float64(p[1]), float64(p[2]), float64(p[3])))
		near(float64(lo), hi, 32*epsilon[float32]()*math.Abs(hi))
	}
}

// Given invalid inputs, when checked in signature order, then errors.As identifies
// InvalidInputError and its original Rust argument name, even with later invalid inputs.
func TestAnnulusToCoaxialDiskAndCoaxialDisksArgumentOrder(t *testing.T) {
	for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, tc := range []struct {
			name string
			f    func() (float64, error)
		}{
			{"r_inner", func() (float64, error) { return AnnulusToCoaxialDisk(bad, 2, 1, 1) }},
			{"r_outer", func() (float64, error) { return AnnulusToCoaxialDisk(1, bad, 1, 1) }},
			{"r2", func() (float64, error) { return AnnulusToCoaxialDisk(1, 2, bad, 1) }},
			{"h", func() (float64, error) { return AnnulusToCoaxialDisk(1, 2, 1, bad) }},
			{"r1_inner", func() (float64, error) { return AnnulusToCoaxialAnnulus(bad, 2, 1, 2, 1) }},
			{"r1_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(1, bad, 1, 2, 1) }},
			{"r2_inner", func() (float64, error) { return AnnulusToCoaxialAnnulus(1, 2, bad, 2, 1) }},
			{"r2_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(1, 2, 1, bad, 1) }},
			{"h", func() (float64, error) { return AnnulusToCoaxialAnnulus(1, 2, 1, 2, bad) }},
			{"r1_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(1, 1, bad, 0, 0) }},
		} {
			_, e := tc.f()
			check(t, errorMatches(e, "InvalidInput:"+tc.name), e)
		}
	}
	for _, tc := range []struct {
		name string
		f    func() (float64, error)
	}{
		{"r1", func() (float64, error) { return CoaxialDisks(-1., math.NaN(), 0) }},
		{"r2", func() (float64, error) { return CoaxialDisks(1., math.Inf(1), 0) }},
		{"r_inner", func() (float64, error) { return DiskToCoaxialAnnulus(1., -1, .5, math.NaN()) }},
		{"r_outer", func() (float64, error) { return DiskToCoaxialAnnulus(1., 2, 1, 1) }},
		{"r_outer", func() (float64, error) { return AnnulusToCoaxialDisk(1., 1, 0, 0) }},
		{"r2", func() (float64, error) { return AnnulusToCoaxialDisk(0., 1, 0, 0) }},
		{"h", func() (float64, error) { return AnnulusToCoaxialDisk(0., 1, 1, 0) }},
		{"r2_outer", func() (float64, error) { return AnnulusToCoaxialAnnulus(0., 1, 1, 1, 0) }},
	} {
		_, e := tc.f()
		check(t, errorMatches(e, "InvalidInput:"+tc.name), e)
	}
}
