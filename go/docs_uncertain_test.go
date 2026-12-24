package paraxial

import (
	"os"
	"strings"
	"testing"
)

// Given docs/go.md, when the sections are read, then the plain example comes first without uncertainty terms
// and a later section pairs the plain and U calls and says plain calls do not change.
func TestDocsGoPlainFirstUncertaintyLater(t *testing.T) {
	doc := readGoDoc(t)
	head, tail, ok := strings.Cut(doc, "## Optional uncertainty")
	if !ok {
		t.Fatal("missing uncertainty section")
	}
	for _, word := range []string{"uncertain", "standard deviation", "Measured"} {
		if strings.Contains(strings.ToLower(head), strings.ToLower(word)) {
			t.Errorf("plain part mentions %q", word)
		}
	}
	if !strings.Contains(head, "## Examples") {
		t.Error("plain examples must come first")
	}
	section, _, _ := strings.Cut(tail, "\n## ")
	for _, want := range []string{"RayleighRange(", "RayleighRangeU(", "plain calls do not change"} {
		if !strings.Contains(section, want) {
			t.Errorf("section lacks %q", want)
		}
	}
}

// Given the documented U example, when it is compared with the compiled example, then code and output agree.
func TestDocsGoUncertaintyExampleMatches(t *testing.T) {
	doc := readGoDoc(t)
	src := string(must(os.ReadFile("example_uncertain_test.go")))
	_, after, _ := strings.Cut(src, "// docs-u:start\n")
	code, _, _ := strings.Cut(after, "// docs-u:end")
	lines := strings.Split(code, "\n")
	for i := range lines {
		lines[i] = strings.TrimPrefix(lines[i], "\t")
	}
	code = strings.TrimSpace(strings.Join(lines, "\n"))
	if !strings.Contains(doc, "```go\n"+code+"\n```") {
		t.Error("U example code missing from docs/go.md")
	}
	_, out, _ := strings.Cut(src, "// Output:\n")
	for _, l := range strings.Split(strings.TrimSpace(out), "\n") {
		if !strings.Contains(doc, "\n"+strings.TrimPrefix(strings.TrimSpace(l), "// ")+"\n") {
			t.Errorf("output line %q missing from docs/go.md", l)
		}
	}
}
