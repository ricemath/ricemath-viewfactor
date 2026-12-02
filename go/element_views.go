package viewfactor

import "math"

// ElementToParallelRectangle gives [X/sx*atan(Y/sx)+Y/sy*atan(X/sy)]/(2*pi),
// X=a/c, Y=b/c, sx=hypot(1,X), sy=hypot(1,Y); the normal meets a corner.
// Lengths share one unit. InvalidInputError checks finite positive a,b,c in order;
// NoValueError means a nonfinite result.
func ElementToParallelRectangle[T Float](a, b, c T) (T, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	x, y := a/c, b/c
	sx, sy := hypot(T(1), x), hypot(T(1), y)
	termX, termY := T((x/sx)*atan(y/sx)), T((y/sy)*atan(x/sy))
	return finiteValue((termX + termY) / (2 * fromF64[T](math.Pi)))
}

// ElementToPerpendicularRectangle gives [atan(X*u/(s+X²))+atan(X/s)*u/s]/(2*pi),
// X=a/c, Y=b/c, s=hypot(1,Y), u=Y²/(1+s).
// Lengths share one unit. InvalidInputError checks finite positive a,b,c in order;
// NoValueError means a nonfinite result.
func ElementToPerpendicularRectangle[T Float](a, b, c T) (T, error) {
	if err := checkPositive("a", a); err != nil {
		return 0, err
	}
	if err := checkPositive("b", b); err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	x, y := a/c, b/c
	s := hypot(T(1), y)
	u := (y * y) / (1 + s)
	termU := atan((x * u) / (s + T(x*x)))
	termS := T(atan(x/s) * (u / s))
	return finiteValue((termU + termS) / (2 * fromF64[T](math.Pi)))
}

// ElementToCoaxialDisk gives t/(1+t), t=(r/h)².
// Lengths share one unit. InvalidInputError checks finite positive r then h;
// NoValueError means a nonfinite result.
func ElementToCoaxialDisk[T Float](r, h T) (T, error) {
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	x := r / h
	t := x * x
	return finiteValue(t / (1 + t))
}

// ElementToSphere gives (r/d)² for a sphere centered on the element normal.
// Lengths share one unit. InvalidInputError checks finite positive r, then d>r;
// NoValueError means a nonfinite result.
func ElementToSphere[T Float](r, d T) (T, error) {
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := require(d > r, "d", "must be greater than r"); err != nil {
		return 0, err
	}
	t := r / d
	return finiteValue(t * t)
}

func signedCorner[T Float](a, b, c T, perpendicular bool) (T, error) {
	if a == 0 || b == 0 {
		return 0, nil
	}
	var value T
	var err error
	if perpendicular {
		value, err = ElementToPerpendicularRectangle(abs(a), b, c)
	} else {
		value, err = ElementToParallelRectangle(abs(a), abs(b), c)
	}
	if err != nil {
		return 0, err
	}
	return value * (a / abs(a)) * (b / abs(b)), nil
}

func cornerSum[T Float](x0, x1, y0, y1, c T, perpendicular bool) (T, error) {
	a, err := signedCorner(x1, y1, c, perpendicular)
	if err != nil {
		return 0, err
	}
	b, err := signedCorner(x0, y1, c, perpendicular)
	if err != nil {
		return 0, err
	}
	d, err := signedCorner(x1, y0, c, perpendicular)
	if err != nil {
		return 0, err
	}
	e, err := signedCorner(x0, y0, c, perpendicular)
	if err != nil {
		return 0, err
	}
	return finiteValue(a - b - d + e)
}

// ElementToParallelRectangleOffset gives C(x1,y1)-C(x0,y1)-C(x1,y0)+C(x0,y0),
// where C is the signed parallel corner factor. Lengths share one unit.
// InvalidInputError checks finite x0,x1 with x1>x0, then y0,y1 with y1>y0,
// then finite positive c; NoValueError means nonfinite corner arithmetic or result.
func ElementToParallelRectangleOffset[T Float](x0, x1, y0, y1, c T) (T, error) {
	if err := checkFinite("x0", x0); err != nil {
		return 0, err
	}
	if err := checkFinite("x1", x1); err != nil {
		return 0, err
	}
	if err := require(x0 < x1, "x1", "must be greater than x0"); err != nil {
		return 0, err
	}
	if err := checkFinite("y0", y0); err != nil {
		return 0, err
	}
	if err := checkFinite("y1", y1); err != nil {
		return 0, err
	}
	if err := require(y0 < y1, "y1", "must be greater than y0"); err != nil {
		return 0, err
	}
	if err := checkPositive("c", c); err != nil {
		return 0, err
	}
	return cornerSum(x0, x1, y0, y1, c, false)
}

// ElementToPerpendicularRectangleOffset gives C(y1,z1)-C(y0,z1)-C(y1,z0)+C(y0,z0),
// where C is the signed perpendicular corner factor at distance d. Lengths share one unit.
// InvalidInputError checks finite d>0, y0,y1 with y1>y0, z0>=0, z1>z0 in order;
// NoValueError means nonfinite corner arithmetic or result.
func ElementToPerpendicularRectangleOffset[T Float](d, y0, y1, z0, z1 T) (T, error) {
	if err := checkPositive("d", d); err != nil {
		return 0, err
	}
	if err := checkFinite("y0", y0); err != nil {
		return 0, err
	}
	if err := checkFinite("y1", y1); err != nil {
		return 0, err
	}
	if err := require(y0 < y1, "y1", "must be greater than y0"); err != nil {
		return 0, err
	}
	if err := checkNonNegative("z0", z0); err != nil {
		return 0, err
	}
	if err := checkFinite("z1", z1); err != nil {
		return 0, err
	}
	if err := require(z0 < z1, "z1", "must be greater than z0"); err != nil {
		return 0, err
	}
	return cornerSum(y0, y1, z0, z1, d, true)
}

func offsetParts[T Float](r, h, e T) (q, a, s T) {
	q = T(h*h) + T(e*e)
	if h > e {
		a = T(e*e) + T((h-r)*(h+r))
	} else {
		a = T(h*h) + T((e-r)*(e+r))
	}
	s = hypot(h, r-e) * hypot(h, r+e)
	return
}

// ElementToParallelDiskOffset gives (1-a/s)/2, a=h²+e²-r²,
// s=hypot(h,r-e)*hypot(h,r+e), rationalized for a>=0 and scaled before squaring.
// Lengths share one unit. InvalidInputError checks finite r>0,h>0,e>=0 in order;
// NoValueError means a nonfinite result.
func ElementToParallelDiskOffset[T Float](r, h, e T) (T, error) {
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	if err := checkFinite("e", e); err != nil {
		return 0, err
	}
	if err := require(e >= 0, "e", "must be at least 0"); err != nil {
		return 0, err
	}
	scale := max(r, h, e)
	r, h, e = r/scale, h/scale, e/scale
	_, a, s := offsetParts(r, h, e)
	if a >= 0 {
		return finiteValue(2 * r * r * h * h / (s * (s + a)))
	}
	return finiteValue((1 - a/s) * .5)
}

// ElementToParallelAnnulusOffset gives the difference of offset disk factors using
// a rationalized expression: 2*h²*(D/si)*(ai*q+ri²*ao)/(ai*so+ao*si)/so,
// with a crossing-zero form .5*D/(si+so)*(1-ai/si*ao/so+4*h²*q/si/so).
// Radii and distances are scaled by max(rOuter,h,e); D is the scaled area difference,
// q=h²+e², and a,s are the disk terms. Lengths share one unit.
// InvalidInputError checks finite r_inner>0,r_outer>r_inner,h>0,e>=0 in order;
// NoValueError means a nonfinite result.
func ElementToParallelAnnulusOffset[T Float](rInner, rOuter, h, e T) (T, error) {
	if err := checkPositive("r_inner", rInner); err != nil {
		return 0, err
	}
	if err := checkPositive("r_outer", rOuter); err != nil {
		return 0, err
	}
	if err := require(rOuter > rInner, "r_outer", "must be greater than r_inner"); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	if err := checkFinite("e", e); err != nil {
		return 0, err
	}
	if err := require(e >= 0, "e", "must be at least 0"); err != nil {
		return 0, err
	}
	scale := max(rOuter, h, e)
	ri, ro := rInner/scale, rOuter/scale
	h, e = h/scale, e/scale
	q, ai, si := offsetParts(ri, h, e)
	_, ao, so := offsetParts(ro, h, e)
	d := ((rOuter - rInner) / scale) * (ro + ri)
	if ai >= 0 && ao <= 0 {
		return finiteValue(.5 * (d / (si + so)) * ((1 - T((ai/si)*(ao/so))) + T(2*2*h*h*(q/si)/so)))
	}
	return finiteValue(2 * h * h * (d / si) * ((T(ai*q) + T(ri*ri*ao)) / (T(ai*so) + T(ao*si))) / so)
}
