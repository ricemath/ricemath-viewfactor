package viewfactor

import (
	"errors"
	"fmt"
	"math"
	"strings"

	"github.com/ricemath/ricemath-viewfactor-rust/go/internal/fixture"
)

type (
	reporter interface{ Errorf(string, ...any) }
	report   struct {
		rows, errorRows, xRows int
		worst                  float64
	}
)
type checks []string

func (c *checks) check(ok bool, detail string) {
	if !ok {
		*c = append(*c, detail)
	}
}

// num parses special values and round-trip decimals; opt omits '-'.
func num(s string) float64 {
	v, ok := opt(s)
	if !ok {
		panic("missing number")
	}
	return v
}
func opt(s string) (float64, bool) {
	v, ok, e := fixture.Float(s)
	if e != nil {
		panic(e)
	}
	return v, ok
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

func fixturePath[T Float]() string { return "../tests/fixtures/values" + suffix[T]() + ".tsv" }
func suffix[T Float]() string {
	if is32[T]() {
		return "_f32"
	}
	return ""
}

// replay supports all shapes via slices; replay2/3 accept function values.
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

// Routes O/X use checkValue; collect all failures once, including missing rows.
func replayTable[T Float](t reporter, path, name string, columns []string, f func([]T) (T, error), coaxial bool) report {
	table, err := fixture.Read(path)
	if err != nil {
		t.Errorf("failed rows: %v", err)
		return report{}
	}
	r := report{}
	failures := checks{}
	for _, row := range table.Rows {
		if row[table.Col("function")] != name {
			continue
		}
		r.rows++
		a := args[T](table, row, columns)
		y, e := f(a)
		field, at := func(c string) string { return row[table.Col(c)] }, fmt.Sprintf("%s %s args=%v", path, name, a)
		if field("error") != "-" || e != nil {
			if field("error") != "-" {
				r.errorRows++
			}
			failures.check(errorMatches(e, field("error")), fmt.Sprintf("%s: expected %s, got %v", at, field("error"), e))
			continue
		}
		failures = append(failures, checkValue(&r, at, float64(y), field, epsilon[T](), coaxial)...)
	}
	failures.check(r.rows > 0 && r.errorRows <= r.rows && r.xRows <= r.rows && isFinite(r.worst), fmt.Sprintf("%s: no rows or inconsistent report %+v", name, r))
	if len(failures) > 0 {
		t.Errorf("failed rows: %d\n%s", len(failures), strings.Join(failures, "\n"))
	}
	return r
}

// Route O: |y-o|<=k*eps*scale; X: |y-x|<=bound+|x-o|.
// Coaxial tables use their Rust test's 1e-6*scale X allowance.
func checkValue(r *report, at string, y float64, field func(string) string, eps float64, coaxial bool) []string {
	failures := checks{}
	o, scale := num(field("o")), num(field("scale"))
	unit, delta := eps*scale, math.Abs(y-o)
	bound := num(field("k")) * unit
	if unit > 0 {
		r.worst = math.Max(r.worst, delta/unit)
	}
	failures.check(delta <= bound && !math.IsNaN(y), fmt.Sprintf("%s: route O: got %g oracle %g bound %g", at, y, o, bound))
	if x, ok := opt(field("x")); ok {
		r.xRows++
		extra := math.Abs(x - o)
		if coaxial {
			extra = 1e-6 * scale
			failures.check(math.Abs(x-o) <= extra, at+": route X oracle disagreement")
		}
		failures.check(math.Abs(y-x) <= bound+extra && !math.IsNaN(y), at+": route X disagreement")
	}
	return failures
}
