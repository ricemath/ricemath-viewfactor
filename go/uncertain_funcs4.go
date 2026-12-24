package viewfactor

import "math"

// Element offsets, coaxial cylinders, the sphere annulus, the perpendicular offset rectangles
// and the shielded plates: U and Propagate forms.

// signedCornerDual is the offset corner of the element-to-rectangle forms; a negative
// coordinate uses the odd extension of the corner function.
func signedCornerDual(a, b, c dual, perpendicular bool) dual {
	n := dualSpace(len(c.g))
	sa, sb := 1.0, 1.0
	if a.v < 0 {
		sa = -1
	}
	if b.v < 0 {
		sb = -1
	}
	fa := n.c(sa).mul(a)
	if perpendicular {
		return rectPerpendicularDual(fa, b, c).mul(n.c(sa))
	}
	return rectParallelDual(fa, n.c(sb).mul(b), c).mul(n.c(sa * sb))
}

func diskOffsetDual(r, h, e dual) dual {
	n := dualSpace(len(r.g))
	q := h.mul(h).add(e.mul(e))
	a := q.sub(r.mul(r))
	dm, sp := r.sub(e), r.add(e)
	s := h.mul(h).add(dm.mul(dm)).sqrt().mul(h.mul(h).add(sp.mul(sp)).sqrt())
	if a.v >= 0 {
		return n.c(2).mul(r).mul(r).mul(h).mul(h).quo(s.mul(s.add(a)))
	}
	return n.c(1).sub(a.quo(s)).mul(n.c(0.5))
}

// coaxialDual gives (r, f21, f22) of the coaxial cylinders with derivatives.
func coaxialDual(x []float64) (ratio, f21Out, f22Out dual) {
	n := dualSpace(3)
	v := diskVars(x)
	one, two, half, pi := n.c(1), n.c(2), n.c(0.5), n.c(math.Pi)
	r := v[1].quo(v[0])
	l := v[2].quo(v[0])
	gap := r.sub(one).mul(r.add(one))
	a := l.mul(l).add(gap)
	b := l.mul(l).sub(gap)
	d := l.mul(l).add(r.sub(one).mul(r.sub(one))).mul(l.mul(l).add(r.add(one).mul(r.add(one)))).sqrt()
	w := gap.sqrt()
	inv := one.quo(r)
	f21 := inv.sub(two.mul(l).mul(w).atan2(b).sub(
		d.mul(w.mul(d).atan2(b)).add(b.mul(inv.asin())).sub(pi.mul(a).mul(half)).quo(two.mul(l))).quo(pi.mul(r)))
	h := l.quo(two.mul(r))
	q := one.add(h.mul(h)).sqrt()
	f22 := two.quo(pi).mul(pi.mul(half).mul(one.add(h).sub(q)).sub(h.mul(r).atan2(w).quo(r)).sub(h.mul(inv.asin())).add(q.mul(h.atan2(q.mul(w)))))
	return r, f21, f22
}

func coaxialLimits(x []float64) [][2]float64 {
	inf := math.Inf(1)
	return [][2]float64{{0, x[1]}, {x[0], inf}, {0, inf}}
}

// perpendicularCornerDual is the corner function H of PerpendicularRectanglesOffset. At r=0
// the angle term is 0 and has no slope in this form.
func perpendicularCornerDual(x, z, d dual) dual {
	n := dualSpace(len(x.g))
	r2 := x.mul(x).add(z.mul(z))
	q := r2.add(d.mul(d))
	if q.v == 0 {
		return n.c(0)
	}
	h := n.c(0.25).mul(d.mul(d).sub(r2)).mul(q.ln())
	if r2.v == 0 {
		return h
	}
	r := r2.sqrt()
	return h.add(r.mul(d).mul(d.quo(r).atan()))
}

func perpendicularOffsetDual(x []float64) dual {
	n := dualSpace(8)
	v := diskVars(x)
	total := n.c(0)
	r1x, r1y := [2]dual{v[0], v[1]}, [2]dual{v[2], v[3]}
	r2x, r2y := [2]dual{v[4], v[5]}, [2]dual{v[6], v[7]}
	for i := range 2 {
		for j := range 2 {
			for k := range 2 {
				for m := range 2 {
					g := perpendicularCornerDual(r1x[i], r2x[k], r2y[m].sub(r1y[j]))
					if (i+j+k+m)%2 == 0 {
						total = total.add(g)
					} else {
						total = total.sub(g)
					}
				}
			}
		}
	}
	area := r1x[1].sub(r1x[0]).mul(r1y[1].sub(r1y[0]))
	return total.quo(n.c(2 * math.Pi).mul(area))
}

var (
	kElementParallelRectangleOffset = kernel{[]string{"x0", "x1", "y0", "y1", "c"}, func(x []float64) []float64 {
		v := diskVars(x)
		k := func(a, b dual) dual { return signedCornerDual(a, b, v[4], false) }
		return k(v[1], v[3]).sub(k(v[0], v[3])).sub(k(v[1], v[2])).add(k(v[0], v[2])).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{-inf, x[1]}, {x[0], inf}, {-inf, x[3]}, {x[2], inf}, {0, inf}}
	}}
	kElementPerpendicularRectangleOffset = kernel{[]string{"d", "y0", "y1", "z0", "z1"}, func(x []float64) []float64 {
		v := diskVars(x)
		k := func(a, b dual) dual { return signedCornerDual(a, b, v[0], true) }
		return k(v[2], v[4]).sub(k(v[1], v[4])).sub(k(v[2], v[3])).add(k(v[1], v[3])).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, inf}, {-inf, x[2]}, {x[1], inf}, {0, x[4]}, {x[3], inf}}
	}}
	kElementParallelDiskOffset = kernel{[]string{"r", "h", "e"}, func(x []float64) []float64 {
		v := diskVars(x)
		return diskOffsetDual(v[0], v[1], v[2]).g
	}, positiveLimits(3)}
	kElementParallelAnnulusOffset = kernel{[]string{"r_inner", "r_outer", "h", "e"}, func(x []float64) []float64 {
		v := diskVars(x)
		return diskOffsetDual(v[1], v[2], v[3]).sub(diskOffsetDual(v[0], v[2], v[3])).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, x[1]}, {x[0], inf}, {0, inf}, {0, inf}}
	}}
	kCoaxialOuterToInner = kernel{[]string{"r_inner", "r_outer", "l"}, func(x []float64) []float64 {
		_, f21, _ := coaxialDual(x)
		return f21.g
	}, coaxialLimits}
	kCoaxialInnerToOuter = kernel{[]string{"r_inner", "r_outer", "l"}, func(x []float64) []float64 {
		r, f21, _ := coaxialDual(x)
		return r.mul(f21).g
	}, coaxialLimits}
	kCoaxialOuterToSelf = kernel{[]string{"r_inner", "r_outer", "l"}, func(x []float64) []float64 {
		_, _, f22 := coaxialDual(x)
		return f22.g
	}, coaxialLimits}
	kCoaxialOuterToEnd = kernel{[]string{"r_inner", "r_outer", "l"}, func(x []float64) []float64 {
		_, f21, f22 := coaxialDual(x)
		return dualSpace(3).c(1).sub(f21).sub(f22).mul(dualSpace(3).c(0.5)).g
	}, coaxialLimits}
	kSphereCoaxialAnnulus = kernel{[]string{"r_inner", "r_outer", "h"}, func(x []float64) []float64 {
		v := diskVars(x)
		n := dualSpace(3)
		h, ri, ro := v[2], v[0], v[1]
		si, so := h.hypot(ri), h.hypot(ro)
		return h.mul(ro.sub(ri)).mul(ro.add(ri)).quo(n.c(2).mul(si).mul(so).mul(si.add(so))).g
	}, coaxialLimits}
	kPerpendicularRectanglesOffset = kernel{
		[]string{"r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1"},
		func(x []float64) []float64 { return perpendicularOffsetDual(x).g },
		func(x []float64) [][2]float64 {
			inf := math.Inf(1)
			return [][2]float64{{0, x[1]}, {x[0], inf}, {-inf, x[3]}, {x[2], inf}, {0, x[5]}, {x[4], inf}, {-inf, x[7]}, {x[6], inf}}
		},
	}
	kShielded = kernel{[]string{"e1", "e2", "e_shield"}, nil, func([]float64) [][2]float64 {
		return [][2]float64{{0, 1}, {0, 1}, {0, 1}}
	}}
)

func in5[T Float](f func(a, b, c, d, e T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0], x[1], x[2], x[3], x[4]) }
}

// ElementToParallelRectangleOffsetU is ElementToParallelRectangleOffset with uncertain inputs.
func ElementToParallelRectangleOffsetU[T Float](x0, x1, y0, y1, c Measured[T]) (Result[T], error) {
	return uncertainU(kElementParallelRectangleOffset, in5(ElementToParallelRectangleOffset[T]), x0, x1, y0, y1, c)
}

// ElementToParallelRectangleOffsetPropagate is the slice form of ElementToParallelRectangleOffsetU.
func ElementToParallelRectangleOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementParallelRectangleOffset, in5(ElementToParallelRectangleOffset[T]), x, u, corr)
}

// ElementToPerpendicularRectangleOffsetU is ElementToPerpendicularRectangleOffset with uncertain inputs.
func ElementToPerpendicularRectangleOffsetU[T Float](d, y0, y1, z0, z1 Measured[T]) (Result[T], error) {
	return uncertainU(kElementPerpendicularRectangleOffset, in5(ElementToPerpendicularRectangleOffset[T]), d, y0, y1, z0, z1)
}

// ElementToPerpendicularRectangleOffsetPropagate is the slice form of ElementToPerpendicularRectangleOffsetU.
func ElementToPerpendicularRectangleOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementPerpendicularRectangleOffset, in5(ElementToPerpendicularRectangleOffset[T]), x, u, corr)
}

// ElementToParallelDiskOffsetU is ElementToParallelDiskOffset with uncertain inputs.
func ElementToParallelDiskOffsetU[T Float](r, h, e Measured[T]) (Result[T], error) {
	return uncertainU(kElementParallelDiskOffset, in3(ElementToParallelDiskOffset[T]), r, h, e)
}

// ElementToParallelDiskOffsetPropagate is the slice form of ElementToParallelDiskOffsetU.
func ElementToParallelDiskOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementParallelDiskOffset, in3(ElementToParallelDiskOffset[T]), x, u, corr)
}

// ElementToParallelAnnulusOffsetU is ElementToParallelAnnulusOffset with uncertain inputs.
func ElementToParallelAnnulusOffsetU[T Float](rInner, rOuter, h, e Measured[T]) (Result[T], error) {
	return uncertainU(kElementParallelAnnulusOffset, in4(ElementToParallelAnnulusOffset[T]), rInner, rOuter, h, e)
}

// ElementToParallelAnnulusOffsetPropagate is the slice form of ElementToParallelAnnulusOffsetU.
func ElementToParallelAnnulusOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementParallelAnnulusOffset, in4(ElementToParallelAnnulusOffset[T]), x, u, corr)
}

// CoaxialCylindersOuterToInnerU is CoaxialCylindersOuterToInner with uncertain inputs.
func CoaxialCylindersOuterToInnerU[T Float](rInner, rOuter, l Measured[T]) (Result[T], error) {
	return uncertainU(kCoaxialOuterToInner, in3(CoaxialCylindersOuterToInner[T]), rInner, rOuter, l)
}

// CoaxialCylindersOuterToInnerPropagate is the slice form of CoaxialCylindersOuterToInnerU.
func CoaxialCylindersOuterToInnerPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCoaxialOuterToInner, in3(CoaxialCylindersOuterToInner[T]), x, u, corr)
}

// CoaxialCylindersInnerToOuterU is CoaxialCylindersInnerToOuter with uncertain inputs.
func CoaxialCylindersInnerToOuterU[T Float](rInner, rOuter, l Measured[T]) (Result[T], error) {
	return uncertainU(kCoaxialInnerToOuter, in3(CoaxialCylindersInnerToOuter[T]), rInner, rOuter, l)
}

// CoaxialCylindersInnerToOuterPropagate is the slice form of CoaxialCylindersInnerToOuterU.
func CoaxialCylindersInnerToOuterPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCoaxialInnerToOuter, in3(CoaxialCylindersInnerToOuter[T]), x, u, corr)
}

// CoaxialCylindersOuterToSelfU is CoaxialCylindersOuterToSelf with uncertain inputs.
func CoaxialCylindersOuterToSelfU[T Float](rInner, rOuter, l Measured[T]) (Result[T], error) {
	return uncertainU(kCoaxialOuterToSelf, in3(CoaxialCylindersOuterToSelf[T]), rInner, rOuter, l)
}

// CoaxialCylindersOuterToSelfPropagate is the slice form of CoaxialCylindersOuterToSelfU.
func CoaxialCylindersOuterToSelfPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCoaxialOuterToSelf, in3(CoaxialCylindersOuterToSelf[T]), x, u, corr)
}

// CoaxialCylindersOuterToEndU is CoaxialCylindersOuterToEnd with uncertain inputs.
func CoaxialCylindersOuterToEndU[T Float](rInner, rOuter, l Measured[T]) (Result[T], error) {
	return uncertainU(kCoaxialOuterToEnd, in3(CoaxialCylindersOuterToEnd[T]), rInner, rOuter, l)
}

// CoaxialCylindersOuterToEndPropagate is the slice form of CoaxialCylindersOuterToEndU.
func CoaxialCylindersOuterToEndPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCoaxialOuterToEnd, in3(CoaxialCylindersOuterToEnd[T]), x, u, corr)
}

// SphereToCoaxialAnnulusU is SphereToCoaxialAnnulus with uncertain inputs.
func SphereToCoaxialAnnulusU[T Float](rInner, rOuter, h Measured[T]) (Result[T], error) {
	return uncertainU(kSphereCoaxialAnnulus, in3(SphereToCoaxialAnnulus[T]), rInner, rOuter, h)
}

// SphereToCoaxialAnnulusPropagate is the slice form of SphereToCoaxialAnnulusU.
func SphereToCoaxialAnnulusPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kSphereCoaxialAnnulus, in3(SphereToCoaxialAnnulus[T]), x, u, corr)
}

func perpendicularOffsetPlain[T Float](x []T) (T, error) {
	return PerpendicularRectanglesOffset(Rect[T]{x[0], x[1], x[2], x[3]}, Rect[T]{x[4], x[5], x[6], x[7]})
}

// PerpendicularRectanglesOffsetU is PerpendicularRectanglesOffset with measured bounds.
func PerpendicularRectanglesOffsetU[T Float](r1, r2 MeasuredRect[T]) (Result[T], error) {
	return uncertainU(kPerpendicularRectanglesOffset, perpendicularOffsetPlain[T],
		r1.X0, r1.X1, r1.Y0, r1.Y1, r2.X0, r2.X1, r2.Y0, r2.Y1)
}

// PerpendicularRectanglesOffsetPropagate is the slice form of PerpendicularRectanglesOffsetU; the
// eight inputs are r1.X0, r1.X1, r1.Y0, r1.Y1, r2.X0, r2.X1, r2.Y0, r2.Y1.
func PerpendicularRectanglesOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kPerpendicularRectanglesOffset, perpendicularOffsetPlain[T], x, u, corr)
}

func shieldedGrad(x []float64, shields uint32) []float64 {
	n := dualSpace(3)
	one := n.c(1)
	v := diskVars(x)
	extra := n.c(float64(shields)).mul(n.c(2).quo(v[2]).sub(one))
	return one.quo(one.quo(v[0]).add(one.quo(v[1])).sub(one).add(extra)).g
}

// ShieldedPlatesExchangeU is ShieldedPlatesExchange with uncertain emissivities; the shield
// count stays an integer.
func ShieldedPlatesExchangeU[T Float](e1, e2, eShield Measured[T], shields uint32) (Result[T], error) {
	k := kShielded
	k.grad = func(x []float64) []float64 { return shieldedGrad(x, shields) }
	plain := func(x []T) (T, error) { return ShieldedPlatesExchange(x[0], x[1], x[2], shields) }
	return uncertainU(k, plain, e1, e2, eShield)
}

// ShieldedPlatesExchangePropagate is the slice form of ShieldedPlatesExchangeU.
func ShieldedPlatesExchangePropagate[T Float](x, u []T, corr [][]T, shields uint32) (Result[T], error) {
	k := kShielded
	k.grad = func(x []float64) []float64 { return shieldedGrad(x, shields) }
	plain := func(x []T) (T, error) { return ShieldedPlatesExchange(x[0], x[1], x[2], shields) }
	return uncertainP(k, plain, x, u, corr)
}
