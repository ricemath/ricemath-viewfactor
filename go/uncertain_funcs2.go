package viewfactor

import "math"

// cylinderDual gives (r/h, sqrt(1+(2r/h)²), 1+2(r/h)²+sqrt(...)) with derivatives.
func cylinderDual(x []float64) (ratio, root, total dual) {
	n := dualSpace(2)
	one, two := n.c(1), n.c(2)
	t := n.x(x[0], 0).quo(n.x(x[1], 1))
	tr := two.mul(t)
	s := one.add(tr.mul(tr)).sqrt()
	return t, s, one.add(two.mul(t).mul(t)).add(s)
}

func sphereLimits(x []float64) [][2]float64 {
	return [][2]float64{{0, x[1]}, {x[0], math.Inf(1)}}
}

// rectParallelDual and rectPerpendicularDual are the element-to-rectangle closed forms.
func rectParallelDual(a, b, c dual) dual {
	n := dualSpace(len(a.g))
	one := n.c(1)
	x, y := a.quo(c), b.quo(c)
	sx, sy := one.add(x.mul(x)).sqrt(), one.add(y.mul(y)).sqrt()
	tx := x.quo(sx).mul(y.quo(sx).atan())
	ty := y.quo(sy).mul(x.quo(sy).atan())
	return tx.add(ty).quo(n.c(2 * math.Pi))
}

func rectPerpendicularDual(a, b, c dual) dual {
	n := dualSpace(len(a.g))
	one := n.c(1)
	x, y := a.quo(c), b.quo(c)
	s := one.add(y.mul(y)).sqrt()
	u := y.mul(y).quo(one.add(s))
	tu := x.mul(u).quo(s.add(x.mul(x))).atan()
	ts := x.quo(s).atan().mul(u.quo(s))
	return tu.add(ts).quo(n.c(2 * math.Pi))
}

func cornerAtan(x, y, h dual) dual {
	n := dualSpace(len(x.g))
	px, py := x.quo(h), y.quo(h)
	return px.mul(py).quo(n.c(1).add(px.mul(px)).add(py.mul(py)).sqrt()).atan().quo(n.c(4 * math.Pi))
}

func offsetCorner(n dualSpace, x, y dual) dual {
	one := n.c(1)
	hy, hx := y.mul(y).add(one).sqrt(), x.mul(x).add(one).sqrt()
	t := x.mul(hy).mul(x.quo(hy).atan()).add(y.mul(hx).mul(y.quo(hx).atan()))
	return t.sub(n.c(0.5).mul(one.add(x.mul(x)).add(y.mul(y)).ln()))
}

var (
	kCylinderEndToEnd = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		t, _, den := cylinderDual(x)
		return dualSpace(2).c(2).mul(t).mul(t).quo(den).g
	}, positiveLimits(2)}
	kCylinderEndToSide = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		_, s, den := cylinderDual(x)
		return dualSpace(2).c(1).add(s).quo(den).g
	}, positiveLimits(2)}
	kCylinderSideToEnd = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		t, s, den := cylinderDual(x)
		n := dualSpace(2)
		return t.mul(n.c(0.5)).mul(n.c(1).add(s).quo(den)).g
	}, positiveLimits(2)}
	kCylinderSideToSelf = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		t, s, den := cylinderDual(x)
		n := dualSpace(2)
		one := n.c(1)
		delta := one.quo(s.add(n.c(2).mul(t)))
		return one.add(t).add(delta.mul(one.sub(t))).quo(den).g
	}, positiveLimits(2)}

	kElementParallelRectangle = kernel{[]string{"a", "b", "c"}, func(x []float64) []float64 {
		a, b, c := frustumArgs(x)
		return rectParallelDual(a, b, c).g
	}, positiveLimits(3)}
	kElementPerpendicularRectangle = kernel{[]string{"a", "b", "c"}, func(x []float64) []float64 {
		a, b, c := frustumArgs(x)
		return rectPerpendicularDual(a, b, c).g
	}, positiveLimits(3)}
	kElementCoaxialDisk = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		n := dualSpace(2)
		q := n.x(x[0], 0).quo(n.x(x[1], 1))
		t := q.mul(q)
		return t.quo(n.c(1).add(t)).g
	}, positiveLimits(2)}
	kElementSphere = kernel{[]string{"r", "d"}, func(x []float64) []float64 {
		q := dualSpace(2).x(x[0], 0).quo(dualSpace(2).x(x[1], 1))
		return q.mul(q).g
	}, sphereLimits}

	kSphereCoaxialDisk = kernel{[]string{"r", "h"}, func(x []float64) []float64 {
		n := dualSpace(2)
		q := n.x(x[0], 0).quo(n.x(x[1], 1))
		s := n.c(1).add(q.mul(q)).sqrt()
		return q.mul(q).quo(s.mul(n.c(1).add(s))).mul(n.c(0.5)).g
	}, positiveLimits(2)}
	kSphereRectangleCorner = kernel{[]string{"a", "b", "h"}, func(x []float64) []float64 {
		n := dualSpace(3)
		a, b, h := frustumArgs(x)
		px, py := a.quo(h), b.quo(h)
		s := n.c(1).add(px.mul(px)).add(py.mul(py)).sqrt()
		return px.mul(py).quo(s).atan().quo(n.c(4 * math.Pi)).g
	}, positiveLimits(3)}
	kConcentricSpheres = kernel{[]string{"r_inner", "r_outer"}, func(x []float64) []float64 {
		n := dualSpace(2)
		t := n.x(x[0], 0).quo(n.x(x[1], 1))
		return t.mul(t).g
	}, sphereLimits}
	kSphereParallelRectangleOffset = kernel{[]string{"x0", "x1", "y0", "y1", "h"}, func(x []float64) []float64 {
		n := dualSpace(5)
		x0, x1, y0, y1, h := n.x(x[0], 0), n.x(x[1], 1), n.x(x[2], 2), n.x(x[3], 3), n.x(x[4], 4)
		return cornerAtan(x1, y1, h).sub(cornerAtan(x0, y1, h)).sub(cornerAtan(x1, y0, h)).add(cornerAtan(x0, y0, h)).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{-inf, x[1]}, {x[0], inf}, {-inf, x[3]}, {x[2], inf}, {0, inf}}
	}}
	kParallelRectanglesOffset = kernel{
		[]string{"r1_x0", "r1_x1", "r1_y0", "r1_y1", "r2_x0", "r2_x1", "r2_y0", "r2_y1", "z"},
		func(x []float64) []float64 {
			n := dualSpace(9)
			v := func(i int) dual { return n.x(x[i], i) }
			z := v(8)
			r1x, r1y := [2]dual{v(0), v(1)}, [2]dual{v(2), v(3)}
			r2x, r2y := [2]dual{v(4), v(5)}, [2]dual{v(6), v(7)}
			total := n.c(0)
			for i := range 2 {
				for j := range 2 {
					for k := range 2 {
						for m := range 2 {
							g := offsetCorner(n, r2x[k].sub(r1x[i]).quo(z), r2y[m].sub(r1y[j]).quo(z))
							if (i+j+k+m)%2 == 0 {
								total = total.add(g)
							} else {
								total = total.sub(g)
							}
						}
					}
				}
			}
			area := r1x[1].sub(r1x[0]).quo(z).mul(r1y[1].sub(r1y[0]).quo(z))
			return total.quo(n.c(2 * math.Pi).mul(area)).g
		}, func(x []float64) [][2]float64 {
			inf := math.Inf(1)
			return [][2]float64{
				{-inf, x[1]},
				{x[0], inf},
				{-inf, x[3]},
				{x[2], inf},
				{-inf, x[5]},
				{x[4], inf},
				{-inf, x[7]},
				{x[6], inf},
				{0, inf},
			}
		},
	}
)

// CylinderEndToEndU is CylinderEndToEnd with uncertain inputs.
func CylinderEndToEndU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kCylinderEndToEnd, in2(CylinderEndToEnd[T]), r, h)
}

// CylinderEndToEndPropagate is the slice form of CylinderEndToEndU.
func CylinderEndToEndPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCylinderEndToEnd, in2(CylinderEndToEnd[T]), x, u, corr)
}

// CylinderEndToSideU is CylinderEndToSide with uncertain inputs.
func CylinderEndToSideU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kCylinderEndToSide, in2(CylinderEndToSide[T]), r, h)
}

// CylinderEndToSidePropagate is the slice form of CylinderEndToSideU.
func CylinderEndToSidePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCylinderEndToSide, in2(CylinderEndToSide[T]), x, u, corr)
}

// CylinderSideToEndU is CylinderSideToEnd with uncertain inputs.
func CylinderSideToEndU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kCylinderSideToEnd, in2(CylinderSideToEnd[T]), r, h)
}

// CylinderSideToEndPropagate is the slice form of CylinderSideToEndU.
func CylinderSideToEndPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCylinderSideToEnd, in2(CylinderSideToEnd[T]), x, u, corr)
}

// CylinderSideToSelfU is CylinderSideToSelf with uncertain inputs.
func CylinderSideToSelfU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kCylinderSideToSelf, in2(CylinderSideToSelf[T]), r, h)
}

// CylinderSideToSelfPropagate is the slice form of CylinderSideToSelfU.
func CylinderSideToSelfPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kCylinderSideToSelf, in2(CylinderSideToSelf[T]), x, u, corr)
}

// ElementToParallelRectangleU is ElementToParallelRectangle with uncertain inputs.
func ElementToParallelRectangleU[T Float](a, b, c Measured[T]) (Result[T], error) {
	return uncertainU(kElementParallelRectangle, in3(ElementToParallelRectangle[T]), a, b, c)
}

// ElementToParallelRectanglePropagate is the slice form of ElementToParallelRectangleU.
func ElementToParallelRectanglePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementParallelRectangle, in3(ElementToParallelRectangle[T]), x, u, corr)
}

// ElementToPerpendicularRectangleU is ElementToPerpendicularRectangle with uncertain inputs.
func ElementToPerpendicularRectangleU[T Float](a, b, c Measured[T]) (Result[T], error) {
	return uncertainU(kElementPerpendicularRectangle, in3(ElementToPerpendicularRectangle[T]), a, b, c)
}

// ElementToPerpendicularRectanglePropagate is the slice form of ElementToPerpendicularRectangleU.
func ElementToPerpendicularRectanglePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementPerpendicularRectangle, in3(ElementToPerpendicularRectangle[T]), x, u, corr)
}

// ElementToCoaxialDiskU is ElementToCoaxialDisk with uncertain inputs.
func ElementToCoaxialDiskU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kElementCoaxialDisk, in2(ElementToCoaxialDisk[T]), r, h)
}

// ElementToCoaxialDiskPropagate is the slice form of ElementToCoaxialDiskU.
func ElementToCoaxialDiskPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementCoaxialDisk, in2(ElementToCoaxialDisk[T]), x, u, corr)
}

// ElementToSphereU is ElementToSphere with uncertain inputs.
func ElementToSphereU[T Float](r, d Measured[T]) (Result[T], error) {
	return uncertainU(kElementSphere, in2(ElementToSphere[T]), r, d)
}

// ElementToSpherePropagate is the slice form of ElementToSphereU.
func ElementToSpherePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kElementSphere, in2(ElementToSphere[T]), x, u, corr)
}

// SphereToCoaxialDiskU is SphereToCoaxialDisk with uncertain inputs.
func SphereToCoaxialDiskU[T Float](r, h Measured[T]) (Result[T], error) {
	return uncertainU(kSphereCoaxialDisk, in2(SphereToCoaxialDisk[T]), r, h)
}

// SphereToCoaxialDiskPropagate is the slice form of SphereToCoaxialDiskU.
func SphereToCoaxialDiskPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kSphereCoaxialDisk, in2(SphereToCoaxialDisk[T]), x, u, corr)
}

// SphereToRectangleCornerU is SphereToRectangleCorner with uncertain inputs.
func SphereToRectangleCornerU[T Float](a, b, h Measured[T]) (Result[T], error) {
	return uncertainU(kSphereRectangleCorner, in3(SphereToRectangleCorner[T]), a, b, h)
}

// SphereToRectangleCornerPropagate is the slice form of SphereToRectangleCornerU.
func SphereToRectangleCornerPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kSphereRectangleCorner, in3(SphereToRectangleCorner[T]), x, u, corr)
}

// ConcentricSpheresU is ConcentricSpheres with uncertain inputs.
func ConcentricSpheresU[T Float](rInner, rOuter Measured[T]) (Result[T], error) {
	return uncertainU(kConcentricSpheres, in2(ConcentricSpheres[T]), rInner, rOuter)
}

// ConcentricSpheresPropagate is the slice form of ConcentricSpheresU.
func ConcentricSpheresPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kConcentricSpheres, in2(ConcentricSpheres[T]), x, u, corr)
}

// SphereToParallelRectangleOffsetU is SphereToParallelRectangleOffset with uncertain inputs.
func SphereToParallelRectangleOffsetU[T Float](x0, x1, y0, y1, h Measured[T]) (Result[T], error) {
	plain := func(x []T) (T, error) { return SphereToParallelRectangleOffset(x[0], x[1], x[2], x[3], x[4]) }
	return uncertainU(kSphereParallelRectangleOffset, plain, x0, x1, y0, y1, h)
}

// SphereToParallelRectangleOffsetPropagate is the slice form of SphereToParallelRectangleOffsetU.
func SphereToParallelRectangleOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	plain := func(x []T) (T, error) { return SphereToParallelRectangleOffset(x[0], x[1], x[2], x[3], x[4]) }
	return uncertainP(kSphereParallelRectangleOffset, plain, x, u, corr)
}

func parallelRectanglesOffsetPlain[T Float](x []T) (T, error) {
	return ParallelRectanglesOffset(Rect[T]{x[0], x[1], x[2], x[3]}, Rect[T]{x[4], x[5], x[6], x[7]}, x[8])
}

// MeasuredRect is a Rect whose bounds are measured numbers.
type MeasuredRect[T Float] struct {
	X0, X1, Y0, Y1 Measured[T]
}

// ParallelRectanglesOffsetU is ParallelRectanglesOffset with measured bounds and z.
func ParallelRectanglesOffsetU[T Float](r1, r2 MeasuredRect[T], z Measured[T]) (Result[T], error) {
	return uncertainU(kParallelRectanglesOffset, parallelRectanglesOffsetPlain[T],
		r1.X0, r1.X1, r1.Y0, r1.Y1, r2.X0, r2.X1, r2.Y0, r2.Y1, z)
}

// ParallelRectanglesOffsetPropagate is the slice form of ParallelRectanglesOffsetU; the nine
// inputs are r1.X0, r1.X1, r1.Y0, r1.Y1, r2.X0, r2.X1, r2.Y0, r2.Y1, z.
func ParallelRectanglesOffsetPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kParallelRectanglesOffset, parallelRectanglesOffsetPlain[T], x, u, corr)
}
