package viewfactor

import (
	"go/doc"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readDocsFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// Given marked executable examples, when the guide is checked, then code and output agree line for line.
func TestDocsGoHoldsTheExample(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "example_test.go")
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	marked := regexp.MustCompile(`(?m)^\t// docs:start\n((?s:.*?))\t// docs:end$`).FindAllStringSubmatch(source, -1)
	if len(marked) != 2 {
		t.Fatalf("got %d marked examples, want 2", len(marked))
	}
	for _, match := range marked {
		lines := strings.Split(strings.TrimSuffix(match[1], "\n"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		code := "```go\n" + strings.Join(lines, "\n") + "\n```"
		if !strings.Contains(guide, code) {
			t.Errorf("docs/go.md is missing marked code block:\n%s", code)
		}
	}
	var output strings.Builder
	for _, example := range doc.Examples(file) {
		if example.Name == "CylinderEndToEnd" || example.Name == "_errors" {
			output.WriteString(example.Output)
		}
	}
	_, after, found := strings.Cut(guide, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !found {
		t.Fatal("docs/go.md: missing expected output marker and text block")
	}
	got, _, closed := strings.Cut(after, "```")
	if !closed {
		t.Fatal("docs/go.md: unclosed expected output block")
	}
	wantLines, gotLines := strings.Split(output.String(), "\n"), strings.Split(got, "\n")
	line := strings.Count(guide[:len(guide)-len(after)], "\n") + 1
	for i := 0; i < max(len(wantLines), len(gotLines)); i++ {
		want, actual := "<missing>", "<missing>"
		if i < len(wantLines) {
			want = wantLines[i]
		}
		if i < len(gotLines) {
			actual = gotLines[i]
		}
		if want != actual {
			t.Errorf("docs/go.md:%d: output line %d: got %q, want %q", line+i, i+1, actual, want)
		}
	}
}

// Given the existing Rust-to-Go map, when the guide is checked, then it names all 45 Go functions.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	source := readDocsFile(t, "tubes_2d_test.go")
	pattern := regexp.MustCompile(`"[a-z_0-9]+":\s+([A-Z][A-Za-z0-9]+)\[float64\]`)
	functions := pattern.FindAllStringSubmatch(source, -1)
	if len(functions) != 45 {
		t.Fatalf("Rust-to-Go map has %d functions, want 45", len(functions))
	}
	for _, function := range functions {
		if !strings.Contains(guide, "`"+function[1]+"`") {
			t.Errorf("docs/go.md: missing function %s", function[1])
		}
	}
}
