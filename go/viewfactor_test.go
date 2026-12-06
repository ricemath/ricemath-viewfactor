package viewfactor

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-viewfactor-rust/go/internal/fixture"
)

func TestModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("Version differs from Cargo.toml")
	}
	mod, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(mod) != "module github.com/ricemath/ricemath-viewfactor-rust/go\n\ngo 1.24\n" {
		t.Fatalf("unexpected go.mod: %s", mod)
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum must not exist: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "a", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "outside range"}
	for _, tc := range []struct {
		err, sentinel, other error
		text                 string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input a: must be finite"},
		{noValue, ErrNoValue, ErrInvalidInput, "no value: outside range"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.err)
		if tc.err.Error() != tc.text || !errors.Is(wrapped, tc.sentinel) || errors.Is(wrapped, tc.other) || errors.Is(wrapped, errors.New(tc.text)) {
			t.Fatalf("incorrect error behavior: %v", wrapped)
		}
	}
	var gotInvalid *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &gotInvalid) || *gotInvalid != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var gotNoValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", noValue), &gotNoValue) || *gotNoValue != *noValue {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	columns := strings.Split("function a1 a2 a3 a4 a5 a6 a7 a8 a9 error o o_dec scale k x", " ")
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		table, err := fixture.Read(filepath.Join("..", "tests", "fixtures", name))
		if err != nil {
			t.Fatal(err)
		}
		if len(table.Rows) != 1063 || !reflect.DeepEqual(table.Columns, columns) {
			t.Fatalf("%s: incorrect rows or columns", name)
		}
		for i, column := range columns {
			if table.Col(column) != i {
				t.Fatalf("incorrect index for %s", column)
			}
		}
		if table.Col("absent") != -1 {
			t.Fatal("missing column must return -1")
		}
	}
}

func TestFixtureBadRows(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, text := range []string{"a\tb\nmissing\n", "a\nextra\tfield\n", "# no header\n"} {
		if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", text)
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "absent")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing number")
			}
		case "bad":
			if err == nil {
				t.Fatal("accepted bad number")
			}
		default:
			if err != nil || !ok {
				t.Fatalf("%s: %v", field, err)
			}
			if (field == "nan" && !math.IsNaN(v)) || (field == "inf" && !math.IsInf(v, 1)) || (field == "-inf" && !math.IsInf(v, -1)) || (field == "1.25" && v != 1.25) {
				t.Fatalf("%s: %v", field, v)
			}
		}
	}
}

func TestFixtureLists(t *testing.T) {
	values, err := fixture.Floats("1.25;2.5", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, 2.5}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", ","); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"bad", "1,-", "1,"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatalf("accepted bad list %q", field)
		}
	}
}
