package viewfactor

func disk[T Float](r1, r2, h T) T {
	x1, x2 := r1/h, r2/h
	dm, sp := x1-x2, x1+x2
	root := T(sqrt(1+T(dm*dm)) * sqrt(1+T(sp*sp)))
	return 2 * x2 * x2 / (((1 + T(x1*x1)) + T(x2*x2)) + root)
}

// CoaxialDisks gives 2*R2²/(1+R1²+R2²+sqrt(1+(R1-R2)²)*sqrt(1+(R1+R2)²)), R=r/h.
// Lengths share one unit. InvalidInputError names the first nonpositive or nonfinite
// argument (r1, r2, h); NoValueError means a nonfinite result.
func CoaxialDisks[T Float](r1, r2, h T) (T, error) {
	if err := checkPositive("r1", r1); err != nil {
		return 0, err
	}
	if err := checkPositive("r2", r2); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	return finiteValue(disk(r1, r2, h))
}

// DiskToCoaxialAnnulus gives disk(r1,rOuter,h)-disk(r1,rInner,h), omitting a zero inner disk.
// Lengths share one unit. InvalidInputError checks r1>0, r_inner>=0,
// r_outer>r_inner and >0, then h>0, all finite; NoValueError means a nonfinite result.
func DiskToCoaxialAnnulus[T Float](r1, rInner, rOuter, h T) (T, error) {
	if err := checkPositive("r1", r1); err != nil {
		return 0, err
	}
	if err := checkNonNegative("r_inner", rInner); err != nil {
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
	var inner T
	if rInner > 0 {
		inner = disk(r1, rInner, h)
	}
	return finiteValue(disk(r1, rOuter, h) - inner)
}

// AnnulusToCoaxialDisk gives (rOuter²*disk(rOuter,r2,h)-rInner²*disk(rInner,r2,h))/((rOuter-rInner)*(rOuter+rInner)).
// Lengths share one unit; the zero inner term is omitted. InvalidInputError checks
// finite r_inner>=0, r_outer>r_inner and >0, r2>0, h>0 in order;
// NoValueError means a nonfinite result. Thin source annuli lose precision.
func AnnulusToCoaxialDisk[T Float](rInner, rOuter, r2, h T) (T, error) {
	if err := checkNonNegative("r_inner", rInner); err != nil {
		return 0, err
	}
	if err := checkPositive("r_outer", rOuter); err != nil {
		return 0, err
	}
	if err := require(rOuter > rInner, "r_outer", "must be greater than r_inner"); err != nil {
		return 0, err
	}
	if err := checkPositive("r2", r2); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	var inner T
	if rInner > 0 {
		inner = T(rInner * rInner * disk(rInner, r2, h))
	}
	return finiteValue((T(rOuter*rOuter*disk(rOuter, r2, h)) - inner) / ((rOuter - rInner) * (rOuter + rInner)))
}

// AnnulusToCoaxialAnnulus gives (r1Outer²*G(r1Outer)-r1Inner²*G(r1Inner))/((r1Outer-r1Inner)*(r1Outer+r1Inner)),
// where G(r)=DiskToCoaxialAnnulus(r,r2Inner,r2Outer,h); a zero inner source is omitted.
// Lengths share one unit. InvalidInputError checks finite source radii, then target
// radii (0<=inner<outer), then h>0; NoValueError means a nonfinite result.
func AnnulusToCoaxialAnnulus[T Float](r1Inner, r1Outer, r2Inner, r2Outer, h T) (T, error) {
	if err := checkNonNegative("r1_inner", r1Inner); err != nil {
		return 0, err
	}
	if err := checkPositive("r1_outer", r1Outer); err != nil {
		return 0, err
	}
	if err := require(r1Outer > r1Inner, "r1_outer", "must be greater than r1_inner"); err != nil {
		return 0, err
	}
	if err := checkNonNegative("r2_inner", r2Inner); err != nil {
		return 0, err
	}
	if err := checkPositive("r2_outer", r2Outer); err != nil {
		return 0, err
	}
	if err := require(r2Outer > r2Inner, "r2_outer", "must be greater than r2_inner"); err != nil {
		return 0, err
	}
	if err := checkPositive("h", h); err != nil {
		return 0, err
	}
	var inner T
	if r1Inner > 0 {
		v, err := DiskToCoaxialAnnulus(r1Inner, r2Inner, r2Outer, h)
		if err != nil {
			return 0, err
		}
		inner = T(r1Inner * r1Inner * v)
	}
	outer, err := DiskToCoaxialAnnulus(r1Outer, r2Inner, r2Outer, h)
	if err != nil {
		return 0, err
	}
	return finiteValue((T(r1Outer*r1Outer*outer) - inner) / ((r1Outer - r1Inner) * (r1Outer + r1Inner)))
}
