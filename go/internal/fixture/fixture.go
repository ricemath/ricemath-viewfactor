// Package fixture reads the shared tab-separated validation fixtures.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"slices"
	"strconv"
	"strings"
)

// Table holds column names and rows in file order.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects rows with a different column count.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // The caller selects the fixture file; this helper imposes no path sandbox.
	if err != nil {
		return nil, fmt.Errorf("read fixture: %w", err)
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(make([]byte, 4096), len(data)+1)
	for line := 1; scanner.Scan(); line++ {
		text := scanner.Text()
		if strings.HasPrefix(text, "#") {
			continue
		}
		fields := strings.Split(text, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("%s:%d: got %d fields, want %d", path, line, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixture: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("%s: no column line", path)
	}
	return table, nil
}

// Col returns the column index, or -1 when absent.
func (t *Table) Col(name string) int { return slices.Index(t.Columns, name) }

// Float parses a number, including nan and infinities; '-' means absent.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list; '-' means no values.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, fmt.Errorf("list item %d: %w", i, err)
		}
		values[i] = value
	}
	return values, nil
}
