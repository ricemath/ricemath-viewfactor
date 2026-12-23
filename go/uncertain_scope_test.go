package viewfactor

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

// TestScopeComplete reads the in-scope rows of docs/uncertainty-scope.md and checks that each
// function has a U form and a Propagate form in the Go package. It names each one that is missing.
func TestScopeComplete(t *testing.T) {
	raw, err := os.ReadFile("../docs/uncertainty-scope.md")
	if err != nil {
		t.Skip("no scope page next to the Go module")
	}
	declared := map[string]bool{}
	files, err := parser.ParseDir(token.NewFileSet(), ".", func(fi os.FileInfo) bool {
		return !strings.HasSuffix(fi.Name(), "_test.go")
	}, 0)
	if err != nil {
		t.Fatal(err)
	}
	for _, pkg := range files {
		for _, f := range pkg.Files {
			for _, d := range f.Decls {
				if fn, ok := d.(*ast.FuncDecl); ok && fn.Recv == nil {
					declared[fn.Name.Name] = true
				}
			}
		}
	}
	row := regexp.MustCompile("^\\| `[a-z0-9_]+::([a-z0-9_]+)` \\| in scope \\|")
	inScope := 0
	for _, line := range strings.Split(string(raw), "\n") {
		m := row.FindStringSubmatch(line)
		if m == nil {
			continue
		}
		inScope++
		var name strings.Builder
		for _, part := range strings.Split(m[1], "_") {
			name.WriteString(strings.ToUpper(part[:1]) + part[1:])
		}
		for _, suffix := range []string{"U", "Propagate"} {
			if !declared[name.String()+suffix] {
				t.Errorf("in-scope function %s (Go %s) has no %s form", m[1], name.String(), suffix)
			}
		}
	}
	if inScope < 40 {
		t.Errorf("only %d in-scope rows read from the scope page", inScope)
	}
}
