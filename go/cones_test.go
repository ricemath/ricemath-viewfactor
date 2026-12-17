package viewfactor

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given the mpmath fixture tests/fixtures/cones.tsv, when each Go port is evaluated,
// then it agrees with the oracle within 1e-12, as the Rust test does.
func TestConesMatchFixture(t *testing.T) {
	n := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/fixtures/cones.tsv")), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		num := func(i int) float64 {
			v, err := strconv.ParseFloat(f[i], 64)
			if err != nil {
				t.Fatal(err)
			}
			return v
		}
		var got float64
		var err error
		switch f[0] {
		case "cone_lateral_to_base":
			got, err = ConeLateralToBase(num(1))
		case "cone_lateral_to_lateral":
			got, err = ConeLateralToLateral(num(1))
		case "frustum_end_to_lateral":
			got, err = FrustumEndToLateral(num(1), num(2), num(3))
		case "frustum_lateral_to_end":
			got, err = FrustumLateralToEnd(num(1), num(2), num(3))
		case "frustum_lateral_to_lateral":
			got, err = FrustumLateralToLateral(num(1), num(2), num(3))
		default:
			t.Fatalf("unknown function %s", f[0])
		}
		if err != nil || math.Abs(got-num(4)) > 1e-12 {
			t.Fatalf("%s: got %v, %v want %v", line, got, err, num(4))
		}
		n++
	}
	if n != 25 {
		t.Fatalf("rows %d", n)
	}
}

// Given inputs outside the domain, when each port runs, then it names the first bad argument.
func TestConesInvalidInputs(t *testing.T) {
	for _, bad := range []float64{0, -1, math.NaN(), math.Pi / 2, 2} {
		_, err := ConeLateralToBase(bad)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "half_angle" {
			t.Fatalf("%v: %v", bad, err)
		}
		if _, err := ConeLateralToLateral(bad); !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("%v: %v", bad, err)
		}
	}
	for i, name := range []string{"r_end", "r_other", "h"} {
		a := []float64{1, 1, 1}
		a[i] = 0
		for _, fn := range []func(a, b, c float64) (float64, error){FrustumEndToLateral[float64], FrustumLateralToEnd[float64], FrustumLateralToLateral[float64]} {
			_, err := fn(a[0], a[1], a[2])
			var e *InvalidInputError
			if !errors.As(err, &e) || e.Name != name {
				t.Fatalf("%s: %v", name, err)
			}
		}
	}
	f, err := FrustumLateralToEnd[float32](1, 1, 1)
	if err != nil || math.Abs(float64(f)-(math.Sqrt(5)-1)/4) > 1e-6 {
		t.Fatal(f, err)
	}
}
