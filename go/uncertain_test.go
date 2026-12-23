package viewfactor

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainValueBits(t *testing.T) {
	for _, r := range referenceTable(t) {
		e, ok := uncertainEntries[r.name]
		if !ok {
			continue
		}
		plain, err := e.plain(r.x)
		if err != nil {
			t.Fatal(err)
		}
		m := make([]meas, len(r.x))
		for i := range m {
			m[i] = meas{r.x[i], r.u[i]}
		}
		got, err := e.u(m)
		if err != nil {
			t.Fatal(err)
		}
		if math.Float64bits(got.Value) != math.Float64bits(plain) {
			t.Errorf("%s: value %v plain %v", r.name, got.Value, plain)
		}
		for i := range m {
			m[i].StdDev = 0
		}
		exact, err := e.u(m)
		if err != nil || exact.StdDev != 0 || math.Float64bits(exact.Value) != math.Float64bits(plain) {
			t.Errorf("%s: exact inputs gave %v, %v", r.name, exact, err)
		}
	}
}

func TestUncertainValueBitsFloat32(t *testing.T) {
	plain, err := ParallelRectangles[float32](1, 2, 3)
	if err != nil {
		t.Fatal(err)
	}
	got, err := ParallelRectanglesU(Measured[float32]{1, 0.01}, Measured[float32]{2, 0.01}, Measured[float32]{3, 0.01})
	if err != nil || math.Float32bits(got.Value) != math.Float32bits(plain) || got.StdDev <= 0 {
		t.Fatalf("got %v, %v", got, err)
	}
}

func TestPropagateCorrelation(t *testing.T) {
	x, u := []float64{1, 2, 3}, []float64{0.01, 0.02, 0.03}
	r := [][]float64{{1, 0.5, -0.2}, {0.5, 1, 0.3}, {-0.2, 0.3, 1}}
	got, err := ParallelRectanglesPropagate(x, u, r)
	if err != nil {
		t.Fatal(err)
	}
	want := 0.0
	for i := range x {
		for j := range x {
			want += got.Gradient[i] * got.Gradient[j] * u[i] * u[j] * r[i][j]
		}
	}
	if math.Abs(got.StdDev-math.Sqrt(want)) > 1e-15 {
		t.Errorf("std_dev %v, double sum %v", got.StdDev, math.Sqrt(want))
	}
	none, err := ParallelRectanglesPropagate(x, u, nil)
	if err != nil {
		t.Fatal(err)
	}
	identity := [][]float64{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	same, err := ParallelRectanglesPropagate(x, u, identity)
	if err != nil || none.StdDev != same.StdDev || none.StdDev == got.StdDev {
		t.Errorf("no matrix %v, identity %v, linked %v, %v", none.StdDev, same.StdDev, got.StdDev, err)
	}
	for _, bad := range [][][]float64{
		{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}},
		{{2, 0, 0}, {0, 1, 0}, {0, 0, 1}},
		{{1, 1, 0}, {1, 1, 0.5}, {0, 0.5, 1}},
		{{1, 0}, {0, 1}},
	} {
		_, err := ParallelRectanglesPropagate(x, u, bad)
		var ce *BadCorrelationError
		if !errors.As(err, &ce) {
			t.Errorf("matrix %v: error %v", bad, err)
		}
	}
}

func TestNearLimitWarning(t *testing.T) {
	got, err := ConeLateralToBaseU(Measured[float64]{1.5, 0.05})
	if err != nil {
		t.Fatalf("err %v", err)
	}
	if got.Warning != "near_limit: half_angle" || got.Err != nil || got.StdDev <= 0 || len(got.Gradient) != 1 {
		t.Errorf("result %+v", got)
	}
	if !strings.Contains(got.String(), "near_limit: half_angle") {
		t.Errorf("String %q", got.String())
	}
	far, err := ConeLateralToBaseU(Measured[float64]{0.5, 0.05})
	if err != nil || far.Warning != "" || strings.Contains(far.String(), "warning") {
		t.Errorf("far result %+v, %v", far, err)
	}
}

func TestInvalidStdDev(t *testing.T) {
	for _, s := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := ConeLateralToBaseU(Measured[float64]{0.5, s})
		var be *BadStdDevError
		if !errors.As(err, &be) || !strings.Contains(err.Error(), "std_dev") || be.Input != "half_angle" {
			t.Errorf("std_dev %v: error %v", s, err)
		}
		_, err = ConeLateralToBasePropagate([]float64{0.5}, []float64{s}, nil)
		if !errors.As(err, &be) {
			t.Errorf("propagate std_dev %v: error %v", s, err)
		}
	}
	if _, err := NewMeasured(1.0, -1); !errors.As(err, new(*BadStdDevError)) {
		t.Errorf("NewMeasured: %v", err)
	}
}

func TestNominalOutOfRange(t *testing.T) {
	_, plainErr := ConeLateralToBase(2.0)
	_, uErr := ConeLateralToBaseU(Measured[float64]{2, 0.01})
	var a, b *InvalidInputError
	if !errors.As(plainErr, &a) || !errors.As(uErr, &b) || *a != *b {
		t.Fatalf("plain %v, uncertain %v", plainErr, uErr)
	}
	_, uErr = ConeLateralToBaseU(Measured[float64]{2, 0})
	if !errors.As(uErr, &b) || *a != *b {
		t.Errorf("exact input: %v", uErr)
	}
}
