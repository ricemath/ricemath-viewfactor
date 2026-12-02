package viewfactor

import "math"

// CylinderEndToEnd gives 2*x*x/den, x=r/h, den=1+2*x*x+sqrt(1+4*x*x).
// One length unit; InvalidInputError: positive finite r then h; NoValueError: nonfinite result.
func CylinderEndToEnd[T Float](r, h T) (T, error) { return cylinderView(r, h, 0) }

// CylinderEndToSide gives (1+sqrt(1+4*x*x))/den with CylinderEndToEnd's terms.
// One length unit; InvalidInputError: positive finite r then h; NoValueError: nonfinite result.
func CylinderEndToSide[T Float](r, h T) (T, error) { return cylinderView(r, h, 1) }

// CylinderSideToEnd gives (x/2)*CylinderEndToSide(r,h) for one end disk.
// One length unit; InvalidInputError: positive finite r then h; NoValueError: nonfinite result.
func CylinderSideToEnd[T Float](r, h T) (T, error) { return cylinderView(r, h, 2) }

// CylinderSideToSelf gives ((1+x)+(1-x)/(s+2*x))/den without cancellation.
// One length unit; InvalidInputError: positive finite r then h; NoValueError: nonfinite result.
func CylinderSideToSelf[T Float](r, h T) (T, error) { return cylinderView(r, h, 3) }

func cylinderView[T Float](r, h T, index int) (T, error) {
	if err := checkPositive("r", r); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	x := r / h
	tr := 2 * x
	s := sqrt(1 + T(tr*tr))
	den := (1 + T(2*x*x)) + s
	return finiteValue([4]T{2 * x * x / den, (1 + s) / den, (x * fromF64[T](.5)) * ((1 + s) / den), ((1 + x) + T((1/(s+2*x))*(1-x))) / den}[index])
}

func coaxialParts[T Float](ri, ro, length T) (r, f21, f22 T, err error) {
	for i, v := range [3]T{ri, ro, length} {
		if err = checkPositive([3]string{"r_inner", "r_outer", "l"}[i], v); err != nil {
			return
		}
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
	r, l := ro/ri, length/ri
	gap := (r - 1) * (r + 1)
	a, b := T(l*l)+gap, T(l*l)-gap
	d, w, pi := sqrt((T(l*l)+T((r-1)*(r-1)))*(T(l*l)+T((r+1)*(r+1)))), sqrt(gap), fromF64[T](math.Pi)
	f21 = 1/r - (atan2(2*l*w, b)-(T(d*atan2(w*d, b))+T(b*asin(1/r))-T(pi*a*.5))/(2*l))/(pi*r)
	h := l / (2 * r)
	q := sqrt(1 + T(h*h))
	f22 = 2 / pi * (pi*.5*(1+h-q) - atan2(h*r, w)/r - T(h*asin(1/r)) + T(q*atan2(h, q*w)))
	return
}

// CoaxialCylindersOuterToInner gives F21 from the finite coaxial closed form.
// Normalize R=rOuter/rInner, L=l/rInner, g=R²-1, A=L²+g, B=L²-g,
// D=sqrt((L²+(R-1)²)*(L²+(R+1)²)), w=sqrt(g):
// F21=1/R-[atan2(2*L*w,B)-(D*atan2(w*D,B)+B*asin(1/R)-pi*A/2)/(2*L)]/(pi*R).
// One unit; InvalidInputError: finite positive r_inner, r_outer, l, then radii order; NoValueError: nonfinite ratios/results.
func CoaxialCylindersOuterToInner[T Float](ri, ro, l T) (T, error) { return coaxView(ri, ro, l, 0) }

// CoaxialCylindersInnerToOuter gives (rOuter/rInner)*F21 by reciprocity.
// One unit; InvalidInputError: finite positive r_inner, r_outer, l, then radii order; NoValueError: nonfinite ratios/results.
func CoaxialCylindersInnerToOuter[T Float](ri, ro, l T) (T, error) { return coaxView(ri, ro, l, 1) }

// CoaxialCylindersOuterToSelf gives 2/pi*(pi/2*(1+h-q)-atan2(h*R,w)/R
// -h*asin(1/R)+q*atan2(h,q*w)), h=L/(2*R), q=sqrt(1+h²), w=sqrt(R²-1).
// One unit; InvalidInputError: finite positive r_inner, r_outer, l, then radii order; NoValueError: nonfinite ratios/results.
func CoaxialCylindersOuterToSelf[T Float](ri, ro, l T) (T, error) { return coaxView(ri, ro, l, 2) }

// CoaxialCylindersOuterToEnd gives (1-F21-F22)/2 for one annular end.
// One unit; InvalidInputError: finite positive r_inner, r_outer, l, then radii order; NoValueError: nonfinite ratios/results.
func CoaxialCylindersOuterToEnd[T Float](ri, ro, l T) (T, error) { return coaxView(ri, ro, l, 3) }

func coaxView[T Float](ri, ro, l T, index int) (T, error) {
	r, a, b, err := coaxialParts(ri, ro, l)
	if err != nil {
		return 0, err
	}
	return finiteValue([4]T{a, r * a, b, (1 - a - b) * .5}[index])
}
