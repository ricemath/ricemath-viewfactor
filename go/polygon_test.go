package viewfactor

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func polyParse(t *testing.T, s string) []Point3[float64] {
	t.Helper()
	f := strings.Split(s, " ")
	var out []Point3[float64]
	for i := 0; i+2 < len(f); i += 3 {
		var p Point3[float64]
		for k := range p {
			v, err := strconv.ParseFloat(f[i+k], 64)
			check(t, err == nil, err)
			p[k] = v
		}
		out = append(out, p)
	}
	return out
}

func polyRun(a, b []Point3[float64]) (PolygonResult[float64], error) {
	return PolygonViewFactor(a, b, make([]Point3[float64], PolygonWorkLen(len(a), len(b))), DefaultPolygonOptions[float64]())
}

// Given the mpmath fixture tests/fixtures/polygon.tsv, when each row runs, then F_ab is within the row tolerance.
func TestPolygonViewFactorFixture(t *testing.T) {
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/fixtures/polygon.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		check(t, len(f) == 7 && f[0] == "polygon_view_factor", line)
		tol, err := strconv.ParseFloat(f[2], 64)
		check(t, err == nil, err)
		want, err := strconv.ParseFloat(f[5], 64)
		check(t, err == nil, err)
		r, err := polyRun(polyParse(t, f[3]), polyParse(t, f[4]))
		check(t, err == nil, err)
		check(t, math.Abs(r.FAB-want) <= tol, f[1])
		check(t, math.Abs(r.FBA*r.AreaB-r.FAB*r.AreaA) <= 1e-12, f[1])
		check(t, r.ErrorEstimate >= 0 && r.ErrorEstimate < 1e-8, f[1])
		rows++
	}
	check(t, rows == 22, rows)
}

var (
	polySquareA = []Point3[float64]{{0, 0, 0}, {1, 0, 0}, {1, 1, 0}, {0, 1, 0}}
	polySquareB = []Point3[float64]{{0, 0, 1}, {0, 1, 1}, {1, 1, 1}, {1, 0, 1}}
)

// Given two unit squares facing each other, when run in float32, then the closed form holds within 2e-4.
func TestPolygonViewFactorSinglePrecisionAndFacingAway(t *testing.T) {
	cv := func(p []Point3[float64]) []Point3[float32] {
		out := make([]Point3[float32], len(p))
		for i, q := range p {
			out[i] = Point3[float32]{float32(q[0]), float32(q[1]), float32(q[2])}
		}
		return out
	}
	r, err := PolygonViewFactor(cv(polySquareA), cv(polySquareB), make([]Point3[float32], 10), DefaultPolygonOptions[float32]())
	check(t, err == nil, err)
	want, err := ParallelRectangles[float32](1, 1, 1)
	check(t, err == nil, err)
	check(t, math.Abs(float64(r.FAB-want)) < 2e-4, r.FAB)
	up := []Point3[float64]{{0, 0, 1}, {1, 0, 1}, {1, 1, 1}, {0, 1, 1}}
	g, err := polyRun(polySquareA, up)
	check(t, err == nil && g.FAB == 0 && g.FBA == 0, g)
}

// Given invalid inputs, when the function runs, then InvalidInputError names the argument.
func TestPolygonViewFactorInvalidInput(t *testing.T) {
	named := func(err error, name string) bool {
		var e *InvalidInputError
		return errors.As(err, &e) && errors.Is(err, ErrInvalidInput) && e.Name == name
	}
	_, err := polyRun(polySquareA[:2], polySquareB)
	check(t, named(err, "a"), err)
	nan := append([]Point3[float64]{}, polySquareA...)
	nan[1][0] = math.NaN()
	_, err = polyRun(nan, polySquareB)
	check(t, named(err, "a"), err)
	bent := append([]Point3[float64]{}, polySquareB...)
	bent[2][2] = 1.5
	_, err = polyRun(polySquareA, bent)
	check(t, named(err, "b"), err)
	_, err = PolygonViewFactor(polySquareA, polySquareB, make([]Point3[float64], 9), DefaultPolygonOptions[float64]())
	check(t, named(err, "work"), err)
	o := DefaultPolygonOptions[float64]()
	o.MaxDepth = 49
	_, err = PolygonViewFactor(polySquareA, polySquareB, make([]Point3[float64], 10), o)
	check(t, named(err, "options"), err)
	l := []Point3[float64]{{0.5, 0, -1}, {0.5, 1, -1}, {0.5, 1, 0}, {0.5, 0.5, 0}, {0.5, 0.5, 1}, {0.5, 0, 1}}
	_, err = polyRun(polySquareA, l)
	check(t, named(err, "b"), err)
}
