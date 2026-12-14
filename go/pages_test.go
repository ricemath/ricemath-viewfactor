package viewfactor

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// pageExample is one Go code block of a page and the text block after it.
type pageExample struct{ code, want string }

// pageExamples returns the Go example pairs of the page, up to its Technical notes section.
func pageExamples(t *testing.T, page string) []pageExample {
	t.Helper()
	body, _, _ := strings.Cut(page, "\n## Technical notes")
	// Odd parts are fenced blocks; the even part between two blocks is the text outside them.
	parts := strings.Split(body, "```")
	var out []pageExample
	for i := 1; i+2 < len(parts); i += 2 {
		code, isGo := strings.CutPrefix(parts[i], "go\n")
		want, isText := strings.CutPrefix(parts[i+2], "text\n")
		if isGo && isText && strings.TrimSpace(parts[i+1]) == "" {
			out = append(out, pageExample{code: strings.TrimSuffix(code, "\n"), want: strings.TrimSuffix(want, "\n")})
		}
	}
	return out
}

// Given go/README.md, when each example block is run, then its output equals the text block after it.
func TestPagesGoRunsEveryExample(t *testing.T) {
	page := readDocsFile(t, "README.md")
	examples := pageExamples(t, page)
	if len(examples) < 47 {
		t.Fatalf("got %d examples, want at least 47 (2 quick start and 45 functions)", len(examples))
	}
	root, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tviewfactor \"github.com/ricemath/ricemath-viewfactor-rust/go\"\n)\n\nvar _ = errors.New\n\n")
	for i, e := range examples {
		fmt.Fprintf(&src, "func ex%d() {\n%s\n}\n\n", i, e.code)
	}
	src.WriteString("func main() {\n")
	for i := range examples {
		fmt.Fprintf(&src, "\tfmt.Println(\"=== %d\")\n\tex%d()\n", i, i)
	}
	src.WriteString("}\n")
	dir := t.TempDir()
	mod := "module docrun\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-viewfactor-rust/go v0.0.0\n\n" +
		"replace github.com/ricemath/ricemath-viewfactor-rust/go => " + root + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": src.String()} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOFLAGS=-mod=mod", "GOPROXY=off", "GOWORK=off", "GOTOOLCHAIN=local")
	got, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, got)
	}
	parts := regexp.MustCompile(`(?m)^=== \d+\n`).Split(string(got), -1)[1:]
	if len(parts) != len(examples) {
		t.Fatalf("ran %d examples, want %d", len(parts), len(examples))
	}
	for i, e := range examples {
		if actual := strings.TrimSuffix(parts[i], "\n"); actual != e.want {
			t.Errorf("README.md example %d: got %q, want %q\ncode:\n%s", i, actual, e.want, e.code)
		}
	}
}

// Given go/README.md, when its function sections are listed, then each of the 45 functions has all seven parts.
func TestPagesGoEveryFunctionHasItsParts(t *testing.T) {
	page := readDocsFile(t, "README.md")
	source := readDocsFile(t, "tubes_2d_test.go")
	names := regexp.MustCompile(`"[a-z_0-9]+":\s+([A-Z][A-Za-z0-9]+)\[float64\]`).FindAllStringSubmatch(source, -1)
	if len(names) != 45 {
		t.Fatalf("Rust-to-Go map has %d functions, want 45", len(names))
	}
	for _, n := range names {
		_, rest, found := strings.Cut(page, "\n### `"+n[1]+"`\n")
		if !found {
			t.Errorf("README.md: no section for %s", n[1])
			continue
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		for _, label := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"} {
			if !strings.Contains(section, label) {
				t.Errorf("README.md: section %s has no %s", n[1], label)
			}
		}
	}
}
