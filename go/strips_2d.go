package viewfactor

import "math"

// CrossedStrings gives (crossed-uncrossed)/(2*w1), a dimensionless view factor.
// All lengths share one unit. InvalidInputError checks positive finite crossed,
// uncrossed, then w1; NoValueError means a result outside [0,1] or nonfinite arithmetic.
func CrossedStrings[T Float](crossed, uncrossed, w1 T) (T, error) {
	if err := firstInputError(checkPositive("crossed", crossed), checkPositive("uncrossed", uncrossed), checkPositive("w1", w1)); err != nil {
		return 0, err
	}
	f := (crossed - uncrossed) / (2 * w1)
	if f < 0 || f > 1 {
		return 0, &NoValueError{Reason: "the crossed-strings result is outside [0, 1]"}
	}
	return finiteValue(f)
}

// ParallelStrips gives 1/(hypot(1,h/w)+h/w), a dimensionless view factor.
// Width w and gap h share one length unit. InvalidInputError checks positive
// finite w then h; NoValueError means nonfinite arithmetic.
func ParallelStrips[T Float](w, h T) (T, error) {
	if err := firstInputError(checkPositive("w", w), checkPositive("h", h)); err != nil {
		return 0, err
	}
	x := h / w
	return finiteValue(1 / (hypot(T(1), x) + x))
}

// StripsCommonEdge gives 2*v*cos(angle/2)^2/(1+v+sqrt((1-v)^2+4*v*sin(angle/2)^2)), v=w2/w1.
// Widths share one length unit; angle is in radians; the result is dimensionless.
// InvalidInputError checks positive finite w1,w2, then finite 0<angle<pi;
// NoValueError means nonfinite arithmetic.
func StripsCommonEdge[T Float](w1, w2, angle T) (T, error) {
	if err := firstInputError(checkPositive("w1", w1), checkPositive("w2", w2), checkFinite("angle", angle), require(angle > 0 && angle < fromF64[T](math.Pi), "angle", "must be greater than 0 and less than pi")); err != nil {
		return 0, err
	}
	v := w2 / w1
	half := angle * T(0.5)
	cs, sn := cos(half), sin(half)
	dv := 1 - v
	cc := sqrt(T(dv*dv) + T((4*v)*T(sn*sn)))
	return finiteValue((2 * v * T(cs*cs)) / ((1 + v) + cc))
}

// ParallelStripsOffset gives (hypot(s+w2,h)+hypot(s-w1,h)-[hypot(s,h)+hypot(s+w2-w1,h)])/(2*w1).
// Lengths share one unit; s is the signed start offset; the result is dimensionless.
// InvalidInputError checks positive finite w1,w2, finite s, then positive finite h;
// NoValueError means nonfinite arithmetic.
func ParallelStripsOffset[T Float](w1, w2, s, h T) (T, error) {
	if err := firstInputError(checkPositive("w1", w1), checkPositive("w2", w2), checkFinite("s", s), checkPositive("h", h)); err != nil {
		return 0, err
	}
	cross := hypot(s+w2, h) + hypot(s-w1, h)
	uncross := hypot(s, h) + hypot((s+w2)-w1, h)
	return finiteValue((cross - uncross) / (2 * w1))
}
