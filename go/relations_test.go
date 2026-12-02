package viewfactor

import (
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-viewfactor-rust/go/internal/fixture"
)

// Given generated relations and exchange tables, when both types replay, then O/X and errors match Rust.
func TestReciprocitySummationRemainderTwoSurfaceExchangeReradiatingExchangeShieldedPlatesExchangeReplay(t *testing.T) {
	relationsReplay[float64](t)
	relationsReplay[float32](t)
}

func relationsReplay[T Float](t *testing.T) {
	for _, tc := range []struct {
		name, path string
		rows       int
		call       func([]T) (T, error)
	}{
		{"reciprocity", "../tests/fixtures/values", 79, func(a []T) (T, error) { return Reciprocity(a[0], a[1], a[2]) }},
		{"summation_remainder", "../tests/fixtures/values", 18, SummationRemainder[T]},
		{"two_surface_exchange", "../tests/data/gray_exchange", 18, func(a []T) (T, error) { return TwoSurfaceExchange(a[0], a[1], a[2], a[3], a[4]) }},
		{"reradiating_exchange", "../tests/data/gray_exchange", 18, func(a []T) (T, error) { return ReradiatingExchange(a[0], a[1], a[2], a[3], a[4]) }},
		{"shielded_plates_exchange", "../tests/data/gray_exchange", 14, func(a []T) (T, error) { return ShieldedPlatesExchange(a[0], a[1], a[2], uint32(a[3])) }},
	} {
		t.Run(tc.name+suffix[T](), func(t *testing.T) {
			r := replayTable(t, tc.path+suffix[T]()+".tsv", tc.name, strings.Fields("a1 a2 a3 a4 a5 a6 a7 a8 a9"), tc.call, false)
			t.Logf("%s%s: %+v", tc.name, suffix[T](), r)
			check(t, r.rows == tc.rows, r)
			switch tc.name {
			case "reciprocity":
				check(t, r.errorRows == 30 && r.xRows == 0, r)
			case "summation_remainder":
				check(t, r.errorRows == 7 && r.xRows == 0, r)
			default:
				check(t, r.xRows == r.rows-r.errorRows, r)
			}
		})
	}
}

// Given network fixtures, when solved, then each component, conservation, and physical limits match Rust.
func TestGrayEnclosureHeatFlowsGenerated(t *testing.T) {
	networkReplay[float64](t)
	networkReplay[float32](t)
}

func networkList[T Float](t *testing.T, s string) []T {
	t.Helper()
	if s == "" {
		return nil
	}
	values, err := fixture.Floats(s, ",")
	if err != nil {
		t.Fatal(err)
	}
	out := make([]T, len(values))
	for i, v := range values {
		out[i] = T(v)
	}
	return out
}

func networkReplay[T Float](t *testing.T) {
	table, err := fixture.Read("../tests/data/gray_network" + suffix[T]() + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	r := report{}
	for i, row := range table.Rows {
		t.Run("network"+suffix[T]()+"/"+row[0]+"/"+row[1]+"/"+row[5], func(t *testing.T) {
			field := func(c string) string { return row[table.Col(c)] }
			n := int(num(field("n")))
			f, a, e, b := networkList[T](t, field("f")), networkList[T](t, field("area")), networkList[T](t, field("emissivity")), networkList[T](t, field("eb"))
			work, q := make([]T, int(num(field("work")))), make([]T, int(num(field("q"))))
			err := GrayEnclosureHeatFlows(n, f, a, e, b, work, q)
			r.rows++
			if field("error") != "-" {
				r.errorRows++
				check(t, errorMatches(err, field("error")), err)
				return
			}
			if err != nil {
				t.Fatalf("row %d: %v", i, err)
			}
			o, x := networkList[float64](t, field("o")), networkList[float64](t, field("x"))
			bound := num(field("scale")) * num(field("k")) * epsilon[T]()
			check(t, len(o) == n && len(x) == n, row)
			sum, referenceSum := 0.0, 0.0
			for j, y := range q {
				rectangleClose(t, float64(y), o[j], bound)
				rectangleClose(t, float64(y), x[j], bound+math.Abs(x[j]-o[j]))
				sum += float64(y)
				referenceSum += o[j]
			}
			r.xRows++
			check(t, math.Abs(sum) <= math.Abs(referenceSum)+float64(n)*bound, sum)
			networkProperties(t, n, f, a, e, b, q, bound)
		})
	}
	t.Logf("gray_enclosure_heat_flows%s: %+v", suffix[T](), r)
	check(t, r.rows == 31 && r.errorRows == 15 && r.xRows == 16, r)
}

func networkProperties[T Float](t *testing.T, n int, f, a, e, b, q []T, bound float64) {
	t.Helper()
	black, equal := true, true
	for i := range e {
		black = black && e[i] == 1
		equal = equal && b[i] == b[0]
	}
	for i, y := range q {
		if black {
			var received T
			for j := range b {
				received = received + T(f[i*n+j]*b[j])
			}
			rectangleClose(t, float64(y-T(a[i]*(b[i]-received))), 0, bound)
		}
		if equal {
			rectangleClose(t, float64(y), 0, bound)
		}
	}
	if n == 2 {
		factor, err := TwoSurfaceExchange(float64(e[0]), float64(e[1]), float64(a[0]), float64(a[1]), float64(f[1]))
		check(t, err == nil, err)
		rectangleClose(t, float64(q[0]), float64(a[0])*factor*(float64(b[0])-float64(b[1])), bound)
	}
}

// Given valid factors, when reciprocity is applied twice, then the starting factor returns within four eps.
func TestReciprocityRoundTrip(t *testing.T) {
	for _, a := range [][3]float64{{0.3, 2, 5}, {0.01, 1e-6, 1e-3}, {1, 1, 1}} {
		forward, err := Reciprocity(a[0], a[1], a[2])
		check(t, err == nil, err)
		back, err := Reciprocity(forward, a[2], a[1])
		check(t, err == nil, err)
		rectangleClose(t, back, a[0], 4*epsilon[float64]()*a[0])
	}
}

// Given limiting factors and rounding excess, when relations run, then endpoints clamp and impossible sums fail.
func TestReciprocityAndSummationRemainderLimits(t *testing.T) {
	for _, a := range [][4]float64{{0.5, 2, 1, 1}, {0, 1e300, 1e-300, 0}, {1, 1 + 2*epsilon[float64](), 1, 1}} {
		y, err := Reciprocity(a[0], a[1], a[2])
		check(t, err == nil && y == a[3], err)
	}
	y32, err := Reciprocity(float32(1), float32(1), float32(1))
	check(t, err == nil && y32 == 1, err)
	_, err = Reciprocity(0.6, 2.0, 1.0)
	check(t, errorMatches(err, "NoValue"), err)
	for _, a := range [][]float64{nil, {0.2, 0.2, 0.2, 0.2, 0.2}, {0.5, 0.5, epsilon[float64]()}} {
		y, err := SummationRemainder(a)
		want := 0.0
		if len(a) == 0 {
			want = 1
		}
		check(t, err == nil && y == want, err)
	}
	y32, err = SummationRemainder([]float32{0.5, 0.5})
	check(t, err == nil && y32 == 0, err)
	_, err = SummationRemainder([]float64{0.5, 0.5, 1e-9})
	check(t, errorMatches(err, "NoValue"), err)
	_, err = SummationRemainder([]float64{0.5, math.NaN()})
	check(t, errorMatches(err, "InvalidInput:known"), err)
}

// Given several invalid inputs, when reciprocity validates, then errors.As identifies the first argument as in Rust.
func TestReciprocityInputsAreCheckedInOrder(t *testing.T) {
	for _, tc := range []struct {
		a    [3]float64
		name string
	}{
		{[3]float64{1.5, -1, 0}, "f12"}, {[3]float64{0.5, math.NaN(), 0}, "a1"}, {[3]float64{0.5, 1, 0}, "a2"},
	} {
		_, err := Reciprocity(tc.a[0], tc.a[1], tc.a[2])
		check(t, errorMatches(err, "InvalidInput:"+tc.name), err)
	}
	_, err := Reciprocity(float32(0.5), float32(math.NaN()), float32(0))
	check(t, errorMatches(err, "InvalidInput:a1"), err)
}

// Given black surfaces and reversed geometry, when exchange runs, then black limits, reciprocity and precision agree.
func TestTwoSurfaceExchangeReradiatingExchangeShieldedPlatesExchangeProperties(t *testing.T) {
	for _, f := range []float64{1e-6, 0.1, 0.5, 1} {
		y, err := TwoSurfaceExchange(1.0, 1.0, 1.0, 2.0, f)
		check(t, err == nil && y == f, err)
		for _, call := range []func(float64, float64, float64, float64, float64) (float64, error){TwoSurfaceExchange[float64], ReradiatingExchange[float64]} {
			forward, err := call(0.3, 0.8, 1, 2, f)
			check(t, err == nil, err)
			reverse, err := call(0.8, 0.3, 2, 1, f/2)
			check(t, err == nil, err)
			rectangleClose(t, forward, 2*reverse, 1e-14)
		}
		narrow, err := ReradiatingExchange(float32(0.3), float32(0.8), float32(1), float32(2), float32(f))
		check(t, err == nil, err)
		wide, err := ReradiatingExchange(0.3, 0.8, 1.0, 2.0, f)
		check(t, err == nil, err)
		rectangleClose(t, float64(narrow), wide, 1e-6)
	}
	previous, err := ShieldedPlatesExchange(0.3, 0.8, 0.2, 0)
	check(t, err == nil, err)
	for n := uint32(1); n <= 100; n++ {
		next, err := ShieldedPlatesExchange(0.3, 0.8, 0.2, n)
		check(t, err == nil && next < previous, err)
		previous = next
	}
	reradiating, err := ReradiatingExchange(0.3, 0.8, 1.0, 1.0, 1.0)
	check(t, err == nil, err)
	plain, err := TwoSurfaceExchange(0.3, 0.8, 1.0, 1.0, 1.0)
	check(t, err == nil && reradiating == plain, err)
}

// Given invalid emissivities, areas or factors, when checked, then the error kind and argument match Rust.
func TestTwoSurfaceExchangeReradiatingExchangeShieldedPlatesExchangeInvalidInputs(t *testing.T) {
	for _, bad := range []float64{0, -1, 1.01, math.NaN(), math.Inf(1), math.Inf(-1)} {
		for _, call := range []func(float64, float64, float64, float64, float64) (float64, error){TwoSurfaceExchange[float64], ReradiatingExchange[float64]} {
			for i, name := range []string{"e1", "e2", "a1", "a2", "f12"} {
				if (i == 2 || i == 3) && bad > 0 && isFinite(bad) {
					continue
				}
				a := [5]float64{0.5, 0.8, 0.4, 1, 0.2}
				a[i] = bad
				_, err := call(a[0], a[1], a[2], a[3], a[4])
				check(t, errorMatches(err, "InvalidInput:"+name), err)
			}
		}
		for i, name := range []string{"e1", "e2", "e_shield"} {
			a := [3]float64{0.5, 0.5, 0.5}
			a[i] = bad
			_, err := ShieldedPlatesExchange(a[0], a[1], a[2], 0)
			check(t, errorMatches(err, "InvalidInput:"+name), err)
		}
	}
}
