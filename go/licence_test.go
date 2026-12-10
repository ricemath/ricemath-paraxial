package paraxial

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesInModule checks that each license file is in the module folder and is not empty.
func TestLicenseFilesInModule(t *testing.T) {
	for _, name := range licenseNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the file at the repository root.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenseNames {
		root := repoFile(t, name)
		copyData, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if !bytes.Equal(root, copyData) {
			t.Errorf("%s: the copy in go/ differs from the root file", name)
		}
	}
}
