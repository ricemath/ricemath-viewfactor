package viewfactor

import (
	"io/fs"
	"os"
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
