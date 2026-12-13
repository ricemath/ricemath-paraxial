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

// Given the page, when read, then every public function has a complete section.
func TestUserPageFunctions(t *testing.T) {
	page := readModuleFile(t, "README.md")
	for _, name := range must(filepath.Glob("*.go")) {
		if strings.HasSuffix(name, "_test.go") {
			continue
		}
		file := must(parser.ParseFile(token.NewFileSet(), name, nil, 0))
		for _, decl := range file.Decls {
			fn, ok := decl.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || !fn.Name.IsExported() {
				continue
			}
			_, section, found := strings.Cut(page, "### "+fn.Name.Name+"\n")
			if !found {
				t.Errorf("missing function section %s", fn.Name.Name)
				continue
			}
			section, _, _ = strings.Cut(section, "\n### ")
			section, _, _ = strings.Cut(section, "\n## ")
			for _, label := range []string{"In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method"} {
				if !strings.Contains(section, "**"+label+":**") {
					t.Errorf("%s: missing %s", fn.Name.Name, label)
				}
			}
			if !strings.Contains(section, "| Name | Type | Unit | Meaning | Limits |") {
				t.Errorf("%s: missing input table", fn.Name.Name)
			}
		}
	}
}

// Given paired Go/output blocks, when run, then every example prints the shown output.
func TestUserPageExamples(t *testing.T) {
	page := readModuleFile(t, "README.md")
	blocks := regexp.MustCompile("(?s)```go\\n(.*?)\\n```\\n\\n```text\\n(.*?)\\n```").FindAllStringSubmatch(page, -1)
	if len(blocks) < 56 || len(blocks) != strings.Count(page, "```go\n") {
		t.Fatalf("every Go example needs output: got %d pairs", len(blocks))
	}
	ctx, cancel := context.WithTimeout(context.Background(), 45*time.Second)
	defer cancel()
	var source, want strings.Builder
	source.WriteString("package main\nimport (\"fmt\"; paraxial \"ricemath.com/paraxial\")\nfunc main() {\n")
	for i, block := range blocks {
		code := block[1]
		if strings.HasPrefix(code, "package main\n") {
			runPageProgram(ctx, t, code, block[2]+"\n")
			continue
		}
		fmt.Fprintf(&source, "fmt.Println(%q)\nfunc() {\n%s\n}()\n", fmt.Sprintf("example %d", i), code)
		fmt.Fprintf(&want, "example %d\n%s\n", i, block[2])
	}
	source.WriteString("}\n")
	runPageProgram(ctx, t, source.String(), want.String())
}

func runPageProgram(ctx context.Context, t *testing.T, source, want string) {
	t.Helper()
	path := filepath.Join(t.TempDir(), "main.go")
	if err := os.WriteFile(path, []byte(source), 0o600); err != nil {
		t.Fatal(err)
	}
	cmd := exec.CommandContext(ctx, "go", "run", "-p=2")
	// The only added argument is the source path created by t.TempDir above.
	cmd.Args = append(cmd.Args, path)
	cmd.Env = append(os.Environ(), "GOMAXPROCS=2", "GOPROXY=off", "GOTOOLCHAIN=local")
	got, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("run page examples: %v\n%s", err, got)
	}
	if string(got) != want {
		t.Errorf("page output differs:\n got:\n%s\nwant:\n%s", got, want)
	}
}

// Given the measured Go error, when replayed, then the accuracy section states the maximum.
func TestUserPageAccuracy(t *testing.T) {
	page := readModuleFile(t, "README.md")
	r64 := replay(t, "data/system_image", "matrix_from_cardinal", "", func(a []float64) ([]float64, error) { return cardinalCall("matrix_from_cardinal", a) })
	r32 := replay(t, "data/system_image", "matrix_from_cardinal", "", func(a []float32) ([]float32, error) { return cardinalCall("matrix_from_cardinal", a) })
	for _, text := range []string{fmt.Sprintf("float64: %.2f", r64.Worst), fmt.Sprintf("float32: %.2f", r32.Worst)} {
		if !strings.Contains(page, text) {
			t.Errorf("accuracy section missing %q", text)
		}
	}
}
