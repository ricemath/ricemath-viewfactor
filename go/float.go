package viewfactor

import "math"

// Abs/classification are exact; sqrt is correctly rounded, including float32.
// Other wrappers may differ from Rust libm; float32 rounds float64 evaluations within fixture tolerances.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() float64 {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func hypot[T Float](x, y T) T      { return T(math.Hypot(float64(x), float64(y))) }
func atan[T Float](x T) T          { return T(math.Atan(float64(x))) }
func atan2[T Float](x, y T) T      { return T(math.Atan2(float64(x), float64(y))) }
func asin[T Float](x T) T          { return T(math.Asin(float64(x))) }
func sin[T Float](x T) T           { return T(math.Sin(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func exp_m1[T Float](x T) T        { return T(math.Expm1(float64(x))) } //revive:disable-line:var-naming Keep the Rust Float method name specified for this port.
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln_1p[T Float](x T) T         { return T(math.Log1p(float64(x))) } //revive:disable-line:var-naming Keep the Rust Float method name specified for this port.
func isNaN[T Float](x T) bool      { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool   { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func require(ok bool, name, reason string) error {
	if !ok {
		return &InvalidInputError{Name: name, Reason: reason}
	}
	return nil
}

func checkFinite[T Float](n string, v T) error { return require(isFinite(v), n, "must be finite") }

func checkNonNegative[T Float](name string, v T) error {
	if err := checkFinite(name, v); err != nil {
		return err
	}
	return require(v >= 0, name, "must be at least 0")
}

func checkPositive[T Float](name string, v T) error {
	if err := checkNonNegative(name, v); err != nil {
		return err
	}
	return require(v > 0, name, "must be greater than 0")
}

func checkFraction[T Float](name string, v T) error {
	if err := checkNonNegative(name, v); err != nil {
		return err
	}
	return require(v <= 1, name, "must be a view factor in [0, 1]")
}

func finiteValue[T Float](v T) (T, error) {
	if !isFinite(v) {
		return 0, &NoValueError{Reason: "a ratio of the inputs is outside the range of the float type"}
	}
	return v, nil
}
