package viewfactor

import (
	"math"
	"strings"
	"testing"
)

// Given generated sphere tables, when both types replay, then values, cross checks and errors match Rust.
func TestSphereToCoaxialDiskSphereToRectangleCornerConcentricSpheresSphereToParallelRectangleOffsetSphereToCoaxialAnnulusSphereToTriangleReplay(t *testing.T) {
	sphereReplay[float64](t)
	sphereReplay[float32](t)
}

func sphereReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, path          string
		rows, errors, cross int
		call                func([]T) (T, error)
	}{
		{"sphere_to_coaxial_disk", "../tests/fixtures/values", 21, 8, 8, func(a []T) (T, error) { return SphereToCoaxialDisk(a[0], a[1]) }},
		{"sphere_to_rectangle_corner", "../tests/fixtures/values", 65, 12, 0, func(a []T) (T, error) { return SphereToRectangleCorner(a[0], a[1], a[2]) }},
		{"concentric_spheres", "../tests/fixtures/values", 19, 10, 0, func(a []T) (T, error) { return ConcentricSpheres(a[0], a[1]) }},
		{"sphere_to_parallel_rectangle_offset", "../tests/data/sphere_offset", 8, 3, 5, func(a []T) (T, error) { return SphereToParallelRectangleOffset(a[0], a[1], a[2], a[3], a[4]) }},
		{"sphere_to_coaxial_annulus", "../tests/data/sphere_offset", 8, 3, 5, func(a []T) (T, error) { return SphereToCoaxialAnnulus(a[0], a[1], a[2]) }},
		{"sphere_to_triangle", "../tests/data/sphere_offset", 8, 3, 5, func(a []T) (T, error) {
			return SphereToTriangle([3]T{a[0], a[1], a[2]}, [3]T{a[3], a[4], a[5]}, [3]T{a[6], a[7], a[8]})
		}},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replayTable(t, tc.path+suffix[T]()+".tsv", tc.name, strings.Fields("a1 a2 a3 a4 a5 a6 a7 a8 a9"), tc.call, false)
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			cross := tc.cross
			if is32[T]() {
				cross = 0
			}
			check(t, r.rows == tc.rows && r.errorRows == tc.errors && r.xRows == cross, r)
		})
	}
}

// Given large targets and a distant small disk, when evaluated, then the half-space and far limits hold.
func TestSphereToCoaxialDiskSphereToRectangleCornerLimits(t *testing.T) {
	q := sphereValue(t, SphereToRectangleCorner[float64], 1e8, 1e8, 1)
	rectangleClose(t, 4*q, 0.5, 1e-7)
	d := sphereValue(t, SphereToCoaxialDisk[float64], 1e8, 1)
	rectangleClose(t, d, 0.5, 1e-7)
	d = sphereValue(t, SphereToCoaxialDisk[float64], 1e-4, 1)
	far := 1e-4 * 1e-4 / 4
	rectangleClose(t, d, far, 1e-8*far)
}

// Given radii one and two, when the concentric factor is evaluated, then it is exactly one quarter.
func TestConcentricSpheresRatioIsExact(t *testing.T) {
	check(t, sphereValue(t, ConcentricSpheres[float64], 1, 2) == 0.25, "ratio")
}

// Given two points per original sphere function, when evaluated in both types, then they agree within 32 eps.
func TestSphereToCoaxialDiskSphereToRectangleCornerConcentricSpheresF32AgreesWithF64(t *testing.T) {
	for _, tc := range []struct {
		f32    func([]float32) (float32, error)
		f64    func([]float64) (float64, error)
		points [][]float32
	}{
		{func(a []float32) (float32, error) { return SphereToCoaxialDisk(a[0], a[1]) }, func(a []float64) (float64, error) { return SphereToCoaxialDisk(a[0], a[1]) }, [][]float32{{1, 1}, {0.25, 2}}},
		{func(a []float32) (float32, error) { return SphereToRectangleCorner(a[0], a[1], a[2]) }, func(a []float64) (float64, error) { return SphereToRectangleCorner(a[0], a[1], a[2]) }, [][]float32{{1, 2, 1}, {0.5, 0.5, 3}}},
		{func(a []float32) (float32, error) { return ConcentricSpheres(a[0], a[1]) }, func(a []float64) (float64, error) { return ConcentricSpheres(a[0], a[1]) }, [][]float32{{1, 2}, {0.3, 1.7}}},
	} {
		for _, a := range tc.points {
			b := make([]float64, len(a))
			for i, v := range a {
				b[i] = float64(v)
			}
			x, e := tc.f32(a)
			check(t, e == nil, e)
			y, e := tc.f64(b)
			check(t, e == nil, e)
			rectangleClose(t, float64(x), y, 32*epsilon[float32]()*math.Abs(y))
		}
	}
}

// Given rectangles and annuli, when decomposed into quadrants or tiles, then their factors add.
func TestSphereToParallelRectangleOffsetSphereToCoaxialAnnulusGeometricProperties(t *testing.T) {
	for _, a := range [][3]float64{{1, 2, 1}, {0.1, 0.3, 2}, {4, 0.2, 1.5}} {
		x, y, h := a[0], a[1], a[2]
		f := sphereValue(t, SphereToParallelRectangleOffset[float64], -x, x, -y, y, h)
		rectangleClose(t, f, 4*sphereValue(t, SphereToRectangleCorner[float64], x, y, h), 1e-14)
		tiles := 0.0
		for _, xb := range [][2]float64{{-x, 0}, {0, x}} {
			for _, yb := range [][2]float64{{-y, 0}, {0, y}} {
				tiles += sphereValue(t, SphereToParallelRectangleOffset[float64], xb[0], xb[1], yb[0], yb[1], h)
			}
		}
		rectangleClose(t, f, tiles, 1e-14)
		rectangleClose(t, sphereValue(t, SphereToCoaxialAnnulus[float64], 0, x, h), sphereValue(t, SphereToCoaxialDisk[float64], x, h), 1e-14)
	}
}

// Given a rectangle and its triangles, when split or reversed, then solid angles add and preserve symmetry.
func TestSphereToTriangleGeometricProperties(t *testing.T) {
	for _, a := range [][5]float64{{-1, 2, -2, 3, 1}, {1, 3, 2, 4, 0.2}} {
		x0, x1, y0, y1, h := a[0], a[1], a[2], a[3], a[4]
		p, q, r, s := [3]float64{x0, y0, h}, [3]float64{x1, y0, h}, [3]float64{x1, y1, h}, [3]float64{x0, y1, h}
		tri := func(p, q, r [3]float64) float64 {
			f, e := SphereToTriangle(p, q, r)
			if e != nil {
				t.Fatal(e)
			}
			return f
		}
		f := sphereValue(t, SphereToParallelRectangleOffset[float64], x0, x1, y0, y1, h)
		rectangleClose(t, f, tri(p, q, r)+tri(p, r, s), 1e-14)
		var c [3]float64
		for i := range c {
			c[i] = (p[i] + q[i] + r[i]) / 3
		}
		rectangleClose(t, tri(p, q, r), tri(p, q, c)+tri(q, r, c)+tri(r, p, c), 1e-14)
		rectangleClose(t, tri(p, q, r), tri(r, q, p), 1e-14)
		rectangleClose(t, f, sphereValue(t, SphereToParallelRectangleOffset[float64], -x1, -x0, y0, y1, h), 1e-14)
	}
}

// Given invalid arguments, when validated, then errors.As identifies the first Rust input name.
func TestSphereToCoaxialDiskSphereToRectangleCornerConcentricSpheresInputsAreCheckedInOrder(t *testing.T) {
	for _, tc := range []struct {
		name string
		call func() (float64, error)
	}{
		{"r", func() (float64, error) { return SphereToCoaxialDisk(-1.0, math.NaN()) }},
		{"h", func() (float64, error) { v, e := SphereToCoaxialDisk(float32(1), float32(0)); return float64(v), e }},
		{"a", func() (float64, error) { return SphereToRectangleCorner(math.Inf(1), 1, 1) }},
		{"b", func() (float64, error) { return SphereToRectangleCorner(1.0, -2, math.NaN()) }},
		{"h", func() (float64, error) {
			v, e := SphereToRectangleCorner(float32(1), 1, float32(math.NaN()))
			return float64(v), e
		}},
		{"r_inner", func() (float64, error) { return ConcentricSpheres(0.0, 1) }},
		{"r_outer", func() (float64, error) { return ConcentricSpheres(2.0, 1) }},
		{"r_outer", func() (float64, error) { v, e := ConcentricSpheres(float32(1), 1); return float64(v), e }},
	} {
		_, e := tc.call()
		check(t, errorMatches(e, "InvalidInput:"+tc.name), e)
	}
}

// Given a nonfinite vertex coordinate or multiple invalid inputs, when checked, then Rust's input order wins.
func TestSphereToTriangleSphereToParallelRectangleOffsetSphereToCoaxialAnnulusNonfiniteVerticesAndCheckOrder(t *testing.T) {
	for _, bad := range []float32{float32(math.NaN()), float32(math.Inf(1)), float32(math.Inf(-1))} {
		for i := 0; i < 9; i++ {
			p := [3][3]float32{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
			p[i/3][i%3] = bad
			_, e := SphereToTriangle(p[0], p[1], p[2])
			check(t, errorMatches(e, "InvalidInput:"+[]string{"p0", "p1", "p2"}[i/3]), e)
		}
		_, e := SphereToParallelRectangleOffset(bad, 1, 0, 1, 1)
		check(t, errorMatches(e, "InvalidInput:x0"), e)
		_, e = SphereToCoaxialAnnulus(bad, 0, bad)
		check(t, errorMatches(e, "InvalidInput:r_inner"), e)
	}
}

func sphereValue(t *testing.T, f any, a ...float64) float64 {
	t.Helper()
	var v float64
	var err error
	switch call := f.(type) {
	case func(float64, float64) (float64, error):
		v, err = call(a[0], a[1])
	case func(float64, float64, float64) (float64, error):
		v, err = call(a[0], a[1], a[2])
	case func(float64, float64, float64, float64, float64) (float64, error):
		v, err = call(a[0], a[1], a[2], a[3], a[4])
	default:
		t.Fatal("unsupported sphere call")
	}
	if err != nil {
		t.Fatal(err)
	}
	return v
}
