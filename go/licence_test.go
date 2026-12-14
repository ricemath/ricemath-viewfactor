package viewfactor

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

// Given the module folder, when its licence files are read, then each file exists and is not empty.
func TestLicenceFiles(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if len(data) == 0 {
				t.Fatalf("%s: file is empty", name)
			}
		})
	}
}

// Given a repository clone, when licence copies are compared, then each copy equals the root file.
// Outside a clone, repoFile skips each comparison.
func TestLicenceCopiesMatchRoot(t *testing.T) {
	for _, name := range []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"} {
		t.Run(name, func(t *testing.T) {
			data, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(data, repoFile(t, name)) {
				t.Fatalf("%s: module copy differs from the root file", name)
			}
		})
	}
}
