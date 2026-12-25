package paraxial

import (
	"context"
	"fmt"
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
	"time"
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

// Given the companion guide, when checked, then it links to the complete user API.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDoc(t)
	if !strings.Contains(doc, "[Go user page](../go/README.md)") {
		t.Error("docs/go.md must link to the complete Go user page")
	}
	for _, banned := range []string{"## Status", "## Tests", "fixture", "PLAN.md", "route O", "route X"} {
		if strings.Contains(doc, banned) {
			t.Errorf("docs/go.md contains %q", banned)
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
		"# paraxial\n", "## Install\n", "## Quick start\n", "## Functions\n", "## Errors\n",
		"## Number types\n", "## Accuracy\n", "## Release notes\n", "## Help\n", "## Technical notes\n",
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
	_, quick, _ := strings.Cut(readme, "## Quick start\n")
	_, after, ok := strings.Cut(quick, "```go\n")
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
	_, textAfter, ok := strings.Cut(quick, "```text\n")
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
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") || strings.HasPrefix(target, "#") {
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

// Given exported functions, when the user page is checked, then each has a complete section.
func TestDocsGoPageFunctions(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	for _, fault := range goPageFaults(readme) {
		t.Error(fault)
	}
	for _, entry := range must(os.ReadDir(".")) {
		if !strings.HasSuffix(entry.Name(), ".go") || strings.HasSuffix(entry.Name(), "_test.go") {
			continue
		}
		file := must(parser.ParseFile(token.NewFileSet(), entry.Name(), nil, 0))
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() {
				continue
			}
			name := fn.Name.Name
			heading := "### `" + name + "`\n"
			_, section, ok := strings.Cut(readme, heading)
			if !ok {
				t.Errorf("missing section for %s", name)
				continue
			}
			section, _, _ = strings.Cut(section, "\n#")
			for _, fault := range goFunctionFaults(name, section, readme) {
				t.Errorf("%s: %s", name, fault)
			}
		}
	}
}

func goFunctionFaults(name, section, page string) []string {
	var faults []string
	for _, field := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
		if !strings.Contains(section, "**"+field+":**") {
			faults = append(faults, "missing "+field)
		}
	}
	for _, required := range []string{"| Name | Type | Unit | Meaning | Limits |", "```go\n", "```text\n", "func " + name, "paraxial." + name} {
		if !strings.Contains(section, required) {
			faults = append(faults, "missing "+required)
		}
	}
	if !strings.Contains(page, "\n| [`"+name+"`](#"+strings.ToLower(name)+") |") {
		faults = append(faults, "missing index link")
	}
	return faults
}

// Given an incomplete function section, when checked, then each missing field fails.
func TestDocsGoFunctionRejectsDamage(t *testing.T) {
	page := readModuleFile(t, "README.md")
	_, section, _ := strings.Cut(page, "### `Propagation`\n")
	section, _, _ = strings.Cut(section, "\n### ")
	for _, text := range []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**", "| Name | Type | Unit | Meaning | Limits |", "```go\n", "```text\n"} {
		if len(goFunctionFaults("Propagation", strings.ReplaceAll(section, text, ""), page)) == 0 {
			t.Errorf("accepted missing %s", text)
		}
	}
	if len(goFunctionFaults("Propagation", section, strings.ReplaceAll(page, "(#propagation)", "(#wrong)"))) == 0 {
		t.Error("accepted broken function index")
	}
}

func goPageFaults(page string) []string {
	var faults []string
	if !strings.HasPrefix(page, "# paraxial\n\n**Languages:**") {
		faults = append(faults, "title or Languages bar missing")
	}
	if !strings.HasSuffix(strings.TrimSpace(page), "<!-- user-page -->") {
		faults = append(faults, "user-page marker missing from end")
	}
	if !strings.Contains(page, "**[justanyone.com](https://justanyone.com)**") {
		faults = append(faults, "footer missing")
	}
	for _, banned := range []string{"## Status", "## Why this route", "## Lint and tests", "PLAN.md", "dev-0", "mutants", "fixture", "route O", "route X", "names no overlap"} {
		if strings.Contains(strings.ToLower(page), strings.ToLower(banned)) {
			faults = append(faults, "banned text: "+banned)
		}
	}
	return faults
}

// Given a damaged page, when validated, then missing framing and internal terms fail.
func TestDocsGoPageRejectsDamage(t *testing.T) {
	page := readModuleFile(t, "README.md")
	for _, text := range []string{"<!-- user-page -->", "**Languages:**", "**[justanyone.com](https://justanyone.com)**"} {
		if len(goPageFaults(strings.ReplaceAll(page, text, ""))) == 0 {
			t.Errorf("accepted missing %s", text)
		}
	}
	for _, text := range []string{"## Status", "## Why this route", "## Lint and tests", "PLAN.md", "dev-0", "mutants", "fixture", "route O", "route X", "names no overlap"} {
		if len(goPageFaults(strings.Replace(page, "<!-- user-page -->", text+"\n<!-- user-page -->", 1))) == 0 {
			t.Errorf("accepted %s", text)
		}
	}
}

// Given the quick start and function calls, when executed, then every printed result matches.
func TestDocsGoPageExamples(t *testing.T) {
	page := readModuleFile(t, "README.md")
	_, page, _ = strings.Cut(page, "## Quick start\n")
	page, _, _ = strings.Cut(page, "## Errors\n")
	blocks := regexp.MustCompile("(?s)```go\n(.*?)\n```\n\n```text\n(.*?)\n```").FindAllStringSubmatch(page, -1)
<<<<<<< HEAD
	if len(blocks) != 85 {
		t.Fatalf("got %d runnable examples, want 85", len(blocks))
=======
	if len(blocks) != 128 {
		t.Fatalf("got %d runnable examples, want 128", len(blocks))
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
	}
	var source, expected strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; \"errors\"; \"math\"; paraxial \"ricemath.com/paraxial\")\nfunc main() {\n")
	for i, block := range blocks {
		code := block[1]
		if strings.HasPrefix(code, "package main") {
			_, code, _ = strings.Cut(code, "func main() {\n")
			code = strings.TrimSuffix(code, "\n}")
		}
		fmt.Fprintf(&source, "func() {\n%s\n}()\nfmt.Println(\"example %d done\")\n", code, i)
		fmt.Fprintf(&expected, "%s\nexample %d done\n", block[2], i)
	}
	source.WriteString("}\n")
	dir, err := os.MkdirTemp(".", "page-example-")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() {
		if rmErr := os.RemoveAll(dir); rmErr != nil {
			t.Error(rmErr)
		}
	})
	path := filepath.Join(dir, "examples.go")
	if err = os.WriteFile(path, []byte(source.String()), 0o600); err != nil {
		t.Fatal(err)
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, "go", "run", "-p=2", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOMAXPROCS=2", "GOPROXY=off", "GOWORK=off")
	got, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("run examples: %v\n%s", err, got)
	}
	if string(got) != expected.String() {
		t.Errorf("example outputs differ:\ngot:\n%s\nwant:\n%s", got, expected.String())
	}
}
