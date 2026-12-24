package viewfactor

import (
	"regexp"
	"strings"
	"testing"
)

// Given docs/go.md, when it is read, then the first example is plain, no word about uncertainty
// comes before the uncertainty section, and that section has the sentence that plain calls do not change.
func TestDocsGoPlainCallComesFirst(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	head, section, ok := strings.Cut(guide, "\n## Uncertainty\n")
	if !ok {
		t.Fatal("docs/go.md: no Uncertainty section")
	}
	lower := strings.ToLower(head)
	for _, word := range []string{"uncertain", "measured", "std_dev", "standard deviation"} {
		if strings.Contains(lower, word) {
			t.Errorf("docs/go.md: %q comes before the uncertainty section", word)
		}
	}
	if !strings.Contains(head, "```go\n// Radius and height") {
		t.Error("docs/go.md: the first example is not the plain call")
	}
	if !strings.Contains(section, "Plain calls do not change") {
		t.Error("docs/go.md: the sentence that plain calls do not change is missing")
	}
	if !strings.Contains(section, "viewfactor.CylinderEndToEnd(") || !strings.Contains(section, "viewfactor.CylinderEndToEndU(") {
		t.Error("docs/go.md: the section lacks the plain call and the uncertain call")
	}
}

func normalizeLines(s string) []string {
	var out []string
	for _, l := range strings.Split(s, "\n") {
		if l = strings.TrimSpace(l); l != "" {
			out = append(out, l)
		}
	}
	return out
}

// Given the marked bodies of go/example_uncertain_test.go, when the page is read, then each body is a
// code block of the Uncertainty section of docs/go.md, line for line.
func TestDocsGoUncertainPageMatchesCode(t *testing.T) {
	guide := string(repoFile(t, "docs/go.md"))
	_, section, _ := strings.Cut(guide, "\n## Uncertainty\n")
	code := string(repoFile(t, "go/example_uncertain_test.go"))
	re := regexp.MustCompile(`(?s)// docs-uncertain:start (\w+)\n(.*?)// docs-uncertain:end \w+`)
	marked := re.FindAllStringSubmatch(code, -1)
	if len(marked) != 4 {
		t.Fatalf("want 4 marked bodies, got %d", len(marked))
	}
	for _, m := range marked {
		want := strings.Join(normalizeLines(m[2]), "\n")
		if !strings.Contains(strings.Join(normalizeLines(section), "\n"), want) {
			t.Errorf("docs/go.md: block %q does not match go/example_uncertain_test.go", m[1])
		}
	}
}

// Given go/go.mod, when it is read, then it has no requirement: the module uses the standard library only.
func TestGoModStandardLibraryOnly(t *testing.T) {
	mod := string(repoFile(t, "go/go.mod"))
	if strings.Contains(mod, "require") || strings.Contains(mod, "replace") {
		t.Errorf("go.mod has a dependency:\n%s", mod)
	}
}
