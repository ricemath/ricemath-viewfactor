package viewfactor_test

import (
	"testing"

	viewfactor "ricemath.com/viewfactor"
)

// sig compiles only when got has exactly the type of want.
func sig[F any](_, _ F) {}

type (
	f1 = func(float64) (float64, error)
	f2 = func(float64, float64) (float64, error)
	f3 = func(float64, float64, float64) (float64, error)
	f4 = func(float64, float64, float64, float64) (float64, error)
	f5 = func(float64, float64, float64, float64, float64) (float64, error)
)

// TestPlainSignatures fixes at compile time the signature of each plain function.
// The signatures are those of the commit before the uncertainty work.
func TestPlainSignatures(_ *testing.T) {
	plainSignaturesA()
	plainSignaturesB()
}

var (
	v1 f1
	v2 f2
	v3 f3
	v4 f4
	v5 f5
)

func plainSignaturesA() {
	sig(v1, viewfactor.ConeLateralToBase[float64])
	sig(v1, viewfactor.ConeLateralToLateral[float64])
	sig(v3, viewfactor.FrustumEndToLateral[float64])
	sig(v3, viewfactor.FrustumLateralToEnd[float64])
	sig(v3, viewfactor.FrustumLateralToLateral[float64])
	sig(v2, viewfactor.CylinderEndToEnd[float64])
	sig(v2, viewfactor.CylinderEndToSide[float64])
	sig(v2, viewfactor.CylinderSideToEnd[float64])
	sig(v2, viewfactor.CylinderSideToSelf[float64])
	sig(v3, viewfactor.CoaxialCylindersOuterToInner[float64])
	sig(v3, viewfactor.CoaxialCylindersInnerToOuter[float64])
	sig(v3, viewfactor.CoaxialCylindersOuterToSelf[float64])
	sig(v3, viewfactor.CoaxialCylindersOuterToEnd[float64])
	sig(v3, viewfactor.CoaxialDisks[float64])
	sig(v4, viewfactor.DiskToCoaxialAnnulus[float64])
	sig(v4, viewfactor.AnnulusToCoaxialDisk[float64])
	sig(v5, viewfactor.AnnulusToCoaxialAnnulus[float64])
	sig(v3, viewfactor.ElementToParallelRectangle[float64])
	sig(v3, viewfactor.ElementToPerpendicularRectangle[float64])
	sig(v2, viewfactor.ElementToCoaxialDisk[float64])
	sig(v2, viewfactor.ElementToSphere[float64])
	sig(v5, viewfactor.ElementToParallelRectangleOffset[float64])
	sig(v5, viewfactor.ElementToPerpendicularRectangleOffset[float64])
	sig(v3, viewfactor.ElementToParallelDiskOffset[float64])
	sig(v4, viewfactor.ElementToParallelAnnulusOffset[float64])
	sig((func(viewfactor.Rect[float64], viewfactor.Rect[float64], float64) (float64, error))(nil),
		viewfactor.ParallelRectanglesOffset[float64])
	sig((func(viewfactor.Rect[float64], viewfactor.Rect[float64]) (float64, error))(nil),
		viewfactor.PerpendicularRectanglesOffset[float64])
}

func plainSignaturesB() {
	sig(v3, viewfactor.ParallelRectangles[float64])
	sig(v3, viewfactor.PerpendicularRectangles[float64])
	sig(v3, viewfactor.Reciprocity[float64])
	sig((func([]float64) (float64, error))(nil), viewfactor.SummationRemainder[float64])
	sig(v5, viewfactor.TwoSurfaceExchange[float64])
	sig(v5, viewfactor.ReradiatingExchange[float64])
	sig((func(float64, float64, float64, uint32) (float64, error))(nil), viewfactor.ShieldedPlatesExchange[float64])
	sig((func(int, []float64, []float64, []float64, []float64, []float64, []float64) error)(nil),
		viewfactor.GrayEnclosureHeatFlows[float64])
	sig(v2, viewfactor.SphereToCoaxialDisk[float64])
	sig(v3, viewfactor.SphereToRectangleCorner[float64])
	sig(v2, viewfactor.ConcentricSpheres[float64])
	sig(v5, viewfactor.SphereToParallelRectangleOffset[float64])
	sig(v3, viewfactor.SphereToCoaxialAnnulus[float64])
	sig((func([3]float64, [3]float64, [3]float64) (float64, error))(nil), viewfactor.SphereToTriangle[float64])
	sig(v3, viewfactor.CrossedStrings[float64])
	sig(v2, viewfactor.ParallelStrips[float64])
	sig(v3, viewfactor.StripsCommonEdge[float64])
	sig(v4, viewfactor.ParallelStripsOffset[float64])
	sig(v2, viewfactor.ParallelCylinders[float64])
	sig(v2, viewfactor.ConcentricCylinders[float64])
	sig(v2, viewfactor.PlaneToTubeRow[float64])
	sig(v4, viewfactor.StripToCylinder[float64])
	sig(v3, viewfactor.ParallelCylindersUnequal[float64])
}
