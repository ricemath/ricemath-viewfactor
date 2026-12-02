package viewfactor

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func rectangleFromArgs[T Float](a []T) Rect[T] { return Rect[T]{a[0], a[1], a[2], a[3]} }

// Given generated offset tables, when both precisions run, then O/X and named errors match.
func TestParallelRectanglesOffsetAndPerpendicularRectanglesOffsetReplay(t *testing.T) {
	offsetRectangleReplay[float64](t)
	offsetRectangleReplay[float32](t)
}

func offsetRectangleReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, path, columns    string
		rows, errs, errs32, xs int
		f                      func([]T) (T, error)
	}{
		{"parallel_rectangles_offset", "../tests/fixtures/values", "a1 a2 a3 a4 a5 a6 a7 a8 a9", 25, 7, 7, 0, func(a []T) (T, error) {
			return ParallelRectanglesOffset(rectangleFromArgs(a[:4]), rectangleFromArgs(a[4:8]), a[8])
		}},
		{"perpendicular_rectangles_offset", "../tests/data/perp_offset", "a1 a2 a3 a4 a5 a6 a7 a8", 26, 9, 10, 8, func(a []T) (T, error) {
			return PerpendicularRectanglesOffset(rectangleFromArgs(a[:4]), rectangleFromArgs(a[4:8]))
		}},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replayTable(t, tc.path+suffix[T]()+".tsv", tc.name, strings.Fields(tc.columns), tc.f, false)
			xs := tc.xs
			if is32[T]() {
				xs = 0
			}
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			check(t, r.rows == tc.rows && r.xRows == xs, r)
			wantErrors := tc.errs
			if is32[T]() {
				wantErrors = tc.errs32
			}
			check(t, r.errorRows == wantErrors, r)
		})
	}
}

func offsetValue(t *testing.T, f func(Rect[float64], Rect[float64]) (float64, error), a, b Rect[float64]) float64 {
	t.Helper()
	v, err := f(a, b)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given equal opposed rectangles, when offset sums run, then they match the pair formulas.
func TestParallelRectanglesOffsetEqualOpposedAndPerpendicularRectanglesOffsetCommonEdge(t *testing.T) {
	for _, v := range [][3]float64{{1, 1, 1}, {2, 3, 1}, {0.5, 1.5, 2}} {
		a, b, z := v[0], v[1], v[2]
		r := Rect[float64]{0, a, 0, b}
		got, err := ParallelRectanglesOffset(r, r, z)
		if err != nil {
			t.Fatal(err)
		}
		rectangleClose(t, got, rectangleValue(t, ParallelRectangles[float64], a, b, z), 1e-12)
	}
	for _, v := range [][3]float64{{1, 1, 1}, {0.1, 2, 3}, {4, 0.2, 1.5}} {
		w, h, l := v[0], v[1], v[2]
		got := offsetValue(t, PerpendicularRectanglesOffset[float64], Rect[float64]{0, w, 0, l}, Rect[float64]{0, h, 0, l})
		rectangleClose(t, got, rectangleValue(t, PerpendicularRectangles[float64], w, h, l), 2e-14)
	}
}

// Given translated or split targets, when evaluated, then translation, additivity, and reciprocity hold.
func TestParallelRectanglesOffsetProperties(t *testing.T) {
	a, b := Rect[float64]{0, 1, 0, 2}, Rect[float64]{0.5, 2.5, -1, 1}
	f := func(a, b Rect[float64]) (float64, error) { return ParallelRectanglesOffset(a, b, 1) }
	whole := offsetValue(t, f, a, b)
	rectangleClose(t, 2*whole, 4*offsetValue(t, f, b, a), 1e-13)
	shift := func(r Rect[float64]) Rect[float64] { return Rect[float64]{r.X0 + 3, r.X1 + 3, r.Y0 - 7, r.Y1 - 7} }
	b.X1 = 1.5
	rectangleClose(t, offsetValue(t, f, a, b), offsetValue(t, f, shift(a), shift(b)), 1e-13)
	b.X1 = 2.5
	lower, upper := b, b
	lower.Y1, upper.Y0 = 0, 0
	rectangleClose(t, offsetValue(t, f, a, lower)+offsetValue(t, f, a, upper), whole, 1e-13)
}

func TestPerpendicularRectanglesOffsetSplittingReciprocityAndPrecision(t *testing.T) {
	a, b := Rect[float64]{0.25, 2, -1, 2}, Rect[float64]{0.5, 1.5, -0.5, 1}
	f := PerpendicularRectanglesOffset[float64]
	whole := offsetValue(t, f, a, b)
	for _, pair := range [][2]Rect[float64]{{{0.5, 1, -0.5, 1}, {1, 1.5, -0.5, 1}}, {{0.5, 1.5, -0.5, 0}, {0.5, 1.5, 0, 1}}} {
		rectangleClose(t, offsetValue(t, f, a, pair[0])+offsetValue(t, f, a, pair[1]), whole, 1e-14)
	}
	rectangleClose(t, whole*5.25, offsetValue(t, f, b, a)*1.5, 1e-14)
	narrow, err := PerpendicularRectanglesOffset(Rect[float32]{0.25, 2, -1, 2}, Rect[float32]{0.5, 1.5, -0.5, 1})
	if err != nil {
		t.Fatal(err)
	}
	rectangleClose(t, float64(narrow), whole, 1e-6)
}

// Given multiple invalid arguments, when checked, then errors.As names the first Rust argument.
func TestParallelRectanglesOffsetInvalidInputsNameTheFailingArgument(t *testing.T) {
	good := Rect[float64]{0, 1, 0, 1}
	reversed, nan := Rect[float64]{1, 0, 0, 1}, Rect[float64]{math.NaN(), 1, 0, 1}
	for _, tc := range []struct {
		a, b Rect[float64]
		z    float64
		name string
	}{
		{reversed, nan, 0, "r1"}, {good, nan, 0, "r2"}, {good, good, 0, "z"},
	} {
		_, err := ParallelRectanglesOffset(tc.a, tc.b, tc.z)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name {
			t.Fatalf("want %s got %v", tc.name, err)
		}
	}
}

// Given float32 rectangles, when both precisions run, then parallel offset factors agree within 1e-5 absolute.
func TestParallelRectanglesOffsetPrecision(t *testing.T) {
	for _, tc := range []struct {
		a, b Rect[float32]
		z    float32
	}{
		{Rect[float32]{0, 1, 0, 1}, Rect[float32]{0, 1, 0, 1}, 1},
		{Rect[float32]{0, 2, 0, 1}, Rect[float32]{0.5, 2.5, -1, 1}, 0.5},
	} {
		widen := func(r Rect[float32]) Rect[float64] {
			return Rect[float64]{float64(r.X0), float64(r.X1), float64(r.Y0), float64(r.Y1)}
		}
		narrow, err := ParallelRectanglesOffset(tc.a, tc.b, tc.z)
		if err != nil {
			t.Fatal(err)
		}
		wide, err := ParallelRectanglesOffset(widen(tc.a), widen(tc.b), float64(tc.z))
		if err != nil {
			t.Fatal(err)
		}
		rectangleClose(t, float64(narrow), wide, 1e-5)
	}
}

// Given malformed bounds and coordinates, when checked, then finite checks precede bounds and signs.
func TestRectValidationOrder(t *testing.T) {
	good := Rect[float64]{0, 1, 0, 1}
	for _, tc := range []struct {
		a, b         Rect[float64]
		name, reason string
	}{
		{Rect[float64]{1, 0, math.NaN(), 1}, good, "r1", "must be finite"},
		{Rect[float64]{0, 1, 1, 0}, good, "r1", "x0 must be less than x1 and y0 less than y1"},
		{Rect[float64]{-1, 1, 0, 1}, Rect[float64]{0, 1, 0, math.Inf(1)}, "r2", "must be finite"},
		{Rect[float64]{-1, 1, 0, 1}, good, "r1", "x0 must be at least 0"},
		{good, Rect[float64]{-1, 1, 0, 1}, "r2", "x0 must be at least 0"},
	} {
		_, err := PerpendicularRectanglesOffset(tc.a, tc.b)
		var invalid *InvalidInputError
		if !errors.As(err, &invalid) || invalid.Name != tc.name || invalid.Reason != tc.reason {
			t.Fatalf("want %s: %s got %v", tc.name, tc.reason, err)
		}
	}
	for i := range 4 {
		coords := [4]float64{0, 1, 0, 1}
		coords[i] = math.NaN()
		_, err := ParallelRectanglesOffset(good, rectangleFromArgs(coords[:]), 0)
		if !errorMatches(err, "InvalidInput:r2") {
			t.Fatal(err)
		}
	}
}
