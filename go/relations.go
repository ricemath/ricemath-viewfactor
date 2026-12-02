package viewfactor

// Reciprocity returns dimensionless F21 = f12*(a1/a2), with areas in the same
// squared length unit (cross-section lengths in 2D). Rounding excess up to 2 eps
// returns 1. InvalidInputError checks f12 in [0,1], then positive finite a1, a2.
// NoValueError means the reverse factor exceeds 1 + 2 eps, including overflow.
func Reciprocity[T Float](f12 T, a1 T, a2 T) (T, error) {
	if err := relationInputs([]T{f12, a1, a2}, []string{"f12", "a1", "a2"}, []func(string, T) error{checkFraction[T], checkPositive[T], checkPositive[T]}); err != nil {
		return 0, err
	}
	if f12 <= 0 {
		return 0, nil
	}
	r := T(f12 * (a1 / a2))
	if r <= 1 {
		return r, nil
	}
	if r <= 1+T(2)*T(epsilon[T]()) {
		return 1, nil
	}
	return 0, &NoValueError{Reason: "the reciprocity result is greater than 1"}
}

// SummationRemainder returns dimensionless 1-sum(known), summing in slice order.
// Empty input returns 1; rounding excess up to len(known)*eps returns 0.
// InvalidInputError names known for nonfinite items or items outside [0,1].
// NoValueError means the sum exceeds 1 by more than the rounding tolerance.
func SummationRemainder[T Float](known []T) (T, error) {
	var sum, tol T
	for _, f := range known {
		if err := checkFraction("known", f); err != nil {
			return 0, err
		}
		sum += f
		tol += T(epsilon[T]())
	}
	r := 1 - sum
	if r >= 0 {
		return r, nil
	}
	if r >= -tol {
		return 0, nil
	}
	return 0, &NoValueError{Reason: "the known view factors sum to more than 1"}
}

// TwoSurfaceExchange returns dimensionless 1/((1-e1)/e1+1/f12+(1-e2)/e2*(a1/a2)).
// Heat transfer is sigma*a1*F*(T1^4-T2^4); areas use one squared length unit.
// InvalidInputError checks e1, e2, a1, a2, f12 in order: emissivities and f12
// must be finite in (0,1], areas positive finite. NoValueError means F21 > 1
// or nonfinite arithmetic.
func TwoSurfaceExchange[T Float](e1 T, e2 T, a1 T, a2 T, f12 T) (T, error) {
	ratio, err := exchangeInputs(e1, e2, a1, a2, f12)
	if err != nil {
		return 0, err
	}
	return finiteValue(1 / ((1-e1)/e1 + 1/f12 + T((1-e2)/e2*ratio)))
}

// ReradiatingExchange returns the dimensionless gray exchange factor with an
// adiabatic third surface: space=f12+(1-f12)*(1-F21)/((1-f12)*a1/a2+1-F21),
// F=1/((1-e1)/e1+1/space+(1-e2)/e2*(a1/a2)); absent paths contribute zero.
// Heat transfer is sigma*a1*F*(T1^4-T2^4); areas use one squared length unit.
// InvalidInputError checks e1, e2, a1, a2, f12 in order, as TwoSurfaceExchange.
// NoValueError means F21 > 1 or nonfinite arithmetic.
func ReradiatingExchange[T Float](e1 T, e2 T, a1 T, a2 T, f12 T) (T, error) {
	ratio, err := exchangeInputs(e1, e2, a1, a2, f12)
	if err != nil {
		return 0, err
	}
	left, right := 1-f12, 1-T(f12*ratio)
	space := f12
	if left > 0 && right > 0 {
		space = f12 + T(left*right)/(T(left*ratio)+right)
	}
	return finiteValue(1 / ((1-e1)/e1 + 1/space + T((1-e2)/e2*ratio)))
}

// ShieldedPlatesExchange returns dimensionless 1/(1/e1+1/e2-1+shields*(2/eShield-1))
// for infinite parallel gray plates and identical adiabatic shields.
// Multiply by sigma*area*(T1^4-T2^4) for heat transfer in consistent units.
// InvalidInputError checks e1, e2, e_shield in (0,1], even with zero shields.
// NoValueError means nonfinite arithmetic.
func ShieldedPlatesExchange[T Float](e1 T, e2 T, eShield T, shields uint32) (T, error) {
	if err := relationInputs([]T{e1, e2, eShield}, []string{"e1", "e2", "e_shield"}, nil); err != nil {
		return 0, err
	}
	var extra T
	if shields != 0 {
		extra = T(shields) * (2/eShield - 1)
	}
	return finiteValue(1 / (1/e1 + 1/e2 - 1 + extra))
}

func checkEmissivity[T Float](name string, e T) error {
	if err := checkPositive(name, e); err != nil {
		return err
	}
	return require(e <= 1, name, "must be at most 1")
}

// relationInputs checks in argument order; nil checks means all emissivities.
func relationInputs[T Float](values []T, names []string, checks []func(string, T) error) error {
	for i, value := range values {
		check := checkEmissivity[T]
		if checks != nil {
			check = checks[i]
		}
		if err := check(names[i], value); err != nil {
			return err
		}
	}
	return nil
}

func exchangeInputs[T Float](e1, e2, a1, a2, f12 T) (T, error) {
	if err := relationInputs([]T{e1, e2, a1, a2, f12}, []string{"e1", "e2", "a1", "a2", "f12"}, []func(string, T) error{checkEmissivity[T], checkEmissivity[T], checkPositive[T], checkPositive[T], checkEmissivity[T]}); err != nil {
		return 0, err
	}
	ratio, err := finiteValue(a1 / a2)
	if err != nil {
		return 0, err
	}
	if T(f12*ratio) > 1 {
		return 0, &NoValueError{Reason: "the reciprocity result is greater than 1"}
	}
	return ratio, nil
}

// GrayEnclosureHeatFlows solves J_i-(1-e_i)*sum(F_ij*J_j)=e_i*eb_i,
// then writes net outward q_i=area_i*(J_i-sum(F_ij*J_j)). Areas use one squared
// length unit, eb power per area, and q power. f is row-major, dimensionless;
// row sums must be within 2^-10 of 1. Reciprocity is the caller’s responsibility.
// work needs at least n*(n+1) entries; q exactly n. Work holds the augmented
// matrix and solved radiosities. work and q must not overlap each other or inputs.
// InvalidInputError checks n, f, area, emissivity, eb, work, q in order.
// NoValueError means a zero pivot or nonfinite radiosity or heat flow.
func GrayEnclosureHeatFlows[T Float](n int, f []T, area []T, emissivity []T, eb []T, work []T, q []T) error {
	if err := enclosureInputs(n, f, area, emissivity, eb, len(work), len(q)); err != nil {
		return err
	}
	width := n + 1
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			var identity T
			if i == j {
				identity = 1
			}
			work[i*width+j] = identity - T((1-emissivity[i])*f[i*n+j])
		}
		work[i*width+n] = emissivity[i] * eb[i]
	}
	if err := solveRadiosity(n, width, work); err != nil {
		return err
	}
	for i := 0; i < n; i++ {
		var irradiation T
		for j := 0; j < n; j++ {
			irradiation += T(f[i*n+j] * work[j*width+n])
		}
		value, err := finiteValue(area[i] * (work[i*width+n] - irradiation))
		if err != nil {
			return err
		}
		q[i] = value
	}
	return nil
}

func enclosureInputs[T Float](n int, f, area, emissivity, eb []T, workLen, qLen int) error {
	if err := require(n >= 1, "n", "must be at least 1"); err != nil {
		return err
	}
	maxInt := int(^uint(0) >> 1)
	if err := require(n <= maxInt/n && n*n == len(f), "f", "needs n*n entries"); err != nil {
		return err
	}
	if err := enclosureFactors(n, f); err != nil {
		return err
	}
	for _, input := range []struct {
		name   string
		values []T
		check  func(string, T) error
	}{
		{"area", area, checkPositive[T]},
		{"emissivity", emissivity, checkEmissivity[T]},
		{"eb", eb, checkNonNegative[T]},
	} {
		if err := require(len(input.values) == n, input.name, "must have n entries"); err != nil {
			return err
		}
		for _, value := range input.values {
			if err := input.check(input.name, value); err != nil {
				return err
			}
		}
	}
	if err := require(n < maxInt && n <= maxInt/(n+1) && workLen >= n*(n+1), "work", "needs n*(n+1) entries"); err != nil {
		return err
	}
	return require(qLen == n, "q", "must have n entries")
}

func enclosureFactors[T Float](n int, f []T) error {
	for i := 0; i < n; i++ {
		var sum T
		for _, value := range f[i*n : (i+1)*n] {
			if err := checkFraction("f", value); err != nil {
				return err
			}
			sum += value
		}
		if err := require(abs(sum-1) <= T(1.0/1024), "f", "row must sum to 1"); err != nil {
			return err
		}
	}
	return nil
}

func solveRadiosity[T Float](n, width int, work []T) error {
	for k := 0; k < n; k++ {
		pivot := k
		for i := k + 1; i < n; i++ {
			if abs(work[i*width+k]) > abs(work[pivot*width+k]) {
				pivot = i
			}
		}
		for j := 0; j < width; j++ {
			work[k*width+j], work[pivot*width+j] = work[pivot*width+j], work[k*width+j]
		}
		diagonal := work[k*width+k]
		if diagonal == 0 {
			return &NoValueError{Reason: "zero pivot"}
		}
		for i := k + 1; i < n; i++ {
			multiplier := work[i*width+k] / diagonal
			work[i*width+k] = 0
			for j := k + 1; j < width; j++ {
				work[i*width+j] -= T(multiplier * work[k*width+j])
			}
		}
	}
	for i := n - 1; i >= 0; i-- {
		rhs := work[i*width+n]
		for j := i + 1; j < n; j++ {
			rhs -= T(work[i*width+j] * work[j*width+n])
		}
		value, err := finiteValue(rhs / work[i*width+i])
		if err != nil {
			return err
		}
		work[i*width+n] = value
	}
	return nil
}
