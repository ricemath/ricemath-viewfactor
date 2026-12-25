package viewfactor

import (
	"io/fs"
	"math"
	"regexp"
	"strings"
	"testing"
)

// Given tube and strip geometries, when evaluated, then touching, distant and symmetric limits hold.
func TestParallelCylindersPlaneToTubeRowStripToCylinderLimits(t *testing.T) {
	want := 0.5 - 1/math.Pi
	rectangleClose(t, twoDValue(t, "parallel_cylinders", 1, 2), want, 4*epsilon[float64]()*want)
	rectangleClose(t, twoDValue(t, "plane_to_tube_row", 1, 1), 1, 2*epsilon[float64]())
	want = math.Pi / 2 * 1e-6
	rectangleClose(t, twoDValue(t, "plane_to_tube_row", 1, 1e6), want, 1e-6*want)
	for _, a := range [][3]float64{{1, 1, 2}, {0.5, 0.9, 1}, {0.2, 3, 4}, {1e-4, 1e-3, 1}} {
		f := twoDValue(t, "strip_to_cylinder", a[0], -a[1], a[1], a[2])
		g := twoDValue(t, "strip_to_cylinder", a[0], 0, a[1], a[2])
		rectangleClose(t, f, g, 1e-14*math.Abs(g))
	}
}

// Given unequal cylinders, when evaluated, then specialization, reciprocity, distance ordering and overflow errors hold.
func TestParallelCylindersUnequalEqualRadiiAndReciprocity(t *testing.T) {
	for _, a := range [][2]float64{{1, 2}, {1, 4}, {0.5, 3}, {2, 40}} {
		rectangleClose(t, twoDValue(t, "parallel_cylinders_unequal", a[0], a[0], a[1]), twoDValue(t, "parallel_cylinders", a[:]...), 1e-12)
	}
	for _, a := range [][3]float64{{1, 2, 3.5}, {0.3, 1.1, 2}, {1, 1e-3, 1.5}} {
		f := twoDValue(t, "parallel_cylinders_unequal", a[:]...)
		g := twoDValue(t, "parallel_cylinders_unequal", a[1], a[0], a[2])
		rectangleClose(t, a[0]*f, a[1]*g, 1e-12*math.Max(a[0], a[1]))
	}
	last := math.Inf(1)
	for _, d := range []float64{3, 3.5, 4, 10, 100} {
		f := twoDValue(t, "parallel_cylinders_unequal", 1, 2, d)
		check(t, f > 0 && f < last, f)
		last = f
	}
	_, e := ParallelCylindersUnequal(8e307, 8e307, 1.7e308)
	check(t, errorMatches(e, "NoValue"), e)
	_, e = ParallelCylindersUnequal(float32(1e38), float32(1e38), float32(2e38))
	check(t, errorMatches(e, "NoValue"), e)
}

// Given public Rust modules, when their top-level functions are read, then the Go map has exactly the same 47 names.
// pendingGo lists the Rust functions with no Go function yet. The Go row for uncertain numbers
// empties this list. A name in it must have no Go function and must still be in Rust.
var pendingGo = []string{
	"parallel_rectangles_offset_u",
	"parallel_rectangles_offset_propagate",
	"shielded_plates_exchange_u",
	"shielded_plates_exchange_propagate",
}

func pendingMap(t *testing.T, ports map[string]any) map[string]bool {
	t.Helper()
	pending := map[string]bool{}
	for _, name := range pendingGo {
		_, hasGo := ports[name]
		check(t, !hasGo, "pendingGo name has a Go function: "+name)
		pending[name] = false
	}
	return pending
}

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
		"perpendicular_rectangles_offset_u":         PerpendicularRectanglesOffsetU[float64],
		"perpendicular_rectangles_offset_propagate": PerpendicularRectanglesOffsetPropagate[float64],
	}
	check(t, len(ports) == 47, len(ports))
	pending := pendingMap(t, ports)
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	for _, module := range []string{"cylinder_enclosure", "disk_pairs", "element_views", "offset_rectangles", "rectangle_pairs", "relations", "sphere_views", "strips_2d", "tubes_2d"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			name := match[1]
			if _, listed := pending[name]; listed {
				pending[name] = true
				continue
			}
			port, ok := ports[name]
			check(t, ok && port != nil, "missing or duplicate Go port: "+name)
			delete(ports, name)
		}
	}
	check(t, len(ports) == 0, ports)
	for name, seen := range pending {
		check(t, seen, "pendingGo name is no longer in Rust: "+name)
	}
}
