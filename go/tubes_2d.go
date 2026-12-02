package viewfactor

import "math"

// ParallelCylinders gives (atan2(1,q)-1/(x+q))/pi, x=d/(2*r), q=sqrt((x-1)*(x+1)).
// Radius r and axis separation d share one unit; the result is dimensionless.
// InvalidInputError checks positive finite r,d, then d>=2*r;
// NoValueError means nonfinite arithmetic. Touching cylinders are allowed.
func ParallelCylinders[T Float](r, d T) (T, error) {
	if err := firstInputError(checkPositive("r", r), checkPositive("d", d), require(d >= 2*r, "d", "must be at least 2 r")); err != nil {
		return 0, err
	}
	x := d / (2 * r)
	q := sqrt((x - 1) * (x + 1))
	return finiteValue((atan2(T(1), q) - 1/(x+q)) / fromF64[T](math.Pi))
}

// ConcentricCylinders gives rInner/rOuter, the dimensionless outer-to-inner view factor.
// Radii share one unit. InvalidInputError checks positive finite r_inner,r_outer,
// then r_outer>r_inner; NoValueError means nonfinite arithmetic.
func ConcentricCylinders[T Float](rInner, rOuter T) (T, error) {
	if err := firstInputError(checkPositive("r_inner", rInner), checkPositive("r_outer", rOuter), require(rOuter > rInner, "r_outer", "must be greater than r_inner")); err != nil {
		return 0, err
	}
	return finiteValue(rInner / rOuter)
}

// PlaneToTubeRow gives x*x/(1+q)+x*atan2(q,x), x=d/s, q=sqrt((1-x)*(1+x)).
// Diameter d and center pitch s share one length unit; the result is dimensionless.
// InvalidInputError checks positive finite d,s, then s>=d;
// NoValueError means nonfinite arithmetic. Touching tubes are allowed.
func PlaneToTubeRow[T Float](d, s T) (T, error) {
	if err := firstInputError(checkPositive("d", d), checkPositive("s", s), require(s >= d, "s", "must be at least d")); err != nil {
		return 0, err
	}
	x := d / s
	q := sqrt((1 - x) * (1 + x))
	return finiteValue(x*x/(1+q) + T(x*atan2(q, x)))
}

// StripToCylinder gives rho*atan2(dp,1+p1*p2)/dp, rho=r/c, pi=bi/c, dp=p2-p1.
// Radius r, strip endpoints b1,b2, and axis height c share one unit; the result is dimensionless.
// InvalidInputError checks positive finite r, finite b1,b2, b2>b1, positive finite c,
// then c>r; NoValueError means nonfinite arithmetic or coincident scaled endpoints.
func StripToCylinder[T Float](r, b1, b2, c T) (T, error) {
	if err := firstInputError(checkPositive("r", r), checkFinite("b1", b1), checkFinite("b2", b2), require(b2 > b1, "b2", "must be greater than b1"), checkPositive("c", c), require(c > r, "c", "must be greater than r")); err != nil {
		return 0, err
	}
	rho, p1, p2 := r/c, b1/c, b2/c
	dp := p2 - p1
	return finiteValue(rho * atan2(dp, 1+T(p1*p2)) / dp)
}

// ParallelCylindersUnequal gives (Lc-Lo)/(4*pi*r1), s=r1+r2, w=r2-r1,
// ds=sqrt((d-s)*(d+s)), dw=sqrt((d-w)*(d+w)), phi=atan2(w,dw),
// Lc=2*ds+s*(pi+2*atan2(s,ds)), Lo=2*dw+r1*(pi-2*phi)+r2*(pi+2*phi).
// Radii and axis separation share one length unit; the result is dimensionless.
// InvalidInputError checks positive finite r1,r2,d, then d>=r1+r2;
// NoValueError means nonfinite arithmetic. Touching cylinders are allowed.
func ParallelCylindersUnequal[T Float](r1, r2, d T) (T, error) {
	if err := firstInputError(checkPositive("r1", r1), checkPositive("r2", r2), checkPositive("d", d)); err != nil {
		return 0, err
	}
	s := r1 + r2
	if err := require(d >= s, "d", "must be at least r1 + r2"); err != nil {
		return 0, err
	}
	w := r2 - r1
	ds := sqrt((d - s) * (d + s))
	dw := sqrt((d - w) * (d + w))
	phi := atan2(w, dw)
	pi := fromF64[T](math.Pi)
	crossed := T(2*ds) + T(s*(pi+2*atan2(s, ds)))
	open := (T(2*dw) + T(r1*(pi-2*phi))) + T(r2*(pi+2*phi))
	return finiteValue((crossed - open) / (2 * 2 * pi * r1))
}
