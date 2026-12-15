package viewfactor

import (
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// repoPath resolves paths from the repository root, outside the Go module.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			break
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
	path := filepath.Join(dir, "..", filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if !os.IsNotExist(err) {
			t.Fatalf("%s: %v", rel, err)
		}
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: not in a clone of the repository", rel)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := repoPath(t, rel)
	info, err := os.Stat(path)
	if err != nil {
		t.Fatalf("%s: %v", rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(path)
}

// replayPath keeps shipped fixtures local and checks repository-only tables.
func replayPath(t *testing.T, path string) string {
	t.Helper()
	if strings.HasPrefix(path, "tests/data/") {
		repoFile(t, path)
		return repoPath(t, path)
	}
	return path
}

// Given missing clone data, when each helper runs, then it skips or fails in strict mode and names the path.
func TestRepositoryHelpersMissing(t *testing.T) {
	const missing = "tests/missing-repository-helper-input"
	if probe := os.Getenv("RICEMATH_REPO_HELPER_PROBE"); probe != "" {
		if probe == "file" {
			repoFile(t, missing)
		} else {
			repoDir(t, missing)
		}
		t.Fatal("missing repository data was accepted")
	}
	for _, helper := range []string{"file", "dir"} {
		for _, strict := range []string{"", "1"} {
			t.Run(helper+"/strict="+strict, func(t *testing.T) {
				cmd := exec.Command("go", "test", "-run=^TestRepositoryHelpersMissing$", "-v", ".")
				cmd.Env = append(os.Environ(), "RICEMATH_REPO_HELPER_PROBE="+helper, "RICEMATH_REPO_TESTS="+strict)
				output, err := cmd.CombinedOutput()
				want := "--- SKIP: TestRepositoryHelpersMissing"
				if strict == "1" {
					want = "--- FAIL: TestRepositoryHelpersMissing"
				}
				if (err != nil) != (strict == "1") || !strings.Contains(string(output), want) || !strings.Contains(string(output), missing+": not in a clone of the repository") {
					t.Fatalf("unexpected helper result: %v\n%s", err, output)
				}
			})
		}
	}
}

// Given fixture copies, when the gate check runs, then equal bytes pass and changed bytes fail with both paths.
func TestGateFixtureParity(t *testing.T) {
	gate := string(repoFile(t, "tools/gate.sh"))
	_, rest, found := strings.Cut(gate, "for fixture in go/testdata/fixtures/*; do\n")
	body, _, closed := strings.Cut(rest, "\ndone")
	if !found || !closed {
		t.Fatal("gate fixture check is missing")
	}
	script := "fail() { printf '%s\\n' \"$*\" >&2; exit 1; }\nfor fixture in go/testdata/fixtures/*; do\n" + body + "\ndone\n"
	dir := t.TempDir()
	root, err := os.OpenRoot(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if closeErr := root.Close(); closeErr != nil {
			t.Error(closeErr)
		}
	})
	for _, folder := range []string{"tests", "tests/fixtures", "go", "go/testdata", "go/testdata/fixtures"} {
		if mkErr := root.Mkdir(folder, 0o700); mkErr != nil {
			t.Fatal(mkErr)
		}
	}
	write := func(path string, data []byte) {
		file, openErr := root.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, 0o600)
		if openErr != nil {
			t.Fatal(openErr)
		}
		_, writeErr := file.Write(data)
		closeErr := file.Close()
		if writeErr != nil || closeErr != nil {
			t.Fatalf("write: %v; close: %v", writeErr, closeErr)
		}
	}
	original, copyPath := "tests/fixtures/values.tsv", "go/testdata/fixtures/values.tsv"
	data, err := os.ReadFile("testdata/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, path := range []string{original, copyPath} {
		write(path, data)
	}
	for _, mismatch := range []bool{false, true} {
		if mismatch {
			write(copyPath, append(data, '\n'))
		}
		cmd := exec.Command("bash", "-eu")
		cmd.Stdin = strings.NewReader(script)
		cmd.Dir = dir
		output, err := cmd.CombinedOutput()
		if (err != nil) != mismatch {
			t.Fatalf("mismatch=%t: %v\n%s", mismatch, err, output)
		}
		if mismatch && (!strings.Contains(string(output), original) || !strings.Contains(string(output), copyPath)) {
			t.Fatalf("failure does not name both fixtures: %s", output)
		}
	}
}
