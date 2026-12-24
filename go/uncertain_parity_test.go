package viewfactor

import (
	"errors"
	"math"
	"testing"
)

func pm(v, s float64) meas { return meas{v, s} }

// TestRustParity runs the error, warning and unavailable-output cases of tests/uncertain.rs,
// tests/uncertain_part3.rs and tests/uncertain_u.rs on the Go forms.
func TestRustParity(t *testing.T) {
	t.Run("infinite slope at the edge of the range", parityInfiniteSlope)
	t.Run("bad standard deviation", parityBadStdDev)
	t.Run("bad correlation", parityBadCorrelation)
	t.Run("plain refusal", parityPlainRefusal)
	t.Run("near limit names the input", parityNearLimit)
}

func parityInfiniteSlope(t *testing.T) {
	exact, err := ParallelCylindersU(pm(1, 0), pm(2, 0))
	if err != nil || exact.StdDev != 0 {
		t.Fatalf("exact inputs: %v %v", exact, err)
	}
	plain, plainErr := ParallelCylinders(1.0, 2.0)
	if plainErr != nil {
		t.Fatalf("plain result: %v", plainErr)
	}
	if math.Float64bits(exact.Value) != math.Float64bits(plain) {
		t.Error("value bits differ from the plain result")
	}
	var ue *UnavailableError
	if _, err := ParallelCylindersU(pm(1, 0.01), pm(2, 0.01)); !errors.As(err, &ue) {
		t.Errorf("parallel cylinders U: %v", err)
	}
	if _, err := ParallelCylindersPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.As(err, &ue) {
		t.Errorf("parallel cylinders Propagate: %v", err)
	}
	if _, err := PlaneToTubeRowU(pm(1, 0.01), pm(1, 0.01)); !errors.As(err, &ue) {
		t.Errorf("plane to tube row: %v", err)
	}
	if _, err := ParallelCylindersUnequalU(pm(1, 0.01), pm(2, 0.01), pm(3, 0.01)); !errors.As(err, &ue) {
		t.Errorf("parallel cylinders unequal: %v", err)
	}
}

func parityBadStdDev(t *testing.T) {
	var be *BadStdDevError
	_, err := NewMeasured(1.0, -0.1)
	if !errors.As(err, &be) || be.Input != "" {
		t.Errorf("NewMeasured: %v", err)
	}
	_, err = CylinderEndToEndPropagate([]float64{1, 1}, []float64{0.1, math.NaN()}, nil)
	if !errors.As(err, &be) || be.Input != "h" {
		t.Errorf("propagate with NaN: %v", err)
	}
}

func parityBadCorrelation(t *testing.T) {
	var ce *BadCorrelationError
	x, u := []float64{1, 1}, []float64{0.1, 0.1}
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 1.5}, {1.5, 1}}} {
		if _, err := CylinderEndToEndPropagate(x, u, bad); !errors.As(err, &ce) {
			t.Errorf("matrix %v: %v", bad, err)
		}
	}
	if _, err := CylinderEndToEndPropagate(x, u, [][]float64{{1, 1}, {1, 1}}); err != nil {
		t.Errorf("the singular matrix of full correlation is allowed: %v", err)
	}
}

func parityPlainRefusal(t *testing.T) {
	var ie *InvalidInputError
	if _, err := CylinderEndToEndU(pm(-1, 0), pm(1, 0)); !errors.As(err, &ie) {
		t.Errorf("negative r: %v", err)
	}
	if _, err := ConeLateralToBaseU(pm(2, 5)); !errors.As(err, &ie) {
		t.Errorf("nominal outside the range with a large std_dev: %v", err)
	}
	if _, err := ElementToSphereU(pm(2, 0), pm(1, 0)); !errors.As(err, &ie) {
		t.Errorf("d below r: %v", err)
	}
}

func parityNearLimit(t *testing.T) {
	f, err := ElementToCoaxialDiskU(pm(1, 0), pm(1, 0.6))
	if err != nil || f.Warning != "near_limit: h" {
		t.Errorf("h near 0: %v %v", f, err)
	}
	f, err = ElementToSphereU(pm(1, 0), pm(1.5, 0.3))
	if err != nil || f.Warning != "near_limit: d" {
		t.Errorf("d near r: %v %v", f, err)
	}
	f, err = ConeLateralToBaseU(pm(1.4, 0.2))
	if err != nil || f.String() == "" || f.Warning != "near_limit: half_angle" {
		t.Errorf("half angle: %v %v", f, err)
	}
	f, err = CoaxialDisksU(pm(1, 0.01), pm(1, 0.01), pm(1, 0.01))
	if err != nil || f.Warning != "" {
		t.Errorf("no warning expected: %v %v", f, err)
	}
}
