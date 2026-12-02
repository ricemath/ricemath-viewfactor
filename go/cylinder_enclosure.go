package viewfactor

import "math"

func commonParts[T Float](r, h T) (x, s, den T, err error) {
	if err = checkPositive("r", r); err != nil {
		return
	}
	if err = checkPositive("h", h); err != nil {
		return
	}
	x = r / h
	tr := 2 * x
	s = sqrt(1 + T(tr*tr))
	den = (1 + T(2*x*x)) + s
	return
}

// CylinderEndToEnd gives 2*x*x/den, x=r/h, den=1+2*x*x+sqrt(1+4*x*x).
// Lengths share one unit. InvalidInputError checks r then h for finite positive
// values; NoValueError reports a nonfinite result.
func CylinderEndToEnd[T Float](r, h T) (T, error) {
	x, _, d, e := commonParts(r, h)
	if e != nil {
		return 0, e
	}
	return finiteValue(2 * x * x / d)
}

// CylinderEndToSide gives (1+sqrt(1+4*x*x))/den, using CylinderEndToEnd's terms.
// Lengths share one unit. InvalidInputError checks r then h for finite positive
// values; NoValueError reports a nonfinite result.
func CylinderEndToSide[T Float](r, h T) (T, error) {
	_, s, d, e := commonParts(r, h)
	if e != nil {
		return 0, e
	}
	return finiteValue((1 + s) / d)
}

// CylinderSideToEnd gives (x/2)*CylinderEndToSide(r,h), for one end disk.
// Lengths share one unit. InvalidInputError checks r then h for finite positive
// values; NoValueError reports a nonfinite result.
func CylinderSideToEnd[T Float](r, h T) (T, error) {
	x, s, d, e := commonParts(r, h)
	if e != nil {
		return 0, e
	}
	return finiteValue((x * fromF64[T](.5)) * ((1 + s) / d))
}

// CylinderSideToSelf gives ((1+x)+(1-x)/(s+2*x))/den without cancellation.
// Lengths share one unit. InvalidInputError checks r then h for finite positive
// values; NoValueError reports a nonfinite result.
func CylinderSideToSelf[T Float](r, h T) (T, error) {
	x, s, d, e := commonParts(r, h)
	if e != nil {
		return 0, e
	}
	delta := 1 / (s + 2*x)
	return finiteValue(((1 + x) + T(delta*(1-x))) / d)
}

func coaxialParts[T Float](ri, ro, length T) (r, f21, f22 T, err error) {
	if err = checkPositive("r_inner", ri); err != nil {
		return
	}
	if err = checkPositive("r_outer", ro); err != nil {
		return
	}
	if err = checkPositive("l", length); err != nil {
		return
	}
	if err = require(ro > ri, "r_outer", "must be greater than r_inner"); err != nil {
		return
	}
	if _, err = finiteValue(ro / ri); err != nil {
		return
	}
	if _, err = finiteValue(length / ri); err != nil {
		return
	}
	if is32[T]() {
		a, b, c, e := coaxialParts(float64(ri), float64(ro), float64(length))
		return T(a), T(b), T(c), e
	}
	r = ro / ri
	l := length / ri
	gap := (r - 1) * (r + 1)
	a := T(l*l) + gap
	b := T(l*l) - gap
	d := sqrt((T(l*l) + T((r-1)*(r-1))) * (T(l*l) + T((r+1)*(r+1))))
	w := sqrt(gap)
	pi := fromF64[T](math.Pi)
	f21 = 1/r - (atan2(2*l*w, b)-(T(d*atan2(w*d, b))+T(b*asin(1/r))-pi*a*.5)/(2*l))/(pi*r)
	h := l / (2 * r)
	q := sqrt(1 + T(h*h))
	f22 = 2 / pi * (pi*.5*(1+h-q) - atan2(h*r, w)/r - h*asin(1/r) + T(q*atan2(h, q*w)))
	return
}

// CoaxialCylindersOuterToInner gives F21 from the finite coaxial closed form.
// Normalize R=rOuter/rInner, L=l/rInner, g=R²-1, A=L²+g, B=L²-g,
// D=sqrt((L²+(R-1)²)*(L²+(R+1)²)), w=sqrt(g):
// F21=1/R-[atan2(2*L*w,B)-(D*atan2(w*D,B)+B*asin(1/R)-pi*A/2)/(2*L)]/(pi*R).
// Lengths share one unit. InvalidInputError checks positive finite r_inner,
// r_outer, l, then r_outer>r_inner; NoValueError reports nonfinite ratios/results.
func CoaxialCylindersOuterToInner[T Float](rInner, rOuter, l T) (T, error) {
	_, f, _, e := coaxialParts(rInner, rOuter, l)
	if e != nil {
		return 0, e
	}
	return finiteValue(f)
}

// CoaxialCylindersInnerToOuter gives (rOuter/rInner)*F21 by reciprocity.
// Lengths share one unit. InvalidInputError checks positive finite r_inner,
// r_outer, l, then r_outer>r_inner; NoValueError reports nonfinite ratios/results.
func CoaxialCylindersInnerToOuter[T Float](rInner, rOuter, l T) (T, error) {
	r, f, _, e := coaxialParts(rInner, rOuter, l)
	if e != nil {
		return 0, e
	}
	return finiteValue(r * f)
}

// CoaxialCylindersOuterToSelf gives 2/pi*(pi/2*(1+h-q)-atan2(h*R,w)/R
// -h*asin(1/R)+q*atan2(h,q*w)), h=L/(2*R), q=sqrt(1+h²), w=sqrt(R²-1).
// Lengths share one unit. InvalidInputError checks positive finite r_inner,
// r_outer, l, then r_outer>r_inner; NoValueError reports nonfinite ratios/results.
func CoaxialCylindersOuterToSelf[T Float](rInner, rOuter, l T) (T, error) {
	_, _, f, e := coaxialParts(rInner, rOuter, l)
	if e != nil {
		return 0, e
	}
	return finiteValue(f)
}

// CoaxialCylindersOuterToEnd gives (1-F21-F22)/2 for one annular end.
// Lengths share one unit. InvalidInputError checks positive finite r_inner,
// r_outer, l, then r_outer>r_inner; NoValueError reports nonfinite ratios/results.
func CoaxialCylindersOuterToEnd[T Float](rInner, rOuter, l T) (T, error) {
	_, a, b, e := coaxialParts(rInner, rOuter, l)
	if e != nil {
		return 0, e
	}
	return finiteValue((1 - a - b) * .5)
}
