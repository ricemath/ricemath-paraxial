package paraxial

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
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
	data, err := repoFile(t, "docs/go.md"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}
