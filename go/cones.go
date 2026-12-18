package viewfactor

import "math"

func checkHalfAngle[T Float](alpha T) error {
	if err := checkPositive("half_angle", alpha); err != nil {
		return err
	}
	return require(float64(alpha) < math.Pi/2, "half_angle", "must be less than pi/2 radians")
}

// ConeLateralToBase gives sin(alpha) for the lateral surface of a closed right circular cone
// seeing its base; alpha is the half angle in radians, 0 < alpha < pi/2. InvalidInputError
// names half_angle; NoValueError means a nonfinite result.
func ConeLateralToBase[T Float](halfAngle T) (T, error) {
	if err := checkHalfAngle(halfAngle); err != nil {
		return 0, err
	}
	return finiteValue(sin(halfAngle))
}

// ConeLateralToLateral gives 1-sin(alpha) by the summation rule. Domain and errors as for
// ConeLateralToBase.
func ConeLateralToLateral[T Float](halfAngle T) (T, error) {
	if err := checkHalfAngle(halfAngle); err != nil {
		return 0, err
	}
	return finiteValue(1 - sin(halfAngle))
}

// frustumParts gives the end-to-lateral factor and (rEnd+rOther)*slant.
func frustumParts[T Float](rEnd, rOther, h T) (endFactor, slantArea T, err error) {
	if err := firstInputError(
		checkPositive("r_end", rEnd), checkPositive("r_other", rOther), checkPositive("h", h),
	); err != nil {
		return 0, 0, err
	}
	toOther, err := CoaxialDisks(rEnd, rOther, h)
	if err != nil {
		return 0, 0, err
	}
	return 1 - toOther, (rEnd + rOther) * hypot(h, rEnd-rOther), nil
}

// FrustumEndToLateral gives 1-CoaxialDisks(rEnd,rOther,h) for a conical frustum seen from
// the end disk of radius rEnd. Lengths share one unit. InvalidInputError names r_end,
// r_other or h (in this order); NoValueError means a nonfinite result.
func FrustumEndToLateral[T Float](rEnd, rOther, h T) (T, error) {
	f, _, err := frustumParts(rEnd, rOther, h)
	if err != nil {
		return 0, err
	}
	return finiteValue(f)
}

// FrustumLateralToEnd gives rEnd²*FrustumEndToLateral/((rEnd+rOther)*slant) by reciprocity,
// slant=sqrt(h²+(rEnd-rOther)²). Domain and errors as for FrustumEndToLateral.
func FrustumLateralToEnd[T Float](rEnd, rOther, h T) (T, error) {
	e, lateral, err := frustumParts(rEnd, rOther, h)
	if err != nil {
		return 0, err
	}
	return finiteValue(rEnd * rEnd * e / lateral)
}

// FrustumLateralToLateral gives 1-F(lateral to end 1)-F(lateral to end 2) by the summation
// rule. Domain and errors as for FrustumEndToLateral (r1, r2 in place of rEnd, rOther).
func FrustumLateralToLateral[T Float](r1, r2, h T) (T, error) {
	e1, lateral, err := frustumParts(r1, r2, h)
	if err != nil {
		return 0, err
	}
	e2, _, err := frustumParts(r2, r1, h)
	if err != nil {
		return 0, err
	}
	return finiteValue(1 - (r1*r1*e1+r2*r2*e2)/lateral)
}
