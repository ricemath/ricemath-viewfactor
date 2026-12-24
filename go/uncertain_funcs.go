package viewfactor

import "math"

// U forms take one Measured for each input, in the order of the plain function.
// Propagate forms take slices of values and of standard deviations, in the same
// order, and a correlation matrix (nil is the identity). The Value of a result has
// the bits of the plain result. A Warning "near_limit: name" says that the nominal
// value of the input, plus or minus 2 standard deviations, leaves its range.

func in1[T Float](f func(a T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0]) }
}

func in2[T Float](f func(a, b T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0], x[1]) }
}

func in3[T Float](f func(a, b, c T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0], x[1], x[2]) }
}

func in4[T Float](f func(a, b, c, d T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0], x[1], x[2], x[3]) }
}

func halfAngleLimits([]float64) [][2]float64 { return [][2]float64{{0, math.Pi / 2}} }

// diskDual is the coaxial disk factor with derivatives.
func diskDual(r1, r2, h dual) dual {
	n := dualSpace(len(r1.g))
	one := n.c(1)
	x1, x2 := r1.quo(h), r2.quo(h)
	dm, sp := x1.sub(x2), x1.add(x2)
	root := one.add(dm.mul(dm)).sqrt().mul(one.add(sp.mul(sp)).sqrt())
	return n.c(2).mul(x2).mul(x2).quo(one.add(x1.mul(x1)).add(x2.mul(x2)).add(root))
}

// frustumDual gives (end-to-lateral factor, (rEnd+rOther)*slant) with derivatives.
func frustumDual(rEnd, rOther, h dual) (endToLateral, areaSum dual) {
	n := dualSpace(len(h.g))
	dr := rEnd.sub(rOther)
	slant := h.mul(h).add(dr.mul(dr)).sqrt()
	return n.c(1).sub(diskDual(rEnd, rOther, h)), rEnd.add(rOther).mul(slant)
}

func frustumArgs(x []float64) (rEnd, rOther, h dual) {
	n := dualSpace(3)
	return n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2)
}

var (
	kConeBase = kernel{[]string{"half_angle"}, func(x []float64) []float64 {
		return dualSpace(1).x(x[0], 0).sin().g
	}, halfAngleLimits}
	kConeLateral = kernel{[]string{"half_angle"}, func(x []float64) []float64 {
		return dualSpace(1).c(1).sub(dualSpace(1).x(x[0], 0).sin()).g
	}, halfAngleLimits}
	kFrustumEndToLateral = kernel{[]string{"r_end", "r_other", "h"}, func(x []float64) []float64 {
		a, b, h := frustumArgs(x)
		e, _ := frustumDual(a, b, h)
		return e.g
	}, positiveLimits(3)}
	kFrustumLateralToEnd = kernel{[]string{"r_end", "r_other", "h"}, func(x []float64) []float64 {
		a, b, h := frustumArgs(x)
		e, lateral := frustumDual(a, b, h)
		return a.mul(a).mul(e).quo(lateral).g
	}, positiveLimits(3)}
	kFrustumLateralToLateral = kernel{[]string{"r1", "r2", "h"}, func(x []float64) []float64 {
		r1, r2, h := frustumArgs(x)
		e1, lateral := frustumDual(r1, r2, h)
		e2, _ := frustumDual(r2, r1, h)
		return dualSpace(3).c(1).sub(r1.mul(r1).mul(e1).add(r2.mul(r2).mul(e2)).quo(lateral)).g
	}, positiveLimits(3)}
	kCoaxialDisks = kernel{[]string{"r1", "r2", "h"}, func(x []float64) []float64 {
		a, b, h := frustumArgs(x)
		return diskDual(a, b, h).g
	}, positiveLimits(3)}
)

// ConeLateralToBaseU is ConeLateralToBase with an uncertain half angle (radians).
func ConeLateralToBaseU[T Float](halfAngle Measured[T]) (Result[T], error) {
	return uncertainU(kConeBase, in1(ConeLateralToBase[T]), halfAngle)
}

// ConeLateralToBasePropagate is the slice form of ConeLateralToBaseU.
func ConeLateralToBasePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kConeBase, in1(ConeLateralToBase[T]), x, u, corr)
}

// ConeLateralToLateralU is ConeLateralToLateral with an uncertain half angle (radians).
func ConeLateralToLateralU[T Float](halfAngle Measured[T]) (Result[T], error) {
	return uncertainU(kConeLateral, in1(ConeLateralToLateral[T]), halfAngle)
}

// ConeLateralToLateralPropagate is the slice form of ConeLateralToLateralU.
func ConeLateralToLateralPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kConeLateral, in1(ConeLateralToLateral[T]), x, u, corr)
}

// FrustumEndToLateralU is FrustumEndToLateral with uncertain inputs.
func FrustumEndToLateralU[T Float](rEnd, rOther, h Measured[T]) (Result[T], error) {
	return uncertainU(kFrustumEndToLateral, in3(FrustumEndToLateral[T]), rEnd, rOther, h)
}

// FrustumEndToLateralPropagate is the slice form of FrustumEndToLateralU.
func FrustumEndToLateralPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kFrustumEndToLateral, in3(FrustumEndToLateral[T]), x, u, corr)
}

// FrustumLateralToEndU is FrustumLateralToEnd with uncertain inputs.
func FrustumLateralToEndU[T Float](rEnd, rOther, h Measured[T]) (Result[T], error) {
	return uncertainU(kFrustumLateralToEnd, in3(FrustumLateralToEnd[T]), rEnd, rOther, h)
}

// FrustumLateralToEndPropagate is the slice form of FrustumLateralToEndU.
func FrustumLateralToEndPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kFrustumLateralToEnd, in3(FrustumLateralToEnd[T]), x, u, corr)
}

// FrustumLateralToLateralU is FrustumLateralToLateral with uncertain inputs.
func FrustumLateralToLateralU[T Float](r1, r2, h Measured[T]) (Result[T], error) {
	return uncertainU(kFrustumLateralToLateral, in3(FrustumLateralToLateral[T]), r1, r2, h)
}

// FrustumLateralToLateralPropagate is the slice form of FrustumLateralToLateralU.
func FrustumLateralToLateralPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kFrustumLateralToLateral, in3(FrustumLateralToLateral[T]), x, u, corr)
}

// CoaxialDisksU is CoaxialDisks with uncertain inputs.
func CoaxialDisksU[T Float](r1, r2, h Measured[T]) (Result[T], error) {
	return uncertainU(kCoaxialDisks, in3(CoaxialDisks[T]), r1, r2, h)
}

// CoaxialDisksPropagate is the slice form of CoaxialDisksU.
func CoaxialDisksPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCoaxialDisks, in3(CoaxialDisks[T]), x, u, corr)
}

var (
	kParallelRectangles = kernel{[]string{"a", "b", "c"}, func(x []float64) []float64 {
		n := dualSpace(3)
		one := n.c(1)
		a, b, c := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2)
		px, py := a.quo(c), b.quo(c)
		p, q := px.mul(px), py.mul(py)
		sx, sy := one.add(p).sqrt(), one.add(q).sqrt()
		lg := n.c(0.5).mul(one.add(p).mul(one.add(q)).quo(one.add(p).add(q)).ln())
		t2 := px.mul(sy.mul(px.quo(sy).atan()).sub(px.atan()))
		t3 := py.mul(sx.mul(py.quo(sx).atan()).sub(py.atan()))
		return lg.add(t2).add(t3).quo(px.mul(py)).mul(n.c(2 / math.Pi)).g
	}, positiveLimits(3)}
	kPerpendicularRectangles = kernel{[]string{"w", "h", "l"}, func(x []float64) []float64 {
		n := dualSpace(3)
		one := n.c(1)
		w, h, l := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2)
		px, py := w.quo(l), h.quo(l)
		xx, yy := px.mul(px), py.mul(py)
		r2 := xx.add(yy)
		r := r2.sqrt()
		j := px.mul(one.quo(px).atan()).add(py.mul(one.quo(py).atan())).sub(r.mul(one.quo(r).atan()))
		s := one.add(xx).add(yy)
		lnA := one.add(xx).mul(one.add(yy)).quo(s).ln()
		lnB := xx.mul(s).quo(one.add(xx).mul(r2)).ln()
		lnC := yy.mul(s).quo(one.add(yy).mul(r2)).ln()
		lsum := lnA.add(xx.mul(lnB)).add(yy.mul(lnC))
		return j.add(n.c(0.25).mul(lsum)).quo(n.c(math.Pi).mul(px)).g
	}, positiveLimits(3)}
)

// ParallelRectanglesU is ParallelRectangles with uncertain inputs.
func ParallelRectanglesU[T Float](a, b, c Measured[T]) (Result[T], error) {
	return uncertainU(kParallelRectangles, in3(ParallelRectangles[T]), a, b, c)
}

// ParallelRectanglesPropagate is the slice form of ParallelRectanglesU.
func ParallelRectanglesPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelRectangles, in3(ParallelRectangles[T]), x, u, corr)
}

// PerpendicularRectanglesU is PerpendicularRectangles with uncertain inputs.
func PerpendicularRectanglesU[T Float](w, h, l Measured[T]) (Result[T], error) {
	return uncertainU(kPerpendicularRectangles, in3(PerpendicularRectangles[T]), w, h, l)
}

// PerpendicularRectanglesPropagate is the slice form of PerpendicularRectanglesU.
func PerpendicularRectanglesPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kPerpendicularRectangles, in3(PerpendicularRectangles[T]), x, u, corr)
}

var (
	kCrossedStrings = kernel{[]string{"crossed", "uncrossed", "w1"}, func(x []float64) []float64 {
		n := dualSpace(3)
		return n.x(x[0], 0).sub(n.x(x[1], 1)).quo(n.c(2).mul(n.x(x[2], 2))).g
	}, positiveLimits(3)}
	kParallelStrips = kernel{[]string{"w", "h"}, func(x []float64) []float64 {
		n := dualSpace(2)
		t := n.x(x[1], 1).quo(n.x(x[0], 0))
		return n.c(1).quo(n.c(1).hypot(t).add(t)).g
	}, positiveLimits(2)}
	kStripsCommonEdge = kernel{[]string{"w1", "w2", "angle"}, func(x []float64) []float64 {
		n := dualSpace(3)
		v := n.x(x[1], 1).quo(n.x(x[0], 0))
		half := n.x(x[2], 2).mul(n.c(0.5))
		cs, sn := half.cos(), half.sin()
		dv := n.c(1).sub(v)
		cc := dv.mul(dv).add(n.c(4).mul(v).mul(sn.mul(sn))).sqrt()
		return n.c(2).mul(v).mul(cs.mul(cs)).quo(n.c(1).add(v).add(cc)).g
	}, func([]float64) [][2]float64 {
		return [][2]float64{{0, math.Inf(1)}, {0, math.Inf(1)}, {0, math.Pi}}
	}}
	kParallelStripsOffset = kernel{[]string{"w1", "w2", "s", "h"}, func(x []float64) []float64 {
		n := dualSpace(4)
		w1, w2, s, h := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2), n.x(x[3], 3)
		cross := s.add(w2).hypot(h).add(s.sub(w1).hypot(h))
		uncross := s.hypot(h).add(s.add(w2).sub(w1).hypot(h))
		return cross.sub(uncross).quo(n.c(2).mul(w1)).g
	}, func([]float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, inf}, {0, inf}, {-inf, inf}, {0, inf}}
	}}
)

// CrossedStringsU is CrossedStrings with uncertain inputs.
func CrossedStringsU[T Float](crossed, uncrossed, w1 Measured[T]) (Result[T], error) {
	return uncertainU(kCrossedStrings, in3(CrossedStrings[T]), crossed, uncrossed, w1)
}

// CrossedStringsPropagate is the slice form of CrossedStringsU.
func CrossedStringsPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCrossedStrings, in3(CrossedStrings[T]), x, u, corr)
}

// ParallelStripsU is ParallelStrips with uncertain inputs.
func ParallelStripsU[T Float](w, h Measured[T]) (Result[T], error) {
	return uncertainU(kParallelStrips, in2(ParallelStrips[T]), w, h)
}

// ParallelStripsPropagate is the slice form of ParallelStripsU.
func ParallelStripsPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelStrips, in2(ParallelStrips[T]), x, u, corr)
}

// StripsCommonEdgeU is StripsCommonEdge with uncertain inputs (angle in radians).
func StripsCommonEdgeU[T Float](w1, w2, angle Measured[T]) (Result[T], error) {
	return uncertainU(kStripsCommonEdge, in3(StripsCommonEdge[T]), w1, w2, angle)
}

// StripsCommonEdgePropagate is the slice form of StripsCommonEdgeU.
func StripsCommonEdgePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kStripsCommonEdge, in3(StripsCommonEdge[T]), x, u, corr)
}

// ParallelStripsOffsetU is ParallelStripsOffset with uncertain inputs.
func ParallelStripsOffsetU[T Float](w1, w2, s, h Measured[T]) (Result[T], error) {
	return uncertainU(kParallelStripsOffset, in4(ParallelStripsOffset[T]), w1, w2, s, h)
}

// ParallelStripsOffsetPropagate is the slice form of ParallelStripsOffsetU.
func ParallelStripsOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelStripsOffset, in4(ParallelStripsOffset[T]), x, u, corr)
}

var (
	kParallelCylinders = kernel{[]string{"r", "d"}, func(x []float64) []float64 {
		n := dualSpace(2)
		t := n.x(x[1], 1).quo(n.c(2).mul(n.x(x[0], 0)))
		q := t.sub(n.c(1)).mul(t.add(n.c(1))).sqrt()
		return n.c(1).atan2(q).sub(n.c(1).quo(t.add(q))).quo(n.c(math.Pi)).g
	}, func(x []float64) [][2]float64 {
		return [][2]float64{{0, x[1] / 2}, {2 * x[0], math.Inf(1)}}
	}}
	kConcentricCylinders = kernel{[]string{"r_inner", "r_outer"}, func(x []float64) []float64 {
		n := dualSpace(2)
		return n.x(x[0], 0).quo(n.x(x[1], 1)).g
	}, func(x []float64) [][2]float64 {
		return [][2]float64{{0, x[1]}, {x[0], math.Inf(1)}}
	}}
	kPlaneToTubeRow = kernel{[]string{"d", "s"}, func(x []float64) []float64 {
		n := dualSpace(2)
		t := n.x(x[0], 0).quo(n.x(x[1], 1))
		q := n.c(1).sub(t).mul(n.c(1).add(t)).sqrt()
		return t.mul(t).quo(n.c(1).add(q)).add(t.mul(q.atan2(t))).g
	}, func(x []float64) [][2]float64 {
		return [][2]float64{{0, x[1]}, {x[0], math.Inf(1)}}
	}}
	kStripToCylinder = kernel{[]string{"r", "b1", "b2", "c"}, func(x []float64) []float64 {
		n := dualSpace(4)
		r, b1, b2, c := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2), n.x(x[3], 3)
		rho, p1, p2 := r.quo(c), b1.quo(c), b2.quo(c)
		dp := p2.sub(p1)
		return rho.mul(dp.atan2(n.c(1).add(p1.mul(p2)))).quo(dp).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, x[3]}, {-inf, x[2]}, {x[1], inf}, {x[0], inf}}
	}}
	kParallelCylindersUnequal = kernel{[]string{"r1", "r2", "d"}, func(x []float64) []float64 {
		n := dualSpace(3)
		r1, r2, d := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2)
		s, w := r1.add(r2), r2.sub(r1)
		ds := d.sub(s).mul(d.add(s)).sqrt()
		dw := d.sub(w).mul(d.add(w)).sqrt()
		phi := w.atan2(dw)
		pi := n.c(math.Pi)
		two := n.c(2)
		lCrossed := two.mul(ds).add(s.mul(pi.add(two.mul(s.atan2(ds)))))
		lOpen := two.mul(dw).add(r1.mul(pi.sub(two.mul(phi)))).add(r2.mul(pi.add(two.mul(phi))))
		return lCrossed.sub(lOpen).quo(n.c(4).mul(pi).mul(r1)).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, x[2] - x[1]}, {0, x[2] - x[0]}, {x[0] + x[1], inf}}
	}}
)

// ParallelCylindersU is ParallelCylinders with uncertain inputs.
func ParallelCylindersU[T Float](r, d Measured[T]) (Result[T], error) {
	return uncertainU(kParallelCylinders, in2(ParallelCylinders[T]), r, d)
}

// ParallelCylindersPropagate is the slice form of ParallelCylindersU.
func ParallelCylindersPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelCylinders, in2(ParallelCylinders[T]), x, u, corr)
}

// ConcentricCylindersU is ConcentricCylinders with uncertain inputs.
func ConcentricCylindersU[T Float](rInner, rOuter Measured[T]) (Result[T], error) {
	return uncertainU(kConcentricCylinders, in2(ConcentricCylinders[T]), rInner, rOuter)
}

// ConcentricCylindersPropagate is the slice form of ConcentricCylindersU.
func ConcentricCylindersPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kConcentricCylinders, in2(ConcentricCylinders[T]), x, u, corr)
}

// PlaneToTubeRowU is PlaneToTubeRow with uncertain inputs.
func PlaneToTubeRowU[T Float](d, s Measured[T]) (Result[T], error) {
	return uncertainU(kPlaneToTubeRow, in2(PlaneToTubeRow[T]), d, s)
}

// PlaneToTubeRowPropagate is the slice form of PlaneToTubeRowU.
func PlaneToTubeRowPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kPlaneToTubeRow, in2(PlaneToTubeRow[T]), x, u, corr)
}

// StripToCylinderU is StripToCylinder with uncertain inputs.
func StripToCylinderU[T Float](r, b1, b2, c Measured[T]) (Result[T], error) {
	return uncertainU(kStripToCylinder, in4(StripToCylinder[T]), r, b1, b2, c)
}

// StripToCylinderPropagate is the slice form of StripToCylinderU.
func StripToCylinderPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kStripToCylinder, in4(StripToCylinder[T]), x, u, corr)
}

// ParallelCylindersUnequalU is ParallelCylindersUnequal with uncertain inputs.
func ParallelCylindersUnequalU[T Float](r1, r2, d Measured[T]) (Result[T], error) {
	return uncertainU(kParallelCylindersUnequal, in3(ParallelCylindersUnequal[T]), r1, r2, d)
}

// ParallelCylindersUnequalPropagate is the slice form of ParallelCylindersUnequalU.
func ParallelCylindersUnequalPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelCylindersUnequal, in3(ParallelCylindersUnequal[T]), x, u, corr)
}
