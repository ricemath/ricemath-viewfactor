package viewfactor

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

func requireTest(t *testing.T, ok bool, detail any) {
	t.Helper()
	if !ok {
		t.Fatal(detail)
	}
}

func value(t *testing.T, y float64, err error) float64 {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	return y
}
func coverage(r report) bool { return r.rows >= 21 && r.errorRows == 8 && r.xRows == 0 }
func TestReplayCoverage(t *testing.T) {
	requireTest(t, coverage(report{rows: 135, errorRows: 8}), "denser grid rejected")
	for _, r := range []report{{rows: 20, errorRows: 8}, {rows: 135, errorRows: 7}, {rows: 135, errorRows: 9}, {rows: 135, errorRows: 8, xRows: 1}} {
		requireTest(t, !coverage(r), r)
	}
}

func cylinderReplays[T Float](t *testing.T) {
	for i, f := range []func(T, T) (T, error){CylinderEndToEnd[T], CylinderEndToSide[T], CylinderSideToEnd[T], CylinderSideToSelf[T]} {
		name := []string{"cylinder_end_to_end", "cylinder_end_to_side", "cylinder_side_to_end", "cylinder_side_to_self"}[i]
		r := replay2(t, name, f)
		t.Logf("%s: %+v", name, r)
		requireTest(t, coverage(r), r)
	}
	for i, f := range []func(T, T, T) (T, error){CoaxialCylindersOuterToInner[T], CoaxialCylindersInnerToOuter[T], CoaxialCylindersOuterToSelf[T], CoaxialCylindersOuterToEnd[T]} {
		name := []string{"coaxial_cylinders_outer_to_inner", "coaxial_cylinders_inner_to_outer", "coaxial_cylinders_outer_to_self", "coaxial_cylinders_outer_to_end"}[i]
		path := "../tests/data/coaxial_cylinders.tsv"
		if is32[T]() {
			path = "../tests/data/coaxial_cylinders_f32.tsv"
		}
		r := replayTable(t, path, name, []string{"r_inner", "r_outer", "l"}, func(a []T) (T, error) { return f(a[0], a[1], a[2]) }, true)
		t.Logf("%s: %+v", name, r)
		wantX := 8
		if is32[T]() {
			wantX = 0
		}
		requireTest(t, r.rows == 38 && r.errorRows == 18 && r.xRows == wantX, r)
	}
}
func TestReplayF64(t *testing.T) { cylinderReplays[float64](t) }
func TestReplayF32(t *testing.T) { cylinderReplays[float32](t) }
func TestCylinderEndToEndProperties(t *testing.T) {
	for _, r := range []float64{1e-4, 1, 1e4} {
		a, e := CylinderEndToEnd(r, 1)
		a = value(t, a, e)
		b, e := CylinderEndToSide(r, 1)
		b = value(t, b, e)
		c, e := CylinderSideToEnd(r, 1)
		c = value(t, c, e)
		d, e := CylinderSideToSelf(r, 1)
		d = value(t, d, e)
		requireTest(t, math.Abs(a+b-1) <= 4*epsilon[float64](), "end sum")
		requireTest(t, math.Abs(2*c+d-1) <= 8*epsilon[float64](), "side sum")
		left, right := math.Pi*r*r*b, 2*math.Pi*r*c
		requireTest(t, math.Abs(left-right) <= 1e-14*math.Abs(right), "reciprocity")
	}
	a, e := CylinderSideToSelf(1., 1e6)
	requireTest(t, value(t, a, e) > 1-1e-5, "long limit")
	a, e = CylinderEndToEnd(1e6, 1.)
	requireTest(t, value(t, a, e) > 1-1e-5, "flat limit")
	high := []func(float64, float64) (float64, error){CylinderEndToEnd[float64], CylinderEndToSide[float64], CylinderSideToEnd[float64], CylinderSideToSelf[float64]}
	low := []func(float32, float32) (float32, error){CylinderEndToEnd[float32], CylinderEndToSide[float32], CylinderSideToEnd[float32], CylinderSideToSelf[float32]}
	for i, f := range high {
		for _, r := range []float64{1, 2} {
			y, e := f(r, 1)
			y = value(t, y, e)
			z, e := low[i](float32(r), 1)
			requireTest(t, e == nil && math.Abs(float64(z)-y) <= 32*epsilon[float32]()*math.Abs(y), "precision")
		}
		_, err := f(math.NaN(), 0)
		var bad *InvalidInputError
		requireTest(t, errors.As(err, &bad) && bad.Name == "r", "radius order")
	}
	_, err := CylinderEndToEnd(1., 0.)
	var bad *InvalidInputError
	requireTest(t, errors.As(err, &bad) && bad.Name == "h", "zero height")
}

func TestCoaxialCylindersOuterToInnerProperties(t *testing.T) {
	high := []func(float64, float64, float64) (float64, error){CoaxialCylindersOuterToInner[float64], CoaxialCylindersInnerToOuter[float64], CoaxialCylindersOuterToSelf[float64], CoaxialCylindersOuterToEnd[float64]}
	low := []func(float32, float32, float32) (float32, error){CoaxialCylindersOuterToInner[float32], CoaxialCylindersInnerToOuter[float32], CoaxialCylindersOuterToSelf[float32], CoaxialCylindersOuterToEnd[float32]}
	for _, p := range [][2]float64{{1.1, .2}, {2, 1}, {5, 10}} {
		var y [4]float64
		for i, f := range high {
			v, e := f(1, p[0], p[1])
			y[i] = value(t, v, e)
			requireTest(t, v >= 0 && v <= 1, "range")
		}
		requireTest(t, math.Abs(y[0]+y[2]+2*y[3]-1) < 1e-14, "enclosure")
		requireTest(t, math.Abs(y[1]-p[0]*y[0]) < 1e-14, "reciprocity")
	}
	y, e := high[0](1, 2, 1e6)
	requireTest(t, math.Abs(value(t, y, e)-.5) < 1e-6, "long limit")
	for i, f := range high {
		y, e := f(1, 2, 1)
		y = value(t, y, e)
		z, e := low[i](1, 2, 1)
		requireTest(t, e == nil && math.Abs(y-float64(z)) < 2e-6, "precision")
		z64, e := f(1e-20, 2e-20, 1e-20)
		requireTest(t, math.Abs(value(t, z64, e)-y) < 1e-14, "scale")
		for j, p := range [][3]float64{{0, 0, 0}, {1, 0, 0}, {2, 1, 0}, {2, 1, 1}} {
			_, err := f(p[0], p[1], p[2])
			var bad *InvalidInputError
			requireTest(t, errors.As(err, &bad) && bad.Name == []string{"r_inner", "r_outer", "l", "r_outer"}[j], err)
		}
	}
}

type failureCapture struct{ messages []string }

func (c *failureCapture) Helper() {}
func (c *failureCapture) Errorf(f string, a ...any) {
	c.messages = append(c.messages, fmt.Sprintf(f, a...))
}

func TestReplayRejectsWrongValues(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		c := &failureCapture{}
		replay2(c, "cylinder_end_to_end", func(r, h float64) (float64, error) { y, e := CylinderEndToEnd(r, h); return y * factor, e })
		requireTest(t, len(c.messages) == 1 && strings.HasPrefix(c.messages[0], "failed rows"), c.messages)
	}
	c := &failureCapture{}
	replay2(c, "missing", CylinderEndToEnd[float64])
	requireTest(t, len(c.messages) == 1, "missing rows accepted")
}

func TestReplayFloatHelpers(t *testing.T) {
	requireTest(t, !is32[float64]() && is32[float32]() && epsilon[float64]() == 0x1p-52 && epsilon[float32]() == 0x1p-23, "precision constants")
	requireTest(t, abs(float32(-2.5)) == 2.5 && hypot(3., 4.) == 5 && atan(0.) == 0 && sin(float32(0)) == 0 && cos(0.) == 1 && expM1(0.) == 0 && ln(1.) == 0 && ln1p(float32(0)) == 0, "math wrappers")
	requireTest(t, checkFraction("f", 1.) == nil && checkFraction("f", 0.) == nil && checkFraction("f", 2.) != nil && checkFraction("f", math.Inf(1)) != nil, "fraction checks")
	c := &failureCapture{}
	replay3(c, "missing", CoaxialCylindersOuterToInner[float64])
	requireTest(t, len(c.messages) == 1, "missing three-argument rows accepted")
}
