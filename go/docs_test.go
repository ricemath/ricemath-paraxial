package paraxial

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDoc(t)
	source := string(must(os.ReadFile("example_test.go")))
	file := must(parser.ParseFile(token.NewFileSet(), "example_test.go", source, 0))
	var output []string
	marked := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[int(fn.Body.Lbrace) : int(fn.Body.Rbrace)-1]
		_, after, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, ok := strings.Cut(after, "// docs:end")
		if !ok {
			t.Fatalf("%s: missing docs:end", fn.Name.Name)
		}
		lines := strings.Split(strings.TrimSuffix(code, "\t"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		code = strings.TrimSpace(strings.Join(lines, "\n"))
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("%s: marked code missing from Go block", fn.Name.Name)
		}
		_, expected, ok := strings.Cut(body, "// Output:\n")
		if !ok {
			t.Fatalf("%s: missing Output block", fn.Name.Name)
		}
		for _, line := range strings.Split(strings.TrimSpace(expected), "\n") {
			output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
		marked++
	}
	if marked != 2 {
		t.Fatalf("marked examples: got %d, want 2", marked)
	}
	checkGoDocOutput(t, doc, output)
}

func checkGoDocOutput(t *testing.T, doc string, output []string) {
	t.Helper()
	_, after, ok := strings.Cut(doc, "<!-- expected output of go/example_test.go -->\n```text\n")
	if !ok {
		t.Fatal("missing expected output marker and text block")
	}
	actual, _, ok := strings.Cut(after, "\n```")
	if !ok {
		t.Fatal("unclosed expected output block")
	}
	lines := strings.Split(actual, "\n")
	if len(lines) != len(output) {
		t.Fatalf("output line count: got %d, want %d", len(lines), len(output))
	}
	for i, want := range output {
		if lines[i] != want {
			t.Errorf("output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDoc(t)
	for _, section := range []string{"Status", "Use", "API", "Errors", "Results and bits", "Tests", "Example"} {
		if !strings.Contains(doc, "## "+section+"\n") {
			t.Errorf("missing section %s", section)
		}
	}
	for _, text := range []string{"within each fixture row's tolerance", "not bit-identical", "T(x*y) + z", "FMA"} {
		if !strings.Contains(doc, text) {
			t.Errorf("missing numerical contract %q", text)
		}
	}
	if strings.Contains(doc, "TODO") {
		t.Error("unfinished document")
	}
	// Read the existing coverage map so the document follows the same API list.
	file := must(parser.ParseFile(token.NewFileSet(), "seidel_test.go", nil, 0))
	names := map[string]bool{}
	ast.Inspect(file, func(node ast.Node) bool {
		fn, ok := node.(*ast.FuncDecl)
		if ok && fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			return false
		}
		pair, ok := node.(*ast.KeyValueExpr)
		if !ok {
			return true
		}
		index, ok := pair.Value.(*ast.IndexExpr)
		if ok {
			name, ok := index.X.(*ast.Ident)
			if ok {
				names[name.Name] = true
			}
		}
		return true
	})
	if len(names) != 49 {
		t.Fatalf("coverage map names: got %d, want 49", len(names))
	}
	for name := range names {
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md missing function %s", name)
		}
	}
}

func readGoDoc(t *testing.T) string {
	t.Helper()
	return string(repoFile(t, "docs/go.md"))
}

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	return string(must(os.ReadFile(filepath.Clean(name))))
}

// firstMarkedExample returns the first docs:start code and the Output lines of its example.
func firstMarkedExample(t *testing.T) (code string, output []string) {
	t.Helper()
	source := readModuleFile(t, "example_test.go")
	file := must(parser.ParseFile(token.NewFileSet(), "example_test.go", source, 0))
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok {
			continue
		}
		body := source[int(fn.Body.Lbrace) : int(fn.Body.Rbrace)-1]
		_, after, ok := strings.Cut(body, "// docs:start\n")
		if !ok {
			continue
		}
		code, _, _ := strings.Cut(after, "// docs:end")
		lines := strings.Split(strings.TrimSuffix(code, "\t"), "\n")
		for i := range lines {
			lines[i] = strings.TrimPrefix(lines[i], "\t")
		}
		_, expected, _ := strings.Cut(body, "// Output:\n")
		output := make([]string, 0, 8)
		for _, line := range strings.Split(strings.TrimSpace(expected), "\n") {
			output = append(output, strings.TrimPrefix(strings.TrimSpace(line), "// "))
		}
		return strings.TrimSpace(strings.Join(lines, "\n")), output
	}
	t.Fatal("no marked example")
	return "", nil
}

func TestModuleReadmeSections(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	pos := 0
	for _, head := range []string{
		"# paraxial, for Go\n", "**Languages:**",
		"## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n", "## Number types\n", "## Accuracy\n",
		"## Release notes\n", "## Help\n", "## Technical notes\n", "<!-- user-page -->",
	} {
		i := strings.Index(readme[pos:], head)
		if i < 0 {
			t.Fatalf("README.md: %q missing or out of order", head)
		}
		pos += i + len(head)
	}
}

func TestModuleReadmeExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	code, output := firstMarkedExample(t)
	_, after, ok := strings.Cut(readme, "```go\n")
	if !ok {
		t.Fatal("README.md: no go block")
	}
	block, _, _ := strings.Cut(after, "\n```")
	kept := make([]string, 0, 32)
	inImport := false
	for _, line := range strings.Split(block, "\n") {
		switch {
		case strings.HasPrefix(line, "package main"), strings.HasPrefix(line, "func main() {"), line == "}":
			continue
		case strings.HasPrefix(line, "import ("):
			inImport = true
			continue
		case inImport:
			inImport = line != ")"
			continue
		}
		kept = append(kept, strings.TrimPrefix(line, "\t"))
	}
	got := strings.TrimSpace(strings.Join(kept, "\n"))
	if got != code {
		t.Errorf("README.md go block differs from example_test.go:\n got: %q\nwant: %q", got, code)
	}
	_, textAfter, ok := strings.Cut(readme, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	text, _, _ := strings.Cut(textAfter, "\n```")
	lines := strings.Split(text, "\n")
	if len(lines) != len(output) {
		t.Fatalf("README.md output line count: got %d, want %d", len(lines), len(output))
	}
	for i, want := range output {
		if lines[i] != want {
			t.Errorf("README.md output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

func TestModuleDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if name == "README.md" {
				if !strings.HasPrefix(target, "#") || !strings.Contains(readModuleFile(t, name), "### "+strings.TrimPrefix(target, "#")) && !readmeAnchorExists(readModuleFile(t, name), target) {
					t.Errorf("%s: invalid page anchor %q", name, target)
				}
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q is not https and not a file in go/", name, target)
			}
		}
	}
}

func TestModuleChangelogTopVersion(t *testing.T) {
	log := readModuleFile(t, "CHANGELOG.md")
	match := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(match) < 2 || match[1] != Version {
		t.Fatalf("CHANGELOG.md top version: got %v, want %s", match, Version)
	}
	if !strings.Contains(log, "go/v<version>") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestModuleHasNoReplaceLine(t *testing.T) {
	for _, e := range must(os.ReadDir(".")) {
		if e.IsDir() || strings.HasSuffix(e.Name(), "_test.go") {
			continue
		}
		text := readModuleFile(t, e.Name())
		if strings.Contains(text, "replace ricemath.com/paraxial") || strings.Contains(text, "github.com/ricemath/ricemath-paraxial-rust/go") {
			t.Errorf("%s: has a replace line or the old module path", e.Name())
		}
	}
}

func readmeAnchorExists(page, target string) bool {
	for _, line := range strings.Split(page, "\n") {
		if strings.HasPrefix(line, "### ") && "#"+strings.ToLower(strings.TrimPrefix(line, "### ")) == target {
			return true
		}
	}
	return false
}
