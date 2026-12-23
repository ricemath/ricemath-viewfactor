package viewfactor

import "math"

// Disk-pair and relation functions: U and Propagate forms. The derivative code follows the
// closed forms of the plain functions; an annulus with an inner radius of 0 has no inner term.

// annulusDual is the disk r1 to the annulus (rInner, rOuter) with derivatives.
func annulusDual(r1, rInner, rOuter, h dual) dual {
	inner := dualSpace(len(h.g)).c(0)
	if rInner.v > 0 {
		inner = diskDual(r1, rInner, h)
	}
	return diskDual(r1, rOuter, h).sub(inner)
}

// annulusToDual is the annulus (aI, aO) to the annulus (bI, bO) at distance h, as the
// annulus-to-disk form when bI is absent.
func annulusAnnulusDual(aI, aO, bI, bO, h dual) dual {
	n := dualSpace(len(h.g))
	inner := n.c(0)
	if aI.v > 0 {
		inner = aI.mul(aI).mul(annulusDual(aI, bI, bO, h))
	}
	return aO.mul(aO).mul(annulusDual(aO, bI, bO, h)).sub(inner).quo(aO.sub(aI).mul(aO.add(aI)))
}

func diskVars(x []float64) []dual {
	n := dualSpace(len(x))
	v := make([]dual, len(x))
	for i := range x {
		v[i] = n.x(x[i], i)
	}
	return v
}

var (
	kDiskToAnnulus = kernel{[]string{"r1", "r_inner", "r_outer", "h"}, func(x []float64) []float64 {
		v := diskVars(x)
		return annulusDual(v[0], v[1], v[2], v[3]).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, inf}, {0, x[2]}, {x[1], inf}, {0, inf}}
	}}
	kAnnulusToDisk = kernel{[]string{"r_inner", "r_outer", "r2", "h"}, func(x []float64) []float64 {
		v := diskVars(x)
		n := dualSpace(4)
		inner := n.c(0)
		if v[0].v > 0 {
			inner = v[0].mul(v[0]).mul(diskDual(v[0], v[2], v[3]))
		}
		return v[1].mul(v[1]).mul(diskDual(v[1], v[2], v[3])).sub(inner).quo(v[1].sub(v[0]).mul(v[1].add(v[0]))).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, x[1]}, {x[0], inf}, {0, inf}, {0, inf}}
	}}
	kAnnulusToAnnulus = kernel{[]string{"r1_inner", "r1_outer", "r2_inner", "r2_outer", "h"}, func(x []float64) []float64 {
		v := diskVars(x)
		return annulusAnnulusDual(v[0], v[1], v[2], v[3], v[4]).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		return [][2]float64{{0, x[1]}, {x[0], inf}, {0, x[3]}, {x[2], inf}, {0, inf}}
	}}
	kReciprocity = kernel{[]string{"f12", "a1", "a2"}, func(x []float64) []float64 {
		v := diskVars(x)
		return v[0].mul(v[1].quo(v[2])).g
	}, func(x []float64) [][2]float64 {
		inf := math.Inf(1)
		hi := inf
		if x[0] > 0 {
			hi = x[2] / x[0]
		}
		return [][2]float64{{0, math.Min(x[2]/x[1], 1)}, {0, hi}, {x[1] * x[0], inf}}
	}}
	kTwoSurface = kernel{[]string{"e1", "e2", "a1", "a2", "f12"}, func(x []float64) []float64 {
		v := diskVars(x)
		one := dualSpace(5).c(1)
		return one.quo(one.sub(v[0]).quo(v[0]).add(one.quo(v[4])).add(one.sub(v[1]).quo(v[1]).mul(v[2].quo(v[3])))).g
	}, exchangeLimits}
	kReradiating = kernel{[]string{"e1", "e2", "a1", "a2", "f12"}, func(x []float64) []float64 {
		v := diskVars(x)
		one := dualSpace(5).c(1)
		ratio := v[2].quo(v[3])
		left := one.sub(v[4])
		right := one.sub(v[4].mul(ratio))
		den := left.mul(ratio).add(right)
		space := v[4]
		if den.v > 0 {
			space = v[4].add(left.mul(right).quo(den))
		}
		return one.quo(one.sub(v[0]).quo(v[0]).add(one.quo(space)).add(one.sub(v[1]).quo(v[1]).mul(ratio))).g
	}, exchangeLimits}
)

func exchangeLimits(x []float64) [][2]float64 {
	inf := math.Inf(1)
	return [][2]float64{{0, 1}, {0, 1}, {0, x[3] / x[4]}, {x[2] * x[4], inf}, {0, math.Min(x[3]/x[2], 1)}}
}

// DiskToCoaxialAnnulusU is DiskToCoaxialAnnulus with uncertain inputs.
func DiskToCoaxialAnnulusU[T Float](r1, rInner, rOuter, h Measured[T]) (Result[T], error) {
	return uncertainU(kDiskToAnnulus, in4(DiskToCoaxialAnnulus[T]), r1, rInner, rOuter, h)
}

// DiskToCoaxialAnnulusPropagate is the slice form of DiskToCoaxialAnnulusU.
func DiskToCoaxialAnnulusPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kDiskToAnnulus, in4(DiskToCoaxialAnnulus[T]), x, u, corr)
}

// AnnulusToCoaxialDiskU is AnnulusToCoaxialDisk with uncertain inputs.
func AnnulusToCoaxialDiskU[T Float](rInner, rOuter, r2, h Measured[T]) (Result[T], error) {
	return uncertainU(kAnnulusToDisk, in4(AnnulusToCoaxialDisk[T]), rInner, rOuter, r2, h)
}

// AnnulusToCoaxialDiskPropagate is the slice form of AnnulusToCoaxialDiskU.
func AnnulusToCoaxialDiskPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kAnnulusToDisk, in4(AnnulusToCoaxialDisk[T]), x, u, corr)
}

func annulusAnnulusPlain[T Float](x []T) (T, error) {
	return AnnulusToCoaxialAnnulus(x[0], x[1], x[2], x[3], x[4])
}

// AnnulusToCoaxialAnnulusU is AnnulusToCoaxialAnnulus with uncertain inputs.
func AnnulusToCoaxialAnnulusU[T Float](r1Inner, r1Outer, r2Inner, r2Outer, h Measured[T]) (Result[T], error) {
	return uncertainU(kAnnulusToAnnulus, annulusAnnulusPlain[T], r1Inner, r1Outer, r2Inner, r2Outer, h)
}

// AnnulusToCoaxialAnnulusPropagate is the slice form of AnnulusToCoaxialAnnulusU.
func AnnulusToCoaxialAnnulusPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kAnnulusToAnnulus, annulusAnnulusPlain[T], x, u, corr)
}

// ReciprocityU is Reciprocity with uncertain inputs.
func ReciprocityU[T Float](f12, a1, a2 Measured[T]) (Result[T], error) {
	return uncertainU(kReciprocity, in3(Reciprocity[T]), f12, a1, a2)
}

// ReciprocityPropagate is the slice form of ReciprocityU.
func ReciprocityPropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kReciprocity, in3(Reciprocity[T]), x, u, corr)
}

func fiveInputs[T Float](f func(e1, e2, a1, a2, f12 T) (T, error)) func(x []T) (T, error) {
	return func(x []T) (T, error) { return f(x[0], x[1], x[2], x[3], x[4]) }
}

// TwoSurfaceExchangeU is TwoSurfaceExchange with uncertain inputs.
func TwoSurfaceExchangeU[T Float](e1, e2, a1, a2, f12 Measured[T]) (Result[T], error) {
	return uncertainU(kTwoSurface, fiveInputs(TwoSurfaceExchange[T]), e1, e2, a1, a2, f12)
}

// TwoSurfaceExchangePropagate is the slice form of TwoSurfaceExchangeU.
func TwoSurfaceExchangePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kTwoSurface, fiveInputs(TwoSurfaceExchange[T]), x, u, corr)
}

// ReradiatingExchangeU is ReradiatingExchange with uncertain inputs.
func ReradiatingExchangeU[T Float](e1, e2, a1, a2, f12 Measured[T]) (Result[T], error) {
	return uncertainU(kReradiating, fiveInputs(ReradiatingExchange[T]), e1, e2, a1, a2, f12)
}

// ReradiatingExchangePropagate is the slice form of ReradiatingExchangeU.
func ReradiatingExchangePropagate[T Float](x, u []T, corr [][]T) (Result[T], error) {
	return uncertainP(kReradiating, fiveInputs(ReradiatingExchange[T]), x, u, corr)
}
