//go:build cgo

package viewfactorcgo

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"sync"
	"testing"

	viewfactor "github.com/ricemath/ricemath-viewfactor-rust/go"
	"github.com/ricemath/ricemath-viewfactor-rust/go/internal/fixture"
)

type vf = viewfactor.Rect[float64]

// entry holds, for one fixture function, the pure Go and the cgo function of each float type.
type entry struct {
	name                     string
	go64, cgo64, go32, cgo32 any
}

func rects[T viewfactor.Float](f func(a, b viewfactor.Rect[T], z T) (T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) {
		return f(viewfactor.Rect[T]{X0: a[0], X1: a[1], Y0: a[2], Y1: a[3]}, viewfactor.Rect[T]{X0: a[4], X1: a[5], Y0: a[6], Y1: a[7]}, a[8])
	}
}

func entries() []entry {
	return []entry{
		{"reciprocity", viewfactor.Reciprocity[float64], Reciprocity, viewfactor.Reciprocity[float32], ReciprocityF32},
		{"parallel_rectangles", viewfactor.ParallelRectangles[float64], ParallelRectangles, viewfactor.ParallelRectangles[float32], ParallelRectanglesF32},
		{"perpendicular_rectangles", viewfactor.PerpendicularRectangles[float64], PerpendicularRectangles, viewfactor.PerpendicularRectangles[float32], PerpendicularRectanglesF32},
		{"coaxial_disks", viewfactor.CoaxialDisks[float64], CoaxialDisks, viewfactor.CoaxialDisks[float32], CoaxialDisksF32},
		{"disk_to_coaxial_annulus", viewfactor.DiskToCoaxialAnnulus[float64], DiskToCoaxialAnnulus, viewfactor.DiskToCoaxialAnnulus[float32], DiskToCoaxialAnnulusF32},
		{"cylinder_end_to_end", viewfactor.CylinderEndToEnd[float64], CylinderEndToEnd, viewfactor.CylinderEndToEnd[float32], CylinderEndToEndF32},
		{"cylinder_end_to_side", viewfactor.CylinderEndToSide[float64], CylinderEndToSide, viewfactor.CylinderEndToSide[float32], CylinderEndToSideF32},
		{"cylinder_side_to_end", viewfactor.CylinderSideToEnd[float64], CylinderSideToEnd, viewfactor.CylinderSideToEnd[float32], CylinderSideToEndF32},
		{"cylinder_side_to_self", viewfactor.CylinderSideToSelf[float64], CylinderSideToSelf, viewfactor.CylinderSideToSelf[float32], CylinderSideToSelfF32},
		{"sphere_to_coaxial_disk", viewfactor.SphereToCoaxialDisk[float64], SphereToCoaxialDisk, viewfactor.SphereToCoaxialDisk[float32], SphereToCoaxialDiskF32},
		{"sphere_to_rectangle_corner", viewfactor.SphereToRectangleCorner[float64], SphereToRectangleCorner, viewfactor.SphereToRectangleCorner[float32], SphereToRectangleCornerF32},
		{"concentric_spheres", viewfactor.ConcentricSpheres[float64], ConcentricSpheres, viewfactor.ConcentricSpheres[float32], ConcentricSpheresF32},
		{"crossed_strings", viewfactor.CrossedStrings[float64], CrossedStrings, viewfactor.CrossedStrings[float32], CrossedStringsF32},
		{"parallel_strips", viewfactor.ParallelStrips[float64], ParallelStrips, viewfactor.ParallelStrips[float32], ParallelStripsF32},
		{"strips_common_edge", viewfactor.StripsCommonEdge[float64], StripsCommonEdge, viewfactor.StripsCommonEdge[float32], StripsCommonEdgeF32},
		{"parallel_strips_offset", viewfactor.ParallelStripsOffset[float64], ParallelStripsOffset, viewfactor.ParallelStripsOffset[float32], ParallelStripsOffsetF32},
		{"parallel_cylinders", viewfactor.ParallelCylinders[float64], ParallelCylinders, viewfactor.ParallelCylinders[float32], ParallelCylindersF32},
		{"concentric_cylinders", viewfactor.ConcentricCylinders[float64], ConcentricCylinders, viewfactor.ConcentricCylinders[float32], ConcentricCylindersF32},
		{"plane_to_tube_row", viewfactor.PlaneToTubeRow[float64], PlaneToTubeRow, viewfactor.PlaneToTubeRow[float32], PlaneToTubeRowF32},
		{"strip_to_cylinder", viewfactor.StripToCylinder[float64], StripToCylinder, viewfactor.StripToCylinder[float32], StripToCylinderF32},
		{"element_to_parallel_rectangle", viewfactor.ElementToParallelRectangle[float64], ElementToParallelRectangle, viewfactor.ElementToParallelRectangle[float32], ElementToParallelRectangleF32},
		{"element_to_perpendicular_rectangle", viewfactor.ElementToPerpendicularRectangle[float64], ElementToPerpendicularRectangle, viewfactor.ElementToPerpendicularRectangle[float32], ElementToPerpendicularRectangleF32},
		{"element_to_coaxial_disk", viewfactor.ElementToCoaxialDisk[float64], ElementToCoaxialDisk, viewfactor.ElementToCoaxialDisk[float32], ElementToCoaxialDiskF32},
		{"element_to_sphere", viewfactor.ElementToSphere[float64], ElementToSphere, viewfactor.ElementToSphere[float32], ElementToSphereF32},
		{"parallel_rectangles_offset", rects(viewfactor.ParallelRectanglesOffset[float64]), rects(ParallelRectanglesOffset), rects(viewfactor.ParallelRectanglesOffset[float32]), rects(ParallelRectanglesOffsetF32)},
		{"summation_remainder", idf(viewfactor.SummationRemainder[float64]), idf(SummationRemainder), idf(viewfactor.SummationRemainder[float32]), idf(SummationRemainderF32)},
	}
}

// adapt turns a scalar function of any arity into a function of a slice, with reflection.
func idf[T viewfactor.Float](f func([]T) (T, error)) func([]T) (T, error) { return f }

func adapt[T viewfactor.Float](f any) func([]T) (T, error) {
	if g, ok := f.(func([]T) (T, error)); ok {
		return g
	}
	fv := reflect.ValueOf(f)
	return func(a []T) (T, error) {
		in := make([]reflect.Value, len(a))
		for i, x := range a {
			in[i] = reflect.ValueOf(x)
		}
		res := fv.Call(in)
		err, _ := res[1].Interface().(error)
		return T(res[0].Float()), err
	}
}

// class names the outcome kind of a call, with the input name for an invalid input.
func class(err error) string {
	var invalid *viewfactor.InvalidInputError
	switch {
	case err == nil:
		return "value"
	case errors.As(err, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.Is(err, viewfactor.ErrNoValue):
		return "NoValue"
	}
	return "other:" + err.Error()
}

func rowArgs[T viewfactor.Float](tb testing.TB, table *fixture.Table, row []string) []T {
	var a []T
	for _, c := range []string{"a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9"} {
		if v, ok, err := fixture.Float(row[table.Col(c)]); err != nil {
			tb.Fatal(err)
		} else if ok {
			a = append(a, T(v))
		}
	}
	return a
}

func number(tb testing.TB, s string) float64 {
	v, _, err := fixture.Float(s)
	if err != nil {
		tb.Fatal(err)
	}
	return v
}func agree[T viewfactor.Float](t *testing.T, path string, eps float64, e entry, goF, cgoF func([]T) (T, error)) (rows, same int) {
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	col := func(row []string, c string) string { return row[table.Col(c)] }
	for _, row := range table.Rows {
		if col(row, "function") != e.name {
			continue
		}
		rows++
		a := rowArgs[T](t, table, row)
		yg, eg := goF(a)
		yc, ec := cgoF(a)
		at := fmt.Sprintf("%s %v", e.name, a)
		if class(eg) != class(ec) {
			t.Errorf("%s: pure Go gives %v, cgo gives %v", at, eg, ec)
			continue
		}
		if ec != nil {
			continue
		}
		o, bound := number(t, col(row, "o")), number(t, col(row, "k"))*eps*number(t, col(row, "scale"))
		if math.Abs(float64(yg)-o) > bound || math.Abs(float64(yc)-o) > bound || math.Abs(float64(yg)-float64(yc)) > 2*bound {
			t.Errorf("%s: pure Go %g, cgo %g, oracle %g, bound %g", at, yg, yc, o, bound)
		}
		if math.Float64bits(float64(yg)) == math.Float64bits(float64(yc)) {
			same++
		}
	}
	return rows, same
}

func TestCgoAgreesWithPureGoOnEveryFixtureRow(t *testing.T) {
	total, equal := 0, 0
	for _, e := range entries() {
		r, s := agree(t, "../../tests/fixtures/values.tsv", 0x1p-52, e, adapt[float64](e.go64), adapt[float64](e.cgo64))
		r32, s32 := agree(t, "../../tests/fixtures/values_f32.tsv", 0x1p-23, e, adapt[float32](e.go32), adapt[float32](e.cgo32))
		if r == 0 || r32 == 0 {
			t.Errorf("%s: no fixture rows (%d f64, %d f32)", e.name, r, r32)
		}
		total, equal = total+r+r32, equal+s+s32
	}
	t.Logf("rows %d, rows with equal bits %d", total, equal)
}

func TestCgoInvalidInputNamesTheInputOfPackageViewfactor(t *testing.T) {
	bad := vf{X0: 1, X1: 0, Y0: 0, Y1: 1}
	_, e1 := CylinderEndToEnd(-1, 1)
	_, e2 := CylinderEndToEnd(1, math.NaN())
	_, e3 := ConcentricSpheres(2, 1)
	_, e4 := ParallelRectanglesOffset(vf{X0: 0, X1: 1, Y0: 0, Y1: 1}, bad, 1)
	for i, c := range []struct {
		err  error
		want string
	}{{e1, "r"}, {e2, "h"}, {e3, "r_outer"}, {e4, "r2"}} {
		if got := class(c.err); got != "InvalidInput:"+c.want {
			t.Errorf("case %d: got %v, want input %s", i, c.err, c.want)
		}
	}
}

func TestCgoConcurrentCallsKeepTheirOwnResult(t *testing.T) {
	var wg sync.WaitGroup
	fail := make(chan string, 8)
	for w := 0; w < 8; w++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			r, h := float64(w+1), float64(2*w+1)
			want, _ := viewfactor.CylinderEndToEnd(r, h)
			for i := 0; i < 300; i++ {
				got, err := CylinderEndToEnd([]float64{r, -r, r, r}[w%4], []float64{h, h, -h, h}[w%4])
				if class(err) != []string{"value", "InvalidInput:r", "InvalidInput:h", "value"}[w%4] || (err == nil && math.Abs(got-want) > 1e-12) {
					fail <- fmt.Sprintf("worker %d: %g %v", w, got, err)
					return
				}
			}
		}()
	}
	wg.Wait()
	close(fail)
	for msg := range fail {
		t.Error(msg)
	}
}

// firstGood returns the arguments of the first row of a function that gives a value.
func firstGood(b *testing.B, name string) []float64 {
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, row := range table.Rows {
		if row[table.Col("function")] == name && row[table.Col("error")] == "-" {
			return rowArgs[float64](b, table, row)
		}
	}
	b.Fatalf("no good row for %s", name)
	return nil
}

func bench(b *testing.B, name string, f func(a []float64) (float64, error)) {
	a := firstGood(b, name)
	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		if _, err := f(a); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkCylinderEndToEndGo(b *testing.B) {
	bench(b, "cylinder_end_to_end", func(a []float64) (float64, error) { return viewfactor.CylinderEndToEnd(a[0], a[1]) })
}
func BenchmarkCylinderEndToEndCgo(b *testing.B) {
	bench(b, "cylinder_end_to_end", func(a []float64) (float64, error) { return CylinderEndToEnd(a[0], a[1]) })
}
func BenchmarkCrossedStringsGo(b *testing.B) {
	bench(b, "crossed_strings", func(a []float64) (float64, error) { return viewfactor.CrossedStrings(a[0], a[1], a[2]) })
}
func BenchmarkCrossedStringsCgo(b *testing.B) {
	bench(b, "crossed_strings", func(a []float64) (float64, error) { return CrossedStrings(a[0], a[1], a[2]) })
}
