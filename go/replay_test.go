package viewfactor

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-viewfactor-rust/go/internal/fixture"
)

type (
	reporter interface {
		Helper()
		Errorf(string, ...any)
	}
	report struct {
		rows, errorRows, xRows int
		worst                  float64
	}
)

// num accepts NaN, infinities, and round-trip decimal fields; opt skips '-'.
func num(s string) float64 {
	v, ok, e := fixture.Float(s)
	if e != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", s, e))
	}
	return v
}

func opt(s string) (float64, bool) {
	if s == "-" {
		return 0, false
	}
	return num(s), true
}

// args preserves column order, omits absent fields, and rounds to T.
func args[T Float](table *fixture.Table, row, columns []string) []T {
	a := make([]T, 0, len(columns))
	for _, c := range columns {
		if v, ok := opt(row[table.Col(c)]); ok {
			a = append(a, fromF64[T](v))
		}
	}
	return a
}

func fixturePath[T Float]() string {
	if is32[T]() {
		return "../tests/fixtures/values_f32.tsv"
	}
	return "../tests/fixtures/values.tsv"
}

// replay accepts arbitrary argument shapes via a slice adapter, including slices
// and rectangle pairs. replay2 and replay3 accept function values directly.
func replay[T Float](t reporter, name string, f func([]T) (T, error)) report {
	return replayTable(t, fixturePath[T](), name, strings.Fields("a1 a2 a3 a4 a5 a6 a7 a8 a9"), f, false)
}

func replay2[T Float](t reporter, name string, f func(T, T) (T, error)) report {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1]) })
}

func replay3[T Float](t reporter, name string, f func(T, T, T) (T, error)) report {
	return replay(t, name, func(a []T) (T, error) { return f(a[0], a[1], a[2]) })
}

func errorMatches(err error, want string) bool {
	var invalid *InvalidInputError
	var noValue *NoValueError
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		return errors.As(err, &invalid) && invalid.Name == name
	}
	return want == "NoValue" && errors.As(err, &noValue)
}

// Route O: |y-o| <= k*eps*scale. Route X: |y-x| <= bound+|x-o|.
// The separate coaxial table uses its Rust test's 1e-6*scale route X bound.
// Collect all failures in one Errorf starting with 'failed rows'; reject no rows.
func replayTable[T Float](t reporter, path, name string, columns []string, f func([]T) (T, error), coaxial bool) report {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return report{}
	}
	r := report{}
	failures := make([]string, 0)
	for _, row := range table.Rows {
		if row[table.Col("function")] != name {
			continue
		}
		r.rows++
		a := args[T](table, row, columns)
		y, e := f(a)
		field := func(c string) string { return row[table.Col(c)] }
		at := fmt.Sprintf("%s %s args=%v", path, name, a)
		if field("error") != "-" {
			r.errorRows++
			if !errorMatches(e, field("error")) {
				failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, field("error"), e))
			}
			continue
		}
		if e != nil {
			failures = append(failures, fmt.Sprintf("%s: expected value, got %v", at, e))
			continue
		}
		failures = append(failures, checkValue(&r, at, float64(y), field, epsilon[T](), coaxial)...)

	}
	if r.rows == 0 || r.errorRows > r.rows || r.xRows > r.rows || !isFinite(r.worst) {
		failures = append(failures, fmt.Sprintf("%s: no rows or inconsistent report %+v", name, r))
	}
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}

func checkValue(r *report, at string, y float64, field func(string) string, eps float64, coaxial bool) []string {
	failures := make([]string, 0)
	o, scale := num(field("o")), num(field("scale"))
	unit := eps * scale
	bound := num(field("k")) * unit
	delta := math.Abs(float64(y) - o)
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	if delta > bound || math.IsNaN(y) {
		failures = append(failures, fmt.Sprintf("%s: route O: got %g oracle %g bound %g", at, y, o, bound))
	}
	if x, ok := opt(field("x")); ok {
		r.xRows++
		extra := math.Abs(x - o)
		if coaxial {
			extra = 1e-6 * scale
			if math.Abs(x-o) > extra {
				failures = append(failures, at+": route X oracle disagreement")
			}
		}
		if math.Abs(float64(y)-x) > bound+extra || math.IsNaN(y) {
			failures = append(failures, at+": route X disagreement")
		}
	}
	return failures
}
