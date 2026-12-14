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

// Given go/README.md, when its headings are read, then the user page sections are in order.
func TestReadmeSectionsInOrder(t *testing.T) {
	page := readDocsFile(t, "README.md")
	pos := 0
	for _, h := range []string{"## Install", "## Quick start", "## Functions", "## Errors", "## Accuracy", "## Release notes", "## Help"} {
		i := strings.Index(page[pos:], "\n"+h+"\n")
		if i < 0 {
			t.Fatalf("README.md: heading %q is missing or out of order", h)
		}
		pos += i + 1
	}
}

// Given the first marked example, when README.md is read, then its code and output are in the page.
func TestReadmeHoldsFirstExample(t *testing.T) {
	page := readDocsFile(t, "README.md")
	source := readDocsFile(t, "example_test.go")
	marked := regexp.MustCompile(`(?m)^\t// docs:start\n((?s:.*?))\t// docs:end$`).FindStringSubmatch(source)
	if marked == nil {
		t.Fatal("example_test.go: no marked example")
	}
	lines := strings.Split(strings.TrimSuffix(marked[1], "\n"), "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	_, after, _ := strings.Cut(page, "\nfunc main() {\n")
	body, _, _ := strings.Cut(after, "\n}\n```")
	got := strings.Split(body, "\n")
	for i := range got {
		got[i] = strings.TrimPrefix(got[i], "\t")
	}
	if strings.Join(got, "\n") != strings.Join(lines, "\n") {
		t.Errorf("README.md: program body differs from the first marked example:\n%s", body)
	}
	file, err := parser.ParseFile(token.NewFileSet(), "example_test.go", source, parser.ParseComments)
	if err != nil {
		t.Fatal(err)
	}
	var want string
	for _, example := range doc.Examples(file) {
		if example.Name == "CylinderEndToEnd" {
			want = strings.TrimSuffix(example.Output, "\n")
		}
	}
	_, rest, _ := strings.Cut(after, "\n}\n```\n\n```text\n")
	out, _, _ := strings.Cut(rest, "\n```")
	wantLines, gotLines := strings.Split(want, "\n"), strings.Split(out, "\n")
	for i := 0; i < max(len(wantLines), len(gotLines)); i++ {
		w, g := "<missing>", "<missing>"
		if i < len(wantLines) {
			w = wantLines[i]
		}
		if i < len(gotLines) {
			g = gotLines[i]
		}
		if w != g {
			t.Errorf("README.md: output line %d: got %q, want %q", i+1, g, w)
		}
	}
}

// Given the guide files of go/, when links are read, then each is a relative file in go/ or starts with https://.
func TestGuideLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readDocsFile(t, name), -1) {
			target, _, _ := strings.Cut(m[1], "#")
			if strings.HasPrefix(target, "https://") || target == "" {
				continue
			}
			if _, err := os.Stat(filepath.Clean(target)); err != nil {
				t.Errorf("%s: link %q is not a file in go/", name, m[1])
			}
		}
	}
}

// Given go/CHANGELOG.md, when its top version is read, then it equals Version and the tag form is named.
func TestChangelogTopVersion(t *testing.T) {
	text := readDocsFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil || m[1] != Version {
		t.Fatalf("CHANGELOG.md: top version %v, want %q", m, Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> is not named")
	}
}

// Given the files of go/, when they are read, then none tells a replace line for this module.
func TestNoReplaceLine(t *testing.T) {
	bad := regexp.MustCompile(`replace\s+ricemath\.com/viewfactor|github\.com/ricemath/ricemath-viewfactor-rust/go`)
	err := filepath.WalkDir(".", func(path string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() || path == "docs_test.go" {
			return err
		}
		if data, rerr := os.ReadFile(filepath.Clean(path)); rerr == nil && bad.Match(data) {
			t.Errorf("%s: names a replace line or the old path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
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
