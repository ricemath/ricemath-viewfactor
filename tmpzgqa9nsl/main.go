package main

import (
	"errors"
	"fmt"

	viewfactor "github.com/ricemath/ricemath-viewfactor-rust/go"
)

var _ = errors.New

func ex0() {
	f, err := viewfactor.CylinderEndToEnd(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CylinderEndToEnd[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex1() {
	f, err := viewfactor.CylinderEndToSide(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CylinderEndToSide[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex2() {
	f, err := viewfactor.CylinderSideToEnd(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CylinderSideToEnd[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex3() {
	f, err := viewfactor.CylinderSideToSelf(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CylinderSideToSelf[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex4() {
	f, err := viewfactor.CoaxialCylindersOuterToInner(1, 2, 3)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CoaxialCylindersOuterToInner[float32](1, 2, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex5() {
	f, err := viewfactor.CoaxialCylindersInnerToOuter(1, 2, 3)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CoaxialCylindersInnerToOuter[float32](1, 2, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex6() {
	f, err := viewfactor.CoaxialCylindersOuterToSelf(1, 2, 3)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CoaxialCylindersOuterToSelf[float32](1, 2, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex7() {
	f, err := viewfactor.CoaxialCylindersOuterToEnd(1, 2, 3)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CoaxialCylindersOuterToEnd[float32](1, 2, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex8() {
	f, err := viewfactor.CoaxialDisks(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CoaxialDisks[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex9() {
	f, err := viewfactor.DiskToCoaxialAnnulus(1, 0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.DiskToCoaxialAnnulus[float32](1, 0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex10() {
	f, err := viewfactor.AnnulusToCoaxialDisk(0.5, 1, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.AnnulusToCoaxialDisk[float32](0.5, 1, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex11() {
	f, err := viewfactor.AnnulusToCoaxialAnnulus(0.5, 1, 0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.AnnulusToCoaxialAnnulus[float32](0.5, 1, 0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex12() {
	f, err := viewfactor.ElementToParallelRectangle(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToParallelRectangle[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex13() {
	f, err := viewfactor.ElementToPerpendicularRectangle(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToPerpendicularRectangle[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex14() {
	f, err := viewfactor.ElementToCoaxialDisk(1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToCoaxialDisk[float32](1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex15() {
	f, err := viewfactor.ElementToSphere(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToSphere[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex16() {
	f, err := viewfactor.ElementToParallelRectangleOffset(0, 1, 0, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToParallelRectangleOffset[float32](0, 1, 0, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex17() {
	f, err := viewfactor.ElementToPerpendicularRectangleOffset(1, 0, 1, 0.5, 1.5)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToPerpendicularRectangleOffset[float32](1, 0, 1, 0.5, 1.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex18() {
	f, err := viewfactor.ElementToParallelDiskOffset(1, 1, 0.5)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToParallelDiskOffset[float32](1, 1, 0.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex19() {
	f, err := viewfactor.ElementToParallelAnnulusOffset(0.5, 1, 1, 0.5)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ElementToParallelAnnulusOffset[float32](0.5, 1, 1, 0.5)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex20() {
	f, err := viewfactor.ParallelRectanglesOffset(viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float64]{X0: 1, X1: 2, Y0: 0, Y1: 1}, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelRectanglesOffset[float32](viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float32]{X0: 1, X1: 2, Y0: 0, Y1: 1}, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex21() {
	f, err := viewfactor.PerpendicularRectanglesOffset(viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float64]{X0: 0, X1: 1, Y0: 0, Y1: 1})
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.PerpendicularRectanglesOffset[float32](viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1}, viewfactor.Rect[float32]{X0: 0, X1: 1, Y0: 0, Y1: 1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex22() {
	f, err := viewfactor.ParallelRectangles(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelRectangles[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex23() {
	f, err := viewfactor.PerpendicularRectangles(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.PerpendicularRectangles[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex24() {
	f, err := viewfactor.Reciprocity(0.2, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.Reciprocity[float32](0.2, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex25() {
	f, err := viewfactor.SummationRemainder([]float64{0.2, 0.3})
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SummationRemainder[float32]([]float32{0.2, 0.3})
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex26() {
	f, err := viewfactor.TwoSurfaceExchange(0.8, 0.5, 1, 1, 0.2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.TwoSurfaceExchange[float32](0.8, 0.5, 1, 1, 0.2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex27() {
	f, err := viewfactor.ReradiatingExchange(0.8, 0.5, 1, 1, 0.2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ReradiatingExchange[float32](0.8, 0.5, 1, 1, 0.2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex28() {
	f, err := viewfactor.ShieldedPlatesExchange(0.8, 0.5, 0.1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ShieldedPlatesExchange[float32](0.8, 0.5, 0.1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex29() {
	f := []float64{0, 1, 1, 0}
	area := []float64{1, 1}
	emissivity := []float64{0.8, 0.8}
	eb := []float64{100, 50}
	work := make([]float64, 6)
	q := make([]float64, 2)
	if err := viewfactor.GrayEnclosureHeatFlows(2, f, area, emissivity, eb, work, q); err != nil {
		panic(err)
	}
	fmt.Printf("%.4f %.4f\n", q[0], q[1])
}

func ex30() {
	f, err := viewfactor.SphereToCoaxialDisk(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SphereToCoaxialDisk[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex31() {
	f, err := viewfactor.SphereToRectangleCorner(1, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SphereToRectangleCorner[float32](1, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex32() {
	f, err := viewfactor.ConcentricSpheres(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ConcentricSpheres[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex33() {
	f, err := viewfactor.SphereToParallelRectangleOffset(0, 1, 0, 1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SphereToParallelRectangleOffset[float32](0, 1, 0, 1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex34() {
	f, err := viewfactor.SphereToCoaxialAnnulus(0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SphereToCoaxialAnnulus[float32](0.5, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex35() {
	f, err := viewfactor.SphereToTriangle([3]float64{0, 0, 1}, [3]float64{1, 0, 1}, [3]float64{0, 1, 1})
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.SphereToTriangle[float32]([3]float32{0, 0, 1}, [3]float32{1, 0, 1}, [3]float32{0, 1, 1})
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex36() {
	f, err := viewfactor.CrossedStrings(2.8284, 2, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.CrossedStrings[float32](2.8284, 2, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex37() {
	f, err := viewfactor.ParallelStrips(1, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelStrips[float32](1, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex38() {
	f, err := viewfactor.StripsCommonEdge(1, 1, 1.5708)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.StripsCommonEdge[float32](1, 1, 1.5708)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex39() {
	f, err := viewfactor.ParallelStripsOffset(1, 1, 0.5, 1)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelStripsOffset[float32](1, 1, 0.5, 1)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex40() {
	f, err := viewfactor.ParallelCylinders(1, 3)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelCylinders[float32](1, 3)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex41() {
	f, err := viewfactor.ConcentricCylinders(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ConcentricCylinders[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex42() {
	f, err := viewfactor.PlaneToTubeRow(1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.PlaneToTubeRow[float32](1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex43() {
	f, err := viewfactor.StripToCylinder(1, 0, 1, 2)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.StripToCylinder[float32](1, 0, 1, 2)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func ex44() {
	f, err := viewfactor.ParallelCylindersUnequal(1, 2, 4)
	if err != nil {
		panic(err)
	}
	g, err := viewfactor.ParallelCylindersUnequal[float32](1, 2, 4)
	if err != nil {
		panic(err)
	}
	fmt.Printf("float64: %.6f\n", f)
	fmt.Printf("float32: %.6f\n", g)
}

func main() {
	fmt.Println("=== 0")
	ex0()
	fmt.Println("=== 1")
	ex1()
	fmt.Println("=== 2")
	ex2()
	fmt.Println("=== 3")
	ex3()
	fmt.Println("=== 4")
	ex4()
	fmt.Println("=== 5")
	ex5()
	fmt.Println("=== 6")
	ex6()
	fmt.Println("=== 7")
	ex7()
	fmt.Println("=== 8")
	ex8()
	fmt.Println("=== 9")
	ex9()
	fmt.Println("=== 10")
	ex10()
	fmt.Println("=== 11")
	ex11()
	fmt.Println("=== 12")
	ex12()
	fmt.Println("=== 13")
	ex13()
	fmt.Println("=== 14")
	ex14()
	fmt.Println("=== 15")
	ex15()
	fmt.Println("=== 16")
	ex16()
	fmt.Println("=== 17")
	ex17()
	fmt.Println("=== 18")
	ex18()
	fmt.Println("=== 19")
	ex19()
	fmt.Println("=== 20")
	ex20()
	fmt.Println("=== 21")
	ex21()
	fmt.Println("=== 22")
	ex22()
	fmt.Println("=== 23")
	ex23()
	fmt.Println("=== 24")
	ex24()
	fmt.Println("=== 25")
	ex25()
	fmt.Println("=== 26")
	ex26()
	fmt.Println("=== 27")
	ex27()
	fmt.Println("=== 28")
	ex28()
	fmt.Println("=== 29")
	ex29()
	fmt.Println("=== 30")
	ex30()
	fmt.Println("=== 31")
	ex31()
	fmt.Println("=== 32")
	ex32()
	fmt.Println("=== 33")
	ex33()
	fmt.Println("=== 34")
	ex34()
	fmt.Println("=== 35")
	ex35()
	fmt.Println("=== 36")
	ex36()
	fmt.Println("=== 37")
	ex37()
	fmt.Println("=== 38")
	ex38()
	fmt.Println("=== 39")
	ex39()
	fmt.Println("=== 40")
	ex40()
	fmt.Println("=== 41")
	ex41()
	fmt.Println("=== 42")
	ex42()
	fmt.Println("=== 43")
	ex43()
	fmt.Println("=== 44")
	ex44()
}
