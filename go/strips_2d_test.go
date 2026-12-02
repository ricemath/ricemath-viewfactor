package viewfactor

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func twoDCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"crossed_strings":            func(a []T) (T, error) { return CrossedStrings(a[0], a[1], a[2]) },
		"parallel_strips":            func(a []T) (T, error) { return ParallelStrips(a[0], a[1]) },
		"strips_common_edge":         func(a []T) (T, error) { return StripsCommonEdge(a[0], a[1], a[2]) },
		"parallel_strips_offset":     func(a []T) (T, error) { return ParallelStripsOffset(a[0], a[1], a[2], a[3]) },
		"parallel_cylinders":         func(a []T) (T, error) { return ParallelCylinders(a[0], a[1]) },
		"concentric_cylinders":       func(a []T) (T, error) { return ConcentricCylinders(a[0], a[1]) },
		"plane_to_tube_row":          func(a []T) (T, error) { return PlaneToTubeRow(a[0], a[1]) },
		"strip_to_cylinder":          func(a []T) (T, error) { return StripToCylinder(a[0], a[1], a[2], a[3]) },
		"parallel_cylinders_unequal": func(a []T) (T, error) { return ParallelCylindersUnequal(a[0], a[1], a[2]) },
	}
}

// Given generated strip and tube rows, when both precisions replay, then values and named errors match.
func TestCrossedStringsParallelStripsParallelStripsOffsetStripsCommonEdgeReplay(t *testing.T) {
	twoDReplay[float64](t)
	twoDReplay[float32](t)
}

func twoDReplay[T Float](t *testing.T) {
	counts := map[string][3]int{"crossed_strings": {21, 14, 0}, "parallel_strips": {21, 8, 8}, "strips_common_edge": {61, 12, 0}, "parallel_strips_offset": {127, 15, 0}, "parallel_cylinders": {22, 10, 0}, "concentric_cylinders": {19, 10, 0}, "plane_to_tube_row": {22, 10, 0}, "strip_to_cylinder": {46, 18, 8}, "parallel_cylinders_unequal": {31, 6, 8}}
	for name, call := range twoDCalls[T]() {
		t.Run(name+suffix[T](), func(t *testing.T) {
			path := "../tests/fixtures/values"
			columns := "a1 a2 a3 a4 a5 a6 a7 a8 a9"
			if name == "parallel_cylinders_unequal" {
				path = "../tests/data/unequal_tubes"
				columns = "a1 a2 a3"
			}
			r := replayTable(t, path+suffix[T]()+".tsv", name, strings.Fields(columns), call, name == "parallel_cylinders_unequal")
			t.Logf("%s%s: %+v", name, suffix[T](), r)
			want := counts[name]
			if is32[T]() {
				want[2] = 0
			}
			check(t, [3]int{r.rows, r.errorRows, r.xRows} == want, r)
		})
	}
}

func twoDValue(t *testing.T, name string, a ...float64) float64 {
	t.Helper()
	y, e := twoDCalls[float64]()[name](a)
	if e != nil {
		t.Fatal(e)
	}
	return y
}

// Given equal widths and zero offset, when evaluated, then the direct strip factor agrees.
func TestParallelStripsOffsetZeroMatchesParallelStrips(t *testing.T) {
	for _, a := range [][2]float64{{1, 1}, {2, 0.5}, {0.25, 3}} {
		rectangleClose(t, twoDValue(t, "parallel_strips_offset", a[0], a[0], 0, a[1]), twoDValue(t, "parallel_strips", a[0], a[1]), 1e-14)
	}
}

// Given unequal offset strips, when direction is reversed, then width-weighted factors agree.
func TestParallelStripsOffsetReciprocity(t *testing.T) {
	for _, a := range [][4]float64{{1, 2, 0.5, 1}, {2, 0.75, -0.4, 1.5}, {1.2, 1.2, 0, 0.8}} {
		f := twoDValue(t, "parallel_strips_offset", a[:]...)
		g := twoDValue(t, "parallel_strips_offset", a[1], a[0], -a[2], a[3])
		rectangleClose(t, a[0]*f, a[1]*g, 1e-13)
	}
}

// Given a right angle, when common-edge strips are evaluated, then the perpendicular formula agrees.
func TestParallelStripsCommonEdgeRightAngle(t *testing.T) {
	for _, a := range [][2]float64{{1, 1}, {2, 1}, {1, 3}} {
		want := (a[0] + a[1] - math.Hypot(a[0], a[1])) / (2 * a[0])
		rectangleClose(t, twoDValue(t, "strips_common_edge", a[0], a[1], math.Pi/2), want, 1e-14*math.Abs(want))
	}
}

// Given increasing angles, when common-edge strips are evaluated, then their factors decrease.
func TestParallelStripsCommonEdgeFallsWithAngle(t *testing.T) {
	for _, a := range [][2]float64{{1, 1}, {2, 0.5}} {
		f := func(angle float64) float64 { return twoDValue(t, "strips_common_edge", a[0], a[1], angle) }
		check(t, f(0.5) > f(1.5) && f(1.5) > f(2.5), a)
	}
}

// Given two points per strip or tube function, when both types evaluate, then fixture-scaled precision agrees.
func TestCrossedStringsParallelStripsParallelStripsOffsetPrecision(t *testing.T) {
	points := map[string][][]float32{
		"crossed_strings": {{2, 1, 1}, {4, 2.5, 1.5}}, "parallel_strips": {{1, 1}, {2.5, 0.75}},
		"strips_common_edge": {{1, 1, 1.2}, {0.5, 2, 0.8}}, "parallel_strips_offset": {{1, 1, 0, 1}, {1, 1.5, 2, 0.8}},
		"parallel_cylinders": {{1, 2}, {1, 10}}, "concentric_cylinders": {{1, 2}, {3, 7}}, "plane_to_tube_row": {{1, 1}, {1, 10}}, "strip_to_cylinder": {{0.5, -1, 1, 2}, {0.25, 0, 1, 1}}, "parallel_cylinders_unequal": {{1, 2, 3.5}},
	}
	for name, rows := range points {
		for _, a := range rows {
			b := make([]float64, len(a))
			for i, v := range a {
				b[i] = float64(v)
			}
			x, e := twoDCalls[float32]()[name](a)
			check(t, e == nil, e)
			y := twoDValue(t, name, b...)
			scale := math.Abs(y)
			if name == "crossed_strings" {
				scale = (b[0] + b[1]) / (2 * b[2])
			}
			if name == "parallel_strips_offset" {
				w1, w2, s, h := b[0], b[1], b[2], b[3]
				scale = (math.Hypot(s+w2, h) + math.Hypot(s-w1, h) + math.Hypot(s, h) + math.Hypot((s+w2)-w1, h)) / (2 * w1)
			}
			tol := 32 * epsilon[float32]() * scale
			if name == "parallel_cylinders_unequal" {
				tol = 1e-6
			}
			rectangleClose(t, float64(x), y, tol)
		}
	}
}

// Given invalid strings or angles, when called, then errors.As identifies the Rust kind and first input.
func TestCrossedStringsParallelStripsNamedInputAndRangeErrors(t *testing.T) {
	for _, tc := range []struct {
		name  string
		a     []float64
		input string
	}{
		{"strips_common_edge", []float64{1, 1, 0}, "angle"},
		{"strips_common_edge", []float64{1, 1, math.Pi}, "angle"},
		{"crossed_strings", []float64{-1, -1, -1}, "crossed"},
		{"crossed_strings", []float64{1, 0, 0}, "uncrossed"},
		{"crossed_strings", []float64{1, 1, 0}, "w1"},
		{"crossed_strings", []float64{math.NaN(), 0, 0}, "crossed"},
		{"crossed_strings", []float64{1, 2, 1}, ""},
		{"crossed_strings", []float64{4, 1, 1}, ""},
	} {
		_, err := twoDCalls[float64]()[tc.name](tc.a)
		if tc.input == "" {
			var e *NoValueError
			check(t, errors.As(err, &e), err)
		} else {
			var e *InvalidInputError
			check(t, errors.As(err, &e) && e.Name == tc.input, err)
		}
	}
}
