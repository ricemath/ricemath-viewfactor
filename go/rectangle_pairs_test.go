package viewfactor

import (
	"math"
	"testing"
)

// Given generated tables, when both precisions run, then all O/X/error rows pass.
func TestParallelRectanglesAndPerpendicularRectanglesReplay(t *testing.T) {
	rectanglePairReplay[float64](t)
	rectanglePairReplay[float32](t)
}

func rectanglePairReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name     string
		f        func(T, T, T) (T, error)
		rows, xs int
	}{
		{"parallel_rectangles", ParallelRectangles[T], 83, 8},
		{"perpendicular_rectangles", PerpendicularRectangles[T], 74, 0},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replay3(t, tc.name, tc.f)
			xs := tc.xs
			if is32[T]() {
				xs = 0
			}
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			check(t, r.rows == tc.rows && r.errorRows == 12 && r.xRows == xs, r)
		})
	}
}

func rectangleValue(t *testing.T, f func(float64, float64, float64) (float64, error), a, b, c float64) float64 {
	t.Helper()
	v, err := f(a, b, c)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func rectangleClose(t *testing.T, got, want, tol float64) {
	t.Helper()
	if math.IsNaN(got) || math.Abs(got-want) > tol {
		t.Fatalf("got %.17g want %.17g tolerance %g", got, want, tol)
	}
}

// Given cube and box enclosures, when their five face factors sum, then the sum is one.
func TestParallelRectanglesCubeAndBoxFacesSumToOne(t *testing.T) {
	for _, s := range []float64{1e-20, 1, 3e20} {
		opposite := rectangleValue(t, ParallelRectangles[float64], s, s, s)
		side := rectangleValue(t, PerpendicularRectangles[float64], s, s, s)
		rectangleClose(t, opposite+4*side, 1, 8*epsilon[float64]())
	}
	for _, v := range [][3]float64{{1, 2, 3}, {0.01, 5, 0.2}, {40, 0.5, 7}} {
		a, b, c := v[0], v[1], v[2]
		sum := rectangleValue(t, ParallelRectangles[float64], a, b, c) + 2*rectangleValue(t, PerpendicularRectangles[float64], b, c, a) + 2*rectangleValue(t, PerpendicularRectangles[float64], a, c, b)
		rectangleClose(t, sum, 1, 16*epsilon[float64]())
	}
}

// Given swapped widths, when factors are evaluated, then symmetry and area reciprocity hold.
func TestParallelRectanglesSymmetryAndPerpendicularRectanglesReciprocity(t *testing.T) {
	for _, v := range [][3]float64{{1, 2, 0.5}, {1e-3, 4, 2}, {300, 0.7, 1}} {
		w, h, l := v[0], v[1], v[2]
		f := rectangleValue(t, ParallelRectangles[float64], w, h, l)
		rectangleClose(t, rectangleValue(t, ParallelRectangles[float64], h, w, l), f, 4*epsilon[float64]()*math.Abs(f))
		f12 := rectangleValue(t, PerpendicularRectangles[float64], w, h, l)
		f21 := rectangleValue(t, PerpendicularRectangles[float64], h, w, l)
		back, err := Reciprocity(f12, w*l, h*l)
		if err != nil {
			t.Fatal(err)
		}
		rectangleClose(t, back, f21, 16*epsilon[float64]()*math.Abs(f21))
	}
}

// Given far separation or a long common edge, when evaluated, then the limiting forms hold.
func TestParallelRectanglesAndPerpendicularRectanglesLimits(t *testing.T) {
	want := 2e-10 / math.Pi
	rectangleClose(t, rectangleValue(t, ParallelRectangles[float64], 1e-5, 2e-5, 1), want, 1e-9*want)
	want = (4 - math.Hypot(1, 3)) / 2
	rectangleClose(t, rectangleValue(t, PerpendicularRectangles[float64], 1, 3, 1e9), want, 1e-7*want)
}

// Given float32 inputs, when both precisions run, then pair factors agree within 32 eps relative.
func TestParallelRectanglesAndPerpendicularRectanglesPrecision(t *testing.T) {
	for _, v := range [][3]float32{{0.3, 2, 1}, {1e-4, 7, 0.5}, {50, 50, 1}} {
		for _, tc := range []struct {
			narrow func(float32, float32, float32) (float32, error)
			wide   func(float64, float64, float64) (float64, error)
		}{
			{ParallelRectangles[float32], ParallelRectangles[float64]},
			{PerpendicularRectangles[float32], PerpendicularRectangles[float64]},
		} {
			narrow, err := tc.narrow(v[0], v[1], v[2])
			if err != nil {
				t.Fatal(err)
			}
			wide := rectangleValue(t, tc.wide, float64(v[0]), float64(v[1]), float64(v[2]))
			rectangleClose(t, float64(narrow), wide, 32*epsilon[float32]()*wide)
		}
	}
}

// Given invalid lengths, when validated, then the first argument error matches Rust.
func TestParallelRectanglesAndPerpendicularRectanglesInputsAreCheckedInOrder(t *testing.T) {
	for _, tc := range []struct {
		f       func(float64, float64, float64) (float64, error)
		a, b, c float64
		name    string
	}{
		{ParallelRectangles[float64], -1, math.NaN(), 0, "a"},
		{ParallelRectangles[float64], 1, math.Inf(1), 0, "b"},
		{PerpendicularRectangles[float64], 1, 1, 0, "l"},
	} {
		_, err := tc.f(tc.a, tc.b, tc.c)
		if !errorMatches(err, "InvalidInput:"+tc.name) {
			t.Fatalf("want %s got %v", tc.name, err)
		}
	}
	_, err := ParallelRectangles(float32(1), float32(math.Inf(1)), float32(0))
	if !errorMatches(err, "InvalidInput:b") {
		t.Fatal(err)
	}
}
