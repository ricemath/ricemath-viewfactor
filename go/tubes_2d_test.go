package viewfactor

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func tubeCalls[T Float]() map[string]func([]T) (T, error) {
	return map[string]func([]T) (T, error){
		"parallel_cylinders":         func(a []T) (T, error) { return ParallelCylinders(a[0], a[1]) },
		"concentric_cylinders":       func(a []T) (T, error) { return ConcentricCylinders(a[0], a[1]) },
		"plane_to_tube_row":          func(a []T) (T, error) { return PlaneToTubeRow(a[0], a[1]) },
		"strip_to_cylinder":          func(a []T) (T, error) { return StripToCylinder(a[0], a[1], a[2], a[3]) },
		"parallel_cylinders_unequal": func(a []T) (T, error) { return ParallelCylindersUnequal(a[0], a[1], a[2]) },
	}
}

// Given generated tube rows, when both types replay, then values, route X and named errors match.
func TestParallelCylindersConcentricCylindersPlaneToTubeRowStripToCylinderParallelCylindersUnequalReplay(t *testing.T) {
	tubeReplay[float64](t)
	tubeReplay[float32](t)
}

func tubeReplay[T Float](t *testing.T) {
	counts := map[string][3]int{"parallel_cylinders": {22, 10, 0}, "concentric_cylinders": {19, 10, 0}, "plane_to_tube_row": {22, 10, 0}, "strip_to_cylinder": {46, 18, 8}, "parallel_cylinders_unequal": {31, 6, 8}}
	for name, call := range tubeCalls[T]() {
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

func tubeValue(t *testing.T, name string, a ...float64) float64 {
	t.Helper()
	y, e := tubeCalls[float64]()[name](a)
	if e != nil {
		t.Fatal(e)
	}
	return y
}

// Given touching cylinders and touching or distant tube rows, when evaluated, then the known limits hold.
func TestParallelCylindersPlaneToTubeRowLimits(t *testing.T) {
	want := 0.5 - 1/math.Pi
	rectangleClose(t, tubeValue(t, "parallel_cylinders", 1, 2), want, 4*epsilon[float64]()*want)
	rectangleClose(t, tubeValue(t, "plane_to_tube_row", 1, 1), 1, 2*epsilon[float64]())
	want = math.Pi / 2 * 1e-6
	rectangleClose(t, tubeValue(t, "plane_to_tube_row", 1, 1e6), want, 1e-6*want)
}

// Given symmetric strips, when evaluated as a whole or half, then the factors agree.
func TestStripToCylinderSymmetricStrip(t *testing.T) {
	for _, a := range [][3]float64{{1, 1, 2}, {0.5, 0.9, 1}, {0.2, 3, 4}, {1e-4, 1e-3, 1}} {
		f := tubeValue(t, "strip_to_cylinder", a[0], -a[1], a[1], a[2])
		g := tubeValue(t, "strip_to_cylinder", a[0], 0, a[1], a[2])
		rectangleClose(t, f, g, 1e-14*math.Abs(g))
	}
}

// Given equal radii or reversed unequal radii, when evaluated, then specialization and reciprocity hold.
func TestParallelCylindersUnequalEqualRadiiAndReciprocity(t *testing.T) {
	for _, a := range [][2]float64{{1, 2}, {1, 4}, {0.5, 3}, {2, 40}} {
		rectangleClose(t, tubeValue(t, "parallel_cylinders_unequal", a[0], a[0], a[1]), tubeValue(t, "parallel_cylinders", a[:]...), 1e-12)
	}
	for _, a := range [][3]float64{{1, 2, 3.5}, {0.3, 1.1, 2}, {1, 1e-3, 1.5}} {
		f := tubeValue(t, "parallel_cylinders_unequal", a[:]...)
		g := tubeValue(t, "parallel_cylinders_unequal", a[1], a[0], a[2])
		rectangleClose(t, a[0]*f, a[1]*g, 1e-12*math.Max(a[0], a[1]))
	}
}

// Given increasing separation, when unequal cylinders are evaluated, then positive factors decrease.
func TestParallelCylindersUnequalFallsWithDistance(t *testing.T) {
	last := math.Inf(1)
	for _, d := range []float64{3, 3.5, 4, 10, 100} {
		f := tubeValue(t, "parallel_cylinders_unequal", 1, 2, d)
		check(t, f > 0 && f < last, f)
		last = f
	}
}

// Given representative tube inputs, when both types evaluate, then the Rust precision bounds hold.
func TestParallelCylindersConcentricCylindersPlaneToTubeRowStripToCylinderPrecision(t *testing.T) {
	points := map[string][][]float32{"parallel_cylinders": {{1, 2}, {1, 10}}, "concentric_cylinders": {{1, 2}, {3, 7}}, "plane_to_tube_row": {{1, 1}, {1, 10}}, "strip_to_cylinder": {{0.5, -1, 1, 2}, {0.25, 0, 1, 1}}, "parallel_cylinders_unequal": {{1, 2, 3.5}}}
	for name, rows := range points {
		for _, a := range rows {
			b := make([]float64, len(a))
			for i, v := range a {
				b[i] = float64(v)
			}
			x, e := tubeCalls[float32]()[name](a)
			check(t, e == nil, e)
			y := tubeValue(t, name, b...)
			tol := 32 * epsilon[float32]() * math.Abs(y)
			if name == "parallel_cylinders_unequal" {
				tol = 1e-6
			}
			rectangleClose(t, float64(x), y, tol)
		}
	}
}

// Given invalid geometry, when evaluated, then the first failing Rust argument is named.
func TestParallelCylindersConcentricCylindersPlaneToTubeRowStripToCylinderNamedErrors(t *testing.T) {
	for _, tc := range []struct {
		name  string
		a     []float64
		input string
	}{
		{"parallel_cylinders", []float64{1, 1.5}, "d"},
		{"parallel_cylinders", []float64{-1, 0}, "r"},
		{"concentric_cylinders", []float64{1, 1}, "r_outer"},
		{"plane_to_tube_row", []float64{2, 1}, "s"},
		{"strip_to_cylinder", []float64{2, 0, 1, 1}, "c"},
		{"strip_to_cylinder", []float64{0.5, 2, 1, 1}, "b2"},
		{"parallel_cylinders_unequal", []float64{0, 1, 3}, "r1"},
	} {
		_, e := tubeCalls[float64]()[tc.name](tc.a)
		check(t, errorMatches(e, "InvalidInput:"+tc.input), e)
	}
}

// Given extreme intermediate magnitudes, when unequal cylinders evaluate, then both types give NoValue.
func TestParallelCylindersUnequalExtremeIntermediates(t *testing.T) {
	_, e := ParallelCylindersUnequal(8e307, 8e307, 1.7e308)
	check(t, errorMatches(e, "NoValue"), e)
	_, e = ParallelCylindersUnequal(float32(1e38), float32(1e38), float32(2e38))
	check(t, errorMatches(e, "NoValue"), e)
}

// Given public Rust modules, when their top-level functions are read, then the Go map has exactly the same 45 names.
func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"cylinder_end_to_end":                       CylinderEndToEnd[float64],
		"cylinder_end_to_side":                      CylinderEndToSide[float64],
		"cylinder_side_to_end":                      CylinderSideToEnd[float64],
		"cylinder_side_to_self":                     CylinderSideToSelf[float64],
		"coaxial_cylinders_outer_to_inner":          CoaxialCylindersOuterToInner[float64],
		"coaxial_cylinders_inner_to_outer":          CoaxialCylindersInnerToOuter[float64],
		"coaxial_cylinders_outer_to_self":           CoaxialCylindersOuterToSelf[float64],
		"coaxial_cylinders_outer_to_end":            CoaxialCylindersOuterToEnd[float64],
		"coaxial_disks":                             CoaxialDisks[float64],
		"disk_to_coaxial_annulus":                   DiskToCoaxialAnnulus[float64],
		"annulus_to_coaxial_disk":                   AnnulusToCoaxialDisk[float64],
		"annulus_to_coaxial_annulus":                AnnulusToCoaxialAnnulus[float64],
		"element_to_parallel_rectangle":             ElementToParallelRectangle[float64],
		"element_to_perpendicular_rectangle":        ElementToPerpendicularRectangle[float64],
		"element_to_coaxial_disk":                   ElementToCoaxialDisk[float64],
		"element_to_sphere":                         ElementToSphere[float64],
		"element_to_parallel_rectangle_offset":      ElementToParallelRectangleOffset[float64],
		"element_to_perpendicular_rectangle_offset": ElementToPerpendicularRectangleOffset[float64],
		"element_to_parallel_disk_offset":           ElementToParallelDiskOffset[float64],
		"element_to_parallel_annulus_offset":        ElementToParallelAnnulusOffset[float64],
		"parallel_rectangles_offset":                ParallelRectanglesOffset[float64],
		"perpendicular_rectangles_offset":           PerpendicularRectanglesOffset[float64],
		"parallel_rectangles":                       ParallelRectangles[float64],
		"perpendicular_rectangles":                  PerpendicularRectangles[float64],
		"reciprocity":                               Reciprocity[float64],
		"summation_remainder":                       SummationRemainder[float64],
		"two_surface_exchange":                      TwoSurfaceExchange[float64],
		"reradiating_exchange":                      ReradiatingExchange[float64],
		"shielded_plates_exchange":                  ShieldedPlatesExchange[float64],
		"gray_enclosure_heat_flows":                 GrayEnclosureHeatFlows[float64],
		"sphere_to_coaxial_disk":                    SphereToCoaxialDisk[float64],
		"sphere_to_rectangle_corner":                SphereToRectangleCorner[float64],
		"concentric_spheres":                        ConcentricSpheres[float64],
		"sphere_to_parallel_rectangle_offset":       SphereToParallelRectangleOffset[float64],
		"sphere_to_coaxial_annulus":                 SphereToCoaxialAnnulus[float64],
		"sphere_to_triangle":                        SphereToTriangle[float64],
		"crossed_strings":                           CrossedStrings[float64],
		"parallel_strips":                           ParallelStrips[float64],
		"strips_common_edge":                        StripsCommonEdge[float64],
		"parallel_strips_offset":                    ParallelStripsOffset[float64],
		"parallel_cylinders":                        ParallelCylinders[float64],
		"concentric_cylinders":                      ConcentricCylinders[float64],
		"plane_to_tube_row":                         PlaneToTubeRow[float64],
		"strip_to_cylinder":                         StripToCylinder[float64],
		"parallel_cylinders_unequal":                ParallelCylindersUnequal[float64],
	}
	check(t, len(ports) == 45, len(ports))
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	for _, module := range []string{"cylinder_enclosure", "disk_pairs", "element_views", "offset_rectangles", "rectangle_pairs", "relations", "sphere_views", "strips_2d", "tubes_2d"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			check(t, !names[name], name)
			names[name] = true
			port, ok := ports[name]
			check(t, ok && port != nil, "missing Go port: "+name)
		}
	}
	for name := range ports {
		check(t, names[name], "no Rust function: "+name)
	}
}
