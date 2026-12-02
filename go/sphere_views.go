package viewfactor

import "math"

// SphereToCoaxialDisk gives x²/(s*(1+s))/2, x=r/h, s=sqrt(1+x²).
// Lengths share one unit; h is measured from the sphere center to the clear disk plane.
// InvalidInputError checks finite positive r then h; NoValueError means nonfinite arithmetic.
func SphereToCoaxialDisk[T Float](r, h T) (T, error) {
	if err := firstInputError(checkPositive("r", r), checkPositive("h", h)); err != nil {
		return 0, err
	}
	x := r / h
	s := sqrt(1 + T(x*x))
	return finiteValue(x * x / (s * (1 + s)) * T(0.5))
}

// SphereToRectangleCorner gives atan(X*Y/sqrt(1+X²+Y²))/(4*pi), X=a/h, Y=b/h.
// Lengths share one unit; the sphere center projects onto a corner of the clear target plane.
// InvalidInputError checks finite positive a,b,h in order; NoValueError means nonfinite arithmetic.
func SphereToRectangleCorner[T Float](a, b, h T) (T, error) {
	if err := firstInputError(checkPositive("a", a), checkPositive("b", b), checkPositive("h", h)); err != nil {
		return 0, err
	}
	return sphereCorner(a, b, h)
}

func sphereCorner[T Float](x, y, h T) (T, error) {
	x, y = x/h, y/h
	s := sqrt((1 + T(x*x)) + T(y*y))
	return finiteValue(atan((x*y)/s) / (4 * fromF64[T](math.Pi)))
}

// ConcentricSpheres gives (rInner/rOuter)² from the outer sphere to the inner sphere.
// Radii share one unit. InvalidInputError checks finite positive r_inner then r_outer,
// then requires r_outer > r_inner; NoValueError means nonfinite arithmetic.
func ConcentricSpheres[T Float](rInner, rOuter T) (T, error) {
	if err := firstInputError(checkPositive("r_inner", rInner), checkPositive("r_outer", rOuter), require(rOuter > rInner, "r_outer", "must be greater than r_inner")); err != nil {
		return 0, err
	}
	ratio := rInner / rOuter
	return finiteValue(ratio * ratio)
}

// SphereToParallelRectangleOffset gives C(x1,y1)-C(x0,y1)-C(x1,y0)+C(x0,y0),
// C(x,y)=atan((x/h)*(y/h)/sqrt(1+(x/h)²+(y/h)²))/(4*pi).
// Bounds and h share one unit; h is the center-to-plane distance to a clear target.
// InvalidInputError checks finite x0,x1, their order, finite y0,y1, their order, then
// positive finite h; NoValueError means nonfinite corner or result arithmetic.
func SphereToParallelRectangleOffset[T Float](x0, x1, y0, y1, h T) (T, error) {
	if err := firstInputError(checkFinite("x0", x0), checkFinite("x1", x1), require(x0 < x1, "x1", "must be greater than x0"), checkFinite("y0", y0), checkFinite("y1", y1), require(y0 < y1, "y1", "must be greater than y0"), checkPositive("h", h)); err != nil {
		return 0, err
	}
	c11, err := sphereCorner(x1, y1, h)
	if err != nil {
		return 0, err
	}
	c01, err := sphereCorner(x0, y1, h)
	if err != nil {
		return 0, err
	}
	c10, err := sphereCorner(x1, y0, h)
	if err != nil {
		return 0, err
	}
	c00, err := sphereCorner(x0, y0, h)
	if err != nil {
		return 0, err
	}
	return finiteValue(c11 - c01 - c10 + c00)
}

// SphereToCoaxialAnnulus gives h*(ro-ri)*(ro+ri)/(2*si*so*(si+so)),
// after scaling lengths by max(h,rOuter), with si=hypot(h,ri), so=hypot(h,ro).
// Lengths share one unit; h is the center-to-plane distance to a clear target.
// InvalidInputError checks finite nonnegative r_inner, positive r_outer, their order,
// then positive finite h; NoValueError means nonfinite arithmetic.
func SphereToCoaxialAnnulus[T Float](rInner, rOuter, h T) (T, error) {
	if err := firstInputError(checkNonNegative("r_inner", rInner), checkPositive("r_outer", rOuter), require(rOuter > rInner, "r_outer", "must be greater than r_inner"), checkPositive("h", h)); err != nil {
		return 0, err
	}
	scale := rOuter
	if h > rOuter {
		scale = h
	}
	ri, ro, hs := rInner/scale, rOuter/scale, h/scale
	si, so := hypot(hs, ri), hypot(hs, ro)
	return finiteValue(hs * ((rOuter - rInner) / scale) * (ro + ri) / (2 * si * so * (si + so)))
}

func sphereDot[T Float](a, b [3]T) T {
	return (T(a[0]*b[0]) + T(a[1]*b[1])) + T(a[2]*b[2])
}

func sphereNormalize[T Float](p [3]T) [3]T {
	var scale T
	for _, v := range p {
		if abs(v) > scale {
			scale = abs(v)
		}
	}
	for i, v := range p {
		if scale == 0 {
			p[i] = 0
		} else {
			p[i] = v / scale
		}
	}
	return p
}

// SphereToTriangle gives atan2(abs(a dot (b cross c)),
// |a|*|b|*|c|+dot(a,b)*|c|+dot(a,c)*|b|+dot(b,c)*|a|)/(2*pi).
// Vertices share one length unit and are scaled individually before arithmetic;
// the sphere center is the origin and must be clear of the triangle plane.
// InvalidInputError names the first nonfinite p0,p1,p2, or p0 for a zero triple product.
// NoValueError means nonfinite arithmetic.
func SphereToTriangle[T Float](p0, p1, p2 [3]T) (T, error) {
	for i, p := range [3][3]T{p0, p1, p2} {
		for _, v := range p {
			if err := checkFinite([3]string{"p0", "p1", "p2"}[i], v); err != nil {
				return 0, err
			}
		}
	}
	a, b, c := sphereNormalize(p0), sphereNormalize(p1), sphereNormalize(p2)
	cross := [3]T{T(b[1]*c[2]) - T(b[2]*c[1]), T(b[2]*c[0]) - T(b[0]*c[2]), T(b[0]*c[1]) - T(b[1]*c[0])}
	triple := abs(sphereDot(a, cross))
	if err := require(triple > 0, "p0", "plane passes through center"); err != nil {
		return 0, err
	}
	norm := func(p [3]T) T { return hypot(hypot(p[0], p[1]), p[2]) }
	na, nb, nc := norm(a), norm(b), norm(c)
	denominator := ((T(na*nb*nc) + T(sphereDot(a, b)*nc)) + T(sphereDot(a, c)*nb)) + T(sphereDot(b, c)*na)
	return finiteValue(atan2(triple, denominator) / (2 * fromF64[T](math.Pi)))
}
