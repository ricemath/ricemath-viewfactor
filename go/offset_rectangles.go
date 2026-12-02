package viewfactor

import "math"

// Rect is an axis-parallel rectangle with corners (X0,Y0) and (X1,Y1).
// All coordinates share one length unit. View functions report InvalidInputError
// when coordinates are nonfinite or X0>=X1 or Y0>=Y1. Area is (X1-X0)*(Y1-Y0).
type Rect[T Float] struct {
	X0, X1, Y0, Y1 T
}

func checkRect[T Float](name string, r Rect[T]) error {
	if err := firstInputError(checkFinite(name, r.X0), checkFinite(name, r.X1), checkFinite(name, r.Y0), checkFinite(name, r.Y1)); err != nil {
		return err
	}
	return require(r.X0 < r.X1 && r.Y0 < r.Y1, name, "x0 must be less than x1 and y0 less than y1")
}

func rectangleCorner[T Float](x, y T) T {
	hy, hx := hypot(y, T(1)), hypot(x, T(1))
	return T(T(x*hy*atan(x/hy))+T(y*hx*atan(y/hx))) - T(T(0.5)*ln_1p(T(x*x)+T(y*y)))
}

// ParallelRectanglesOffset gives sum((-1)^(i+j+k+m)*g((u[k]-x[i])/z,
// (v[m]-y[j])/z))/(2*pi*A1), where A1 is the source area divided by z² and
// g(x,y)=x*hypot(y,1)*atan(x/hypot(y,1))+y*hypot(x,1)*atan(y/hypot(x,1))
// -log1p(x²+y²)/2. Coordinates and positive plane separation z share one unit;
// the result is dimensionless. Small or distant rectangles cause cancellation.
// InvalidInputError checks r1, r2 (finite coordinates then ordered bounds),
// then finite positive z; NoValueError means nonfinite arithmetic.
func ParallelRectanglesOffset[T Float](r1, r2 Rect[T], z T) (T, error) {
	if err := firstInputError(checkRect("r1", r1), checkRect("r2", r2), checkPositive("z", z)); err != nil {
		return 0, err
	}
	total := T(0)
	for i, xi := range [2]T{r1.X0, r1.X1} {
		for j, yj := range [2]T{r1.Y0, r1.Y1} {
			for k, uk := range [2]T{r2.X0, r2.X1} {
				for m, vm := range [2]T{r2.Y0, r2.Y1} {
					g := rectangleCorner((uk-xi)/z, (vm-yj)/z)
					if (i+j+k+m)%2 == 0 {
						total += g
					} else {
						total -= g
					}
				}
			}
		}
	}
	area := ((r1.X1 - r1.X0) / z) * ((r1.Y1 - r1.Y0) / z)
	return finiteValue(total / T(T(2*T(math.Pi))*area))
}

func perpendicularRectangleCorner[T Float](x, z, d T) T {
	r := hypot(x, z)
	q := T(r*r) + T(d*d)
	if q == 0 {
		return 0
	}
	angle := T(0)
	if r != 0 {
		angle = T(r*d) * atan(d/r)
	}
	return T(T(T(0.25)*T(T(d*d)-T(r*r)))*ln(q)) + angle
}

// PerpendicularRectanglesOffset gives sum((-1)^(i+j+k+m)*H(x[i],z[k],v[m]-y[j]))
// /(2*pi*A1), H=(d²-r²)*log(r²+d²)/4+r*d*atan(d/r), r=hypot(x,z).
// Lengths are divided by the largest extent before evaluation. H(0,0,0)=0;
// the angle term is zero at r=0. r1 lies in z=0; r2 lies in x=0 with X fields
// denoting z. All coordinates share one unit; the result is dimensionless.
// InvalidInputError checks r1 then r2 (finite coordinates, ordered bounds),
// then r1.X0>=0 and r2.X0>=0 in order; NoValueError means nonfinite arithmetic,
// including area underflow. The result is not clamped.
func PerpendicularRectanglesOffset[T Float](r1, r2 Rect[T]) (T, error) {
	if err := firstInputError(checkRect("r1", r1), checkRect("r2", r2),
		require(r1.X0 >= 0, "r1", "x0 must be at least 0"), require(r2.X0 >= 0, "r2", "x0 must be at least 0")); err != nil {
		return 0, err
	}
	scale := r2.X1
	if r1.X1 > r2.X1 {
		scale = r1.X1
	}
	for _, extent := range [4]T{r1.Y1 - r1.Y0, r2.Y1 - r2.Y0, abs(r2.Y1 - r1.Y0), abs(r2.Y0 - r1.Y1)} {
		if extent > scale {
			scale = extent
		}
	}
	total := T(0)
	for i, x := range [2]T{r1.X0, r1.X1} {
		for j, y := range [2]T{r1.Y0, r1.Y1} {
			for k, z := range [2]T{r2.X0, r2.X1} {
				for m, v := range [2]T{r2.Y0, r2.Y1} {
					h := perpendicularRectangleCorner(x/scale, z/scale, (v-y)/scale)
					if (i+j+k+m)%2 == 0 {
						total += h
					} else {
						total -= h
					}
				}
			}
		}
	}
	area := ((r1.X1 - r1.X0) / scale) * ((r1.Y1 - r1.Y0) / scale)
	return finiteValue(total / T(T(2*T(math.Pi))*area))
}
