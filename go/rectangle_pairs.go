package viewfactor

import "math"

// rectangleD evaluates sqrt(1+q)*atan(x/sqrt(1+q))-atan(x) without cancellation.
func rectangleD[T Float](x, p, q T) T {
	if x < T(0.25) {
		lq := ln_1p(q)
		pw, sign, total := T(x*p), T(1), T(0)
		for k := 1; k <= 24; k++ {
			e := -exp_m1(-T(k) * lq)
			total += T(sign*T(pw/T(2*k+1))) * e
			pw *= p
			sign = -sign
		}
		return total
	}
	s := sqrt(1 + q)
	u := q / (1 + s)
	w := x / (s + p)
	z := u * w
	at := T(1)
	if z > 0 {
		at = atan(z) / z
	}
	return u * (atan(x/s) - T(w*at))
}

// ParallelRectangles gives 2/(pi*X*Y)*(log1p(X²*Y²/(1+X²+Y²))/2
// + X*d(X,Y²) + Y*d(Y,X²)), where X=a/c, Y=b/c and
// d(x,q)=sqrt(1+q)*atan(x/sqrt(1+q))-atan(x), evaluated without cancellation.
// Equal opposed rectangles have side lengths a,b and separation c in one unit.
// The result is dimensionless. InvalidInputError names the first nonfinite or
// nonpositive argument in a,b,c order; NoValueError means nonfinite arithmetic.
func ParallelRectangles[T Float](a, b, c T) (T, error) {
	if err := firstInputError(checkPositive("a", a), checkPositive("b", b), checkPositive("c", c)); err != nil {
		return 0, err
	}
	x, y := a/c, b/c
	p, q := x*x, y*y
	t1 := T(0.5) * ln_1p(T(p/(T(1+p)+q))*q)
	t2, t3 := x*rectangleD(x, p, q), y*rectangleD(y, q, p)
	return finiteValue(((t1 + t2) + t3) / (x * y) * (T(2) / T(math.Pi)))
}

func rectangleLogPart[T Float](u, v, r, r2 T) T {
	x := -T(v*v) / T(T(1+T(u*u))*r2)
	if x >= T(-0.5) {
		return ln_1p(x)
	}
	return T(2*ln(u/r)) + ln_1p(T(v*v)/T(1+T(u*u)))
}

// PerpendicularRectangles gives (J+L/4)/(pi*X), X=w/l, Y=h/l,
// R=hypot(X,Y), J=X*atan(1/X)+Y*atan(1/Y)-R*atan(1/R),
// L=log(A)+X²*log(B)+Y²*log(C), A=(1+X²)*(1+Y²)/(1+X²+Y²),
// B=X²*(1+X²+Y²)/((1+X²)*R²), C=Y²*(1+X²+Y²)/((1+Y²)*R²).
// Stable equivalent forms avoid cancellation. Source width w, target height h,
// and common edge l share one length unit; the result is dimensionless.
// InvalidInputError checks finite positive w,h,l in order;
// NoValueError means nonfinite arithmetic.
func PerpendicularRectangles[T Float](w, h, l T) (T, error) {
	if err := firstInputError(checkPositive("w", w), checkPositive("h", h), checkPositive("l", l)); err != nil {
		return 0, err
	}
	x, y := w/l, h/l
	xx, yy := x*x, y*y
	r := hypot(x, y)
	r2 := xx + yy
	big, small := x, y
	if x < y {
		big, small = y, x
	}
	var j T
	if small >= 1 {
		j = T(T(x*atan(1/x))+T(y*atan(1/y))) - T(r*atan(1/r))
	} else {
		dr := T(small*small) / (big + r)
		j = T(T(T(T(math.Pi)*big*small)/((big+small)+r)-T(small*atan(small)))+T(dr*atan(r))) + T(big*atan(dr/T(1+T(r*big))))
	}
	lsum := T(ln_1p(T(xx/(T(1+xx)+yy))*yy)+T(xx*rectangleLogPart(x, y, r, r2))) + T(yy*rectangleLogPart(y, x, r, r2))
	return finiteValue((j + T(T(0.25)*lsum)) / T(T(math.Pi)*x))
}
