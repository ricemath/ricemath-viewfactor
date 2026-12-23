package viewfactor

import (
	"bytes"
	"math"
	"os"
	"sort"
	"strconv"
	"strings"
	"testing"
)

// entry holds the three forms of one function, on float64 slices.
type entry struct {
	plain func(x []float64) (float64, error)
	prop  func(x, u []float64, c [][]float64) (Result[float64], error)
	u     func(m []Measured[float64]) (Result[float64], error)
}

type (
	propFn = func(x, u []float64, c [][]float64) (Result[float64], error)
	res    = Result[float64]
	meas   = Measured[float64]
)

func e1(p func(a float64) (float64, error), pr propFn, f func(a meas) (res, error)) entry {
	return entry{
		func(x []float64) (float64, error) { return p(x[0]) }, pr,
		func(m []meas) (res, error) { return f(m[0]) },
	}
}

func e2(p func(a, b float64) (float64, error), pr propFn, f func(a, b meas) (res, error)) entry {
	return entry{
		func(x []float64) (float64, error) { return p(x[0], x[1]) }, pr,
		func(m []meas) (res, error) { return f(m[0], m[1]) },
	}
}

func e3(p func(a, b, c float64) (float64, error), pr propFn, f func(a, b, c meas) (res, error)) entry {
	return entry{
		func(x []float64) (float64, error) { return p(x[0], x[1], x[2]) }, pr,
		func(m []meas) (res, error) { return f(m[0], m[1], m[2]) },
	}
}

func e4(p func(a, b, c, d float64) (float64, error), pr propFn, f func(a, b, c, d meas) (res, error)) entry {
	return entry{
		func(x []float64) (float64, error) { return p(x[0], x[1], x[2], x[3]) }, pr,
		func(m []meas) (res, error) { return f(m[0], m[1], m[2], m[3]) },
	}
}

// uncertainEntries maps the names of the reference table to the Go forms.
var uncertainEntries = map[string]entry{
	"cone_lateral_to_base":       e1(ConeLateralToBase[float64], ConeLateralToBasePropagate[float64], ConeLateralToBaseU[float64]),
	"cone_lateral_to_lateral":    e1(ConeLateralToLateral[float64], ConeLateralToLateralPropagate[float64], ConeLateralToLateralU[float64]),
	"frustum_end_to_lateral":     e3(FrustumEndToLateral[float64], FrustumEndToLateralPropagate[float64], FrustumEndToLateralU[float64]),
	"frustum_lateral_to_end":     e3(FrustumLateralToEnd[float64], FrustumLateralToEndPropagate[float64], FrustumLateralToEndU[float64]),
	"frustum_lateral_to_lateral": e3(FrustumLateralToLateral[float64], FrustumLateralToLateralPropagate[float64], FrustumLateralToLateralU[float64]),
	"coaxial_disks":              e3(CoaxialDisks[float64], CoaxialDisksPropagate[float64], CoaxialDisksU[float64]),
	"parallel_rectangles":        e3(ParallelRectangles[float64], ParallelRectanglesPropagate[float64], ParallelRectanglesU[float64]),
	"perpendicular_rectangles":   e3(PerpendicularRectangles[float64], PerpendicularRectanglesPropagate[float64], PerpendicularRectanglesU[float64]),
	"crossed_strings":            e3(CrossedStrings[float64], CrossedStringsPropagate[float64], CrossedStringsU[float64]),
	"parallel_strips":            e2(ParallelStrips[float64], ParallelStripsPropagate[float64], ParallelStripsU[float64]),
	"strips_common_edge":         e3(StripsCommonEdge[float64], StripsCommonEdgePropagate[float64], StripsCommonEdgeU[float64]),
	"parallel_strips_offset":     e4(ParallelStripsOffset[float64], ParallelStripsOffsetPropagate[float64], ParallelStripsOffsetU[float64]),
	"parallel_cylinders":         e2(ParallelCylinders[float64], ParallelCylindersPropagate[float64], ParallelCylindersU[float64]),
	"concentric_cylinders":       e2(ConcentricCylinders[float64], ConcentricCylindersPropagate[float64], ConcentricCylindersU[float64]),
	"plane_to_tube_row":          e2(PlaneToTubeRow[float64], PlaneToTubeRowPropagate[float64], PlaneToTubeRowU[float64]),
	"strip_to_cylinder":          e4(StripToCylinder[float64], StripToCylinderPropagate[float64], StripToCylinderU[float64]),
	"parallel_cylinders_unequal": e3(ParallelCylindersUnequal[float64], ParallelCylindersUnequalPropagate[float64], ParallelCylindersUnequalU[float64]),
	"cylinder_end_to_end":        e2(CylinderEndToEnd[float64], CylinderEndToEndPropagate[float64], CylinderEndToEndU[float64]),
	"cylinder_end_to_side":       e2(CylinderEndToSide[float64], CylinderEndToSidePropagate[float64], CylinderEndToSideU[float64]),
	"cylinder_side_to_end":       e2(CylinderSideToEnd[float64], CylinderSideToEndPropagate[float64], CylinderSideToEndU[float64]),
	"cylinder_side_to_self":      e2(CylinderSideToSelf[float64], CylinderSideToSelfPropagate[float64], CylinderSideToSelfU[float64]),
	"element_to_parallel_rectangle": e3(ElementToParallelRectangle[float64], ElementToParallelRectanglePropagate[float64],
		ElementToParallelRectangleU[float64]),
	"element_to_perpendicular_rectangle": e3(ElementToPerpendicularRectangle[float64], ElementToPerpendicularRectanglePropagate[float64],
		ElementToPerpendicularRectangleU[float64]),
	"element_to_coaxial_disk": e2(ElementToCoaxialDisk[float64], ElementToCoaxialDiskPropagate[float64], ElementToCoaxialDiskU[float64]),
	"element_to_sphere":       e2(ElementToSphere[float64], ElementToSpherePropagate[float64], ElementToSphereU[float64]),
	"sphere_to_coaxial_disk":  e2(SphereToCoaxialDisk[float64], SphereToCoaxialDiskPropagate[float64], SphereToCoaxialDiskU[float64]),
	"sphere_to_rectangle_corner": e3(SphereToRectangleCorner[float64], SphereToRectangleCornerPropagate[float64],
		SphereToRectangleCornerU[float64]),
	"concentric_spheres": e2(ConcentricSpheres[float64], ConcentricSpheresPropagate[float64], ConcentricSpheresU[float64]),
	"sphere_to_parallel_rectangle_offset": {
		plain: func(x []float64) (float64, error) {
			return SphereToParallelRectangleOffset(x[0], x[1], x[2], x[3], x[4])
		},
		prop: SphereToParallelRectangleOffsetPropagate[float64],
		u: func(m []meas) (res, error) {
			return SphereToParallelRectangleOffsetU(m[0], m[1], m[2], m[3], m[4])
		},
	},
	"parallel_rectangles_offset": {
		plain: parallelRectanglesOffsetPlain[float64],
		prop:  ParallelRectanglesOffsetPropagate[float64],
		u: func(m []meas) (res, error) {
			return ParallelRectanglesOffsetU(MeasuredRect[float64]{m[0], m[1], m[2], m[3]}, MeasuredRect[float64]{m[4], m[5], m[6], m[7]}, m[8])
		},
	},
}

type refRow struct {
	name    string
	x, u, g []float64
	std     float64
}

func floats(t *testing.T, s string) []float64 {
	parts := strings.Split(s, ",")
	o := make([]float64, 0, len(parts))
	for _, f := range parts {
		v, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		o = append(o, v)
	}
	return o
}

// referenceTable reads the copy in testdata (TestReferenceCopyEqual checks the copy).
func referenceTable(t *testing.T) []refRow {
	raw, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows []refRow
	for _, line := range strings.Split(string(raw), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		std, err := strconv.ParseFloat(f[4], 64)
		if err != nil {
			t.Fatal(err)
		}
		rows = append(rows, refRow{f[0], floats(t, f[1]), floats(t, f[2]), floats(t, f[3]), std})
	}
	return rows
}

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-9*math.Abs(b)+1e-14 }

func TestUncertainReferenceSmooth(t *testing.T) {
	missing := map[string]bool{}
	checked := 0
	for _, r := range referenceTable(t) {
		e, ok := uncertainEntries[r.name]
		if !ok {
			missing[r.name] = true
			continue
		}
		got, err := e.prop(r.x, r.u, nil)
		if err != nil {
			t.Fatalf("%s %v: %v", r.name, r.x, err)
		}
		for i, g := range r.g {
			if !near(got.Gradient[i], g) {
				t.Errorf("%s %v: gradient[%d] %v reference %v", r.name, r.x, i, got.Gradient[i], g)
			}
		}
		if !near(got.StdDev, r.std) {
			t.Errorf("%s %v: std_dev %v reference %v", r.name, r.x, got.StdDev, r.std)
		}
		checked++
	}
	names := make([]string, 0, len(missing))
	for n := range missing {
		names = append(names, n)
	}
	sort.Strings(names)
	t.Logf("rows checked: %d; functions of the table with no Go form yet (task 2 of 3 removes this allowance): %s",
		checked, strings.Join(names, " "))
	if checked == 0 {
		t.Fatal("no row replayed")
	}
}

func TestReferenceCopyEqual(t *testing.T) {
	orig, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("no original table: the replay test reads the copy")
	}
	cp, err := os.ReadFile("testdata/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	if !bytes.Equal(orig, cp) {
		t.Fatal("go/testdata/uncertain_reference.tsv differs from tests/data/uncertain_reference.tsv")
	}
}
