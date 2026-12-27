package paraxial

import (
	"bytes"
	"os"
	"testing"
)

// TestNoticeCopyEqualsRoot checks that go/NOTICE is the same file as the root NOTICE.
func TestNoticeCopyEqualsRoot(t *testing.T) {
	root, err := os.ReadFile("../NOTICE")
	if os.IsNotExist(err) {
		// The module alone (a copy of go/ outside the repository) has no root NOTICE;
		// the repository gate compares the two files instead.
		t.Skip("root NOTICE is not beside go/ in this copy")
	}
	if err != nil {
		t.Fatalf("root NOTICE: %v", err)
	}
	copied, err := os.ReadFile("NOTICE")
	if err != nil {
		t.Fatalf("go/NOTICE: %v", err)
	}
	if !bytes.Equal(root, copied) {
		t.Errorf("go/NOTICE differs from the root NOTICE; copy it again")
	}
}
